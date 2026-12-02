use rand::distributions::{Distribution, Open01, WeightedIndex};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::model::{Category, Scenario, Student};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub data_source: String,
    pub opening_hour: u32,
    pub replications: usize,
    pub seed: u64,
    pub target_wait_minutes: f64,
    pub mean_patience_minutes: f64,
    pub initial_queue: usize,
    pub serve_after_closing: bool,
    pub slots: Vec<Slot>,
    pub requests: Vec<Request>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub minutes: u32,
    pub arrivals_per_hour: f64,
    pub counters: usize,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub category: Category,
    pub probability: f64,
    pub mean_service_minutes: f64,
    pub log_sd: f64,
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        if self.data_source.trim().is_empty()
            || self.opening_hour >= 24
            || self.replications < 2
            || !positive(self.target_wait_minutes)
            || !positive(self.mean_patience_minutes)
        {
            return Err("Provide a data source, opening hour (0–23), at least two replications, and positive wait and patience values.".into());
        }
        let duration: u64 = self.slots.iter().map(|slot| u64::from(slot.minutes)).sum();
        if duration == 0
            || duration + u64::from(self.opening_hour) * 60 > 24 * 60
            || self.slots.iter().any(|slot| {
                slot.minutes == 0
                    || !slot.arrivals_per_hour.is_finite()
                    || slot.arrivals_per_hour < 0.0
            })
        {
            return Err("Slots must end by midnight and have positive duration and nonnegative arrival rates.".into());
        }
        if self.serve_after_closing && self.slots.last().unwrap().counters == 0 {
            return Err(
                "Overtime service needs at least one scheduled counter in the final slot.".into(),
            );
        }
        let total_weight: f64 = self
            .requests
            .iter()
            .map(|request| request.probability)
            .sum();
        if self.requests.len() != Category::ALL.len()
            || Category::ALL.iter().any(|category| {
                self.requests
                    .iter()
                    .filter(|request| request.category == *category)
                    .count()
                    != 1
            })
            || !total_weight.is_finite()
            || (total_weight - 1.0).abs() > 1e-8
            || self.requests.iter().any(|request| {
                !request.probability.is_finite()
                    || request.probability < 0.0
                    || !positive(request.mean_service_minutes)
                    || !(0.0..=2.0).contains(&request.log_sd)
            })
        {
            return Err("Provide each request category once with probabilities summing to one, positive service means, and log_sd from 0 to 2.".into());
        }
        Ok(())
    }

    pub fn scenarios(&self) -> impl Iterator<Item = Scenario> + '_ {
        let can_dedicate_counter = self.slots.iter().any(|slot| slot.counters >= 2);
        Scenario::ALL
            .into_iter()
            .filter(move |scenario| *scenario != Scenario::DocumentCounter || can_dedicate_counter)
    }

    pub fn peak_slot(&self) -> usize {
        let mut peak = 0;
        for (index, slot) in self.slots.iter().enumerate() {
            if slot.arrivals_per_hour > self.slots[peak].arrivals_per_hour {
                peak = index;
            }
        }
        peak
    }

    pub fn slot_labels(&self) -> Vec<String> {
        let mut start = self.opening_hour * 60;
        self.slots
            .iter()
            .map(|slot| {
                let end = start + slot.minutes;
                let label = format!(
                    "{:02}:{:02}–{:02}:{:02}",
                    start / 60,
                    start % 60,
                    end / 60,
                    end % 60
                );
                start = end;
                label
            })
            .collect()
    }

    pub fn sample_day(&self, seed: u64) -> Vec<Student> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let weights = WeightedIndex::new(self.requests.iter().map(|request| request.probability))
            .expect("request probabilities were validated");
        let mut students = Vec::new();
        for _ in 0..self.initial_queue {
            students.push(self.sample_student(0.0, &mut rng, &weights));
        }

        let mut start = 0.0;
        for slot in &self.slots {
            let end = start + f64::from(slot.minutes);
            if slot.arrivals_per_hour > 0.0 {
                let mut arrival = start + exponential(&mut rng) * (60.0 / slot.arrivals_per_hour);
                while arrival < end {
                    students.push(self.sample_student(arrival, &mut rng, &weights));
                    arrival += exponential(&mut rng) * (60.0 / slot.arrivals_per_hour);
                }
            }
            start = end;
        }
        students
    }

    fn sample_student(
        &self,
        arrival: f64,
        rng: &mut ChaCha8Rng,
        weights: &WeightedIndex<f64>,
    ) -> Student {
        let request = &self.requests[weights.sample(rng)];
        let u: f64 = rng.sample(Open01);
        let v: f64 = rng.sample(Open01);
        let standard_normal = (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos();
        let log_mean = request.mean_service_minutes.ln() - request.log_sd.powi(2) / 2.0;
        Student {
            category: request.category,
            arrival,
            service: (log_mean + request.log_sd * standard_normal).exp(),
            patience: exponential(rng) * self.mean_patience_minutes,
        }
    }
}

fn exponential(rng: &mut ChaCha8Rng) -> f64 {
    let u: f64 = rng.sample(Open01);
    -u.ln()
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}
