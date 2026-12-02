use serde::{Deserialize, Serialize};

use crate::config::Config;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Document,
    Registration,
    Fee,
    Other,
}

impl Category {
    pub const ALL: [Self; 4] = [Self::Document, Self::Registration, Self::Fee, Self::Other];

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    CurrentSetup,
    ExtraCounter,
    DocumentCounter,
}

impl Scenario {
    pub const ALL: [Self; 3] = [
        Self::CurrentSetup,
        Self::ExtraCounter,
        Self::DocumentCounter,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::CurrentSetup => "S0",
            Self::ExtraCounter => "S1",
            Self::DocumentCounter => "S2",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CurrentSetup => "Current setup",
            Self::ExtraCounter => "Extra counter",
            Self::DocumentCounter => "Document counter",
        }
    }
}

#[derive(Clone)]
pub struct Student {
    pub category: Category,
    pub arrival: f64,
    pub service: f64,
    pub patience: f64,
}

#[derive(Default)]
pub struct Day {
    pub queue_area_by_slot: Vec<f64>,
    pub max_queue: usize,
    pub closing_queue: usize,
    pub busy_minutes: f64,
    pub scheduled_minutes: f64,
    pub completed: usize,
    pub abandoned: usize,
    pub unserved_at_closing: usize,
    pub waits: [Vec<f64>; 4],
}

struct Simulation<'a> {
    config: &'a Config,
    students: &'a [Student],
    scenario: Scenario,
    peak_slot: usize,
    day: Day,
    waiting: Vec<usize>,
    counter_ends: Vec<Option<f64>>,
    next_arrival: usize,
    slot: usize,
    boundary: f64,
    clock: f64,
}

pub fn simulate_day(config: &Config, scenario: Scenario, students: &[Student]) -> Day {
    let max_counters = config.slots.iter().map(|slot| slot.counters).max().unwrap();
    let mut simulation = Simulation {
        config,
        students,
        scenario,
        peak_slot: config.peak_slot(),
        day: Day {
            queue_area_by_slot: vec![0.0; config.slots.len()],
            ..Day::default()
        },
        waiting: Vec::new(),
        counter_ends: vec![None; max_counters + 1],
        next_arrival: 0,
        slot: 0,
        boundary: f64::from(config.slots[0].minutes),
        clock: 0.0,
    };

    while simulation.advance() {}
    simulation.day
}

impl Simulation<'_> {
    fn advance(&mut self) -> bool {
        let next_arrival_time = self
            .students
            .get(self.next_arrival)
            .map_or(f64::INFINITY, |student| student.arrival);
        let next_completion = self
            .counter_ends
            .iter()
            .flatten()
            .copied()
            .fold(f64::INFINITY, f64::min);
        let next_abandonment = self
            .waiting
            .iter()
            .map(|&index| {
                let student = &self.students[index];
                student.arrival + student.patience
            })
            .fold(f64::INFINITY, f64::min);

        let time = next_arrival_time
            .min(next_completion)
            .min(next_abandonment)
            .min(self.boundary);
        if !time.is_finite() {
            return false;
        }

        self.integrate(time - self.clock);
        self.clock = time;

        if time == self.boundary {
            self.advance_slot();
        }
        for end in &mut self.counter_ends {
            if *end == Some(time) {
                *end = None;
                self.day.completed += 1;
            }
        }

        let before = self.waiting.len();
        self.waiting.retain(|&index| {
            let student = &self.students[index];
            student.arrival + student.patience > time
        });
        self.day.abandoned += before - self.waiting.len();

        while self
            .students
            .get(self.next_arrival)
            .is_some_and(|student| student.arrival == time)
        {
            self.waiting.push(self.next_arrival);
            self.next_arrival += 1;
        }

        self.dispatch();
        self.day.max_queue = self.day.max_queue.max(self.waiting.len());
        true
    }

    fn integrate(&mut self, elapsed: f64) {
        if self.slot >= self.config.slots.len() {
            return;
        }
        let (regular, extra) = self.staffing();
        let busy_regular = self.counter_ends[..regular].iter().flatten().count();
        let busy_extra = usize::from(extra && self.counter_ends.last().unwrap().is_some());
        self.day.queue_area_by_slot[self.slot] += elapsed * self.waiting.len() as f64;
        self.day.scheduled_minutes += elapsed * (regular + usize::from(extra)) as f64;
        self.day.busy_minutes += elapsed * (busy_regular + busy_extra) as f64;
    }

    fn advance_slot(&mut self) {
        self.slot += 1;
        if let Some(next_slot) = self.config.slots.get(self.slot) {
            self.boundary += f64::from(next_slot.minutes);
        } else {
            self.day.closing_queue = self.waiting.len();
            self.boundary = f64::INFINITY;
            if !self.config.serve_after_closing {
                self.day.unserved_at_closing = self.waiting.len();
                self.waiting.clear();
            }
        }
    }

    fn staffing(&self) -> (usize, bool) {
        if let Some(slot) = self.config.slots.get(self.slot) {
            return (
                slot.counters,
                self.scenario == Scenario::ExtraCounter && self.slot == self.peak_slot,
            );
        }
        if self.config.serve_after_closing {
            (self.config.slots.last().unwrap().counters, false)
        } else {
            (0, false)
        }
    }

    fn dispatch(&mut self) {
        let (regular, extra) = self.staffing();
        let has_document_counter = self.scenario == Scenario::DocumentCounter && regular >= 2;

        for counter in 0..regular {
            let document_only = has_document_counter.then_some(counter == regular - 1);
            self.start_service(counter, document_only);
        }
        if extra {
            self.start_service(self.counter_ends.len() - 1, None);
        }
    }

    fn start_service(&mut self, counter: usize, document_only: Option<bool>) {
        if self.counter_ends[counter].is_some() {
            return;
        }
        let position = self.waiting.iter().position(|&index| {
            let is_document = self.students[index].category == Category::Document;
            document_only.is_none_or(|dedicated_to_documents| dedicated_to_documents == is_document)
        });
        if let Some(position) = position {
            let student = &self.students[self.waiting.remove(position)];
            self.counter_ends[counter] = Some(self.clock + student.service);
            self.day.waits[student.category.index()].push(self.clock - student.arrival);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Slot;

    fn config(counters: usize) -> Config {
        let mut config: Config = toml::from_str(include_str!("../config/demo.toml")).unwrap();
        config.slots = vec![Slot {
            minutes: 60,
            arrivals_per_hour: 0.0,
            counters,
        }];
        config
    }

    fn student(category: Category, arrival: f64, service: f64, patience: f64) -> Student {
        Student {
            category,
            arrival,
            service,
            patience,
        }
    }

    #[test]
    fn reproduces_hand_worked_fifo_example() {
        let students = [
            student(Category::Document, 0.0, 5.0, 100.0),
            student(Category::Document, 2.0, 3.0, 100.0),
            student(Category::Document, 4.0, 2.0, 100.0),
        ];
        let day = simulate_day(&config(1), Scenario::CurrentSetup, &students);
        assert_eq!(day.waits[0], [0.0, 3.0, 4.0]);
        assert_eq!(day.queue_area_by_slot, [7.0]);
        assert_eq!(day.max_queue, 2);
        assert_eq!(day.completed, 3);
        assert_eq!(day.busy_minutes, 10.0);
        assert_eq!(day.scheduled_minutes, 60.0);
    }

    #[test]
    fn separate_counter_serves_only_documents() {
        let students = [
            student(Category::Document, 0.0, 5.0, 100.0),
            student(Category::Document, 0.0, 5.0, 100.0),
            student(Category::Other, 1.0, 6.0, 100.0),
        ];
        let day = simulate_day(&config(2), Scenario::DocumentCounter, &students);
        assert_eq!(day.waits[0], [0.0, 5.0]);
        assert_eq!(day.waits[3], [0.0]);
    }

    #[test]
    fn handles_patience_and_closing_with_both_rules() {
        let mut config = config(1);
        let students = [
            student(Category::Other, 57.0, 5.0, 100.0),
            student(Category::Other, 58.0, 5.0, 1.0),
            student(Category::Other, 59.0, 5.0, 100.0),
        ];
        let day = simulate_day(&config, Scenario::CurrentSetup, &students);
        assert_eq!((day.abandoned, day.closing_queue, day.completed), (1, 1, 2));
        assert_eq!(day.waits[3], [0.0, 3.0]);
        config.serve_after_closing = false;
        let day = simulate_day(&config, Scenario::CurrentSetup, &students);
        assert_eq!(
            (
                day.abandoned,
                day.closing_queue,
                day.completed,
                day.unserved_at_closing
            ),
            (1, 1, 1, 1)
        );
    }

    #[test]
    fn extra_counter_finishes_its_existing_work_when_the_peak_slot_ends() {
        let mut config = config(1);
        config.slots[0].arrivals_per_hour = 10.0;
        config.slots.push(Slot {
            minutes: 60,
            arrivals_per_hour: 0.0,
            counters: 2,
        });
        let students = [
            student(Category::Other, 59.0, 9.0, 100.0),
            student(Category::Other, 59.0, 6.0, 100.0),
            student(Category::Other, 61.0, 1.0, 100.0),
            student(Category::Other, 62.0, 1.0, 100.0),
        ];
        let day = simulate_day(&config, Scenario::ExtraCounter, &students);
        assert_eq!(day.waits[3], [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(day.completed, 4);
        assert_eq!(day.scheduled_minutes, 240.0);
        assert_eq!(day.busy_minutes, 12.0);
    }
}
