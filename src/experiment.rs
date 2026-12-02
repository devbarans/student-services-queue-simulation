use std::fs;
use std::io;
use std::path::Path;

use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::config::Config;
use crate::model::{simulate_day, Day, Scenario, Student};

#[derive(Clone, Copy)]
pub struct Estimate {
    pub mean: f64,
    pub interval: Option<(f64, f64)>,
    pub days: usize,
}

pub struct Summary {
    pub scenario: Scenario,
    pub wait: Option<Estimate>,
    pub difference: Option<Estimate>,
    pub p90: Option<f64>,
    pub over_target_pct: Option<f64>,
    pub abandonment_pct: Option<f64>,
    pub utilization_pct: Option<f64>,
    pub mean_completed: f64,
    pub mean_closing_queue: f64,
    pub mean_unserved_at_closing: f64,
    pub mean_queue: f64,
    pub max_queue: usize,
    pub slot_queues: Vec<f64>,
    pub document_wait: Option<f64>,
    pub other_wait: Option<f64>,
}

struct Run {
    scenario: Scenario,
    days: Vec<Day>,
}

pub fn run(config: &Config, output: &Path) -> io::Result<Vec<Summary>> {
    let days = sample_days(config);
    let baseline = run_scenarios(config, &days);
    let summary = summarize(config, &baseline);

    fs::write(output.join("scenario_summary.csv"), summary_csv(&summary))?;
    fs::write(
        output.join("replication_metrics.csv"),
        replication_csv(&baseline, config),
    )?;
    fs::write(
        output.join("hourly_queue.csv"),
        hourly_csv(&summary, config),
    )?;

    let mut sensitivity = String::from(
        "patience_multiplier,patience_mean_minutes,scenario,mean_wait_minutes,wait_ci_low,wait_ci_high,included_days,abandonment_pct\n",
    );
    for factor in [2.0 / 3.0, 1.0, 1.5] {
        let rows = if factor == 1.0 {
            sensitivity_csv(config, factor, &summary)
        } else {
            let scenarios = run_scenarios(config, &rescale_patience(&days, factor));
            sensitivity_csv(config, factor, &summarize(config, &scenarios))
        };
        sensitivity.push_str(&rows);
    }
    fs::write(output.join("patience_sensitivity.csv"), sensitivity)?;

    Ok(summary)
}

pub(crate) fn evaluate(config: &Config) -> Vec<Summary> {
    summarize(config, &run_scenarios(config, &sample_days(config)))
}

fn sample_days(config: &Config) -> Vec<Vec<Student>> {
    let mut seeds = ChaCha8Rng::seed_from_u64(config.seed);
    (0..config.replications)
        .map(|_| config.sample_day(seeds.next_u64()))
        .collect()
}

fn run_scenarios(config: &Config, days: &[Vec<Student>]) -> Vec<Run> {
    config
        .scenarios()
        .map(|scenario| Run {
            scenario,
            days: days
                .iter()
                .map(|students| simulate_day(config, scenario, students))
                .collect(),
        })
        .collect()
}

fn rescale_patience(days: &[Vec<Student>], factor: f64) -> Vec<Vec<Student>> {
    let mut scaled = days.to_vec();
    for student in scaled.iter_mut().flatten() {
        student.patience *= factor;
    }
    scaled
}

fn summarize(config: &Config, runs: &[Run]) -> Vec<Summary> {
    let baseline_waits: Vec<_> = runs[0].days.iter().map(daily_wait).collect();
    runs.iter()
        .map(|run| {
            let days = &run.days;
            let n = days.len() as f64;
            let daily_waits: Vec<_> = days.iter().map(daily_wait).collect();
            let waits = daily_waits.iter().flatten().copied().collect::<Vec<_>>();
            let differences = daily_waits
                .iter()
                .zip(&baseline_waits)
                .filter_map(|(&scenario, &baseline)| Some(scenario? - baseline?))
                .collect::<Vec<_>>();
            let mut all_waits: Vec<_> = days
                .iter()
                .flat_map(|day| day.waits.iter().flatten().copied())
                .collect();
            all_waits.sort_by(f64::total_cmp);
            let documented_waits = days.iter().flat_map(|day| day.waits[0].iter().copied());
            let other_waits = days
                .iter()
                .flat_map(|day| day.waits[1..].iter().flatten().copied());
            let completed: usize = days.iter().map(|day| day.completed).sum();
            let abandoned: usize = days.iter().map(|day| day.abandoned).sum();
            let unserved: usize = days.iter().map(|day| day.unserved_at_closing).sum();
            let total_students = completed + abandoned + unserved;
            let elapsed: u32 = config.slots.iter().map(|slot| slot.minutes).sum();
            let total_queue_area: f64 = days.iter().flat_map(|day| &day.queue_area_by_slot).sum();
            let slot_queues = config
                .slots
                .iter()
                .enumerate()
                .map(|(index, slot)| {
                    days.iter()
                        .map(|day| day.queue_area_by_slot[index])
                        .sum::<f64>()
                        / (n * f64::from(slot.minutes))
                })
                .collect();
            let p90 = if all_waits.is_empty() {
                None
            } else {
                let rank = (0.9 * all_waits.len() as f64).ceil() as usize;
                all_waits.get(rank - 1).copied()
            };
            Summary {
                scenario: run.scenario,
                wait: estimate(&waits),
                difference: (run.scenario != Scenario::CurrentSetup)
                    .then(|| estimate(&differences))
                    .flatten(),
                p90,
                over_target_pct: percent(
                    all_waits
                        .iter()
                        .filter(|&&wait| wait > config.target_wait_minutes)
                        .count() as f64,
                    all_waits.len() as f64,
                ),
                abandonment_pct: percent(abandoned as f64, total_students as f64),
                utilization_pct: percent(
                    days.iter().map(|day| day.busy_minutes).sum(),
                    days.iter().map(|day| day.scheduled_minutes).sum(),
                ),
                mean_completed: completed as f64 / n,
                mean_closing_queue: days.iter().map(|day| day.closing_queue).sum::<usize>() as f64
                    / n,
                mean_unserved_at_closing: unserved as f64 / n,
                mean_queue: total_queue_area / (n * f64::from(elapsed)),
                max_queue: days.iter().map(|day| day.max_queue).max().unwrap(),
                slot_queues,
                document_wait: mean(documented_waits),
                other_wait: mean(other_waits),
            }
        })
        .collect()
}

fn daily_wait(day: &Day) -> Option<f64> {
    mean(day.waits.iter().flatten().copied())
}

fn mean(values: impl Iterator<Item = f64>) -> Option<f64> {
    let (sum, count) = values.fold((0.0, 0_u64), |(sum, count), value| (sum + value, count + 1));
    (count > 0).then(|| sum / count as f64)
}

fn percent(numerator: f64, denominator: f64) -> Option<f64> {
    (denominator > 0.0).then(|| 100.0 * numerator / denominator)
}

fn estimate(values: &[f64]) -> Option<Estimate> {
    let mean = mean(values.iter().copied())?;
    let days = values.len();
    let interval = (days > 1).then(|| {
        let df = days - 1;
        let sum_squared: f64 = values.iter().map(|value| (value - mean).powi(2)).sum();
        let se = (sum_squared / df as f64 / days as f64).sqrt();
        let margin = t_critical(df) * se;
        (mean - margin, mean + margin)
    });
    Some(Estimate {
        mean,
        interval,
        days,
    })
}

fn t_critical(df: usize) -> f64 {
    const TABLE: [f64; 30] = [
        12.70620, 4.30265, 3.18245, 2.77645, 2.57058, 2.44691, 2.36462, 2.30600, 2.26216, 2.22814,
        2.20099, 2.17881, 2.16037, 2.14479, 2.13145, 2.11991, 2.10982, 2.10092, 2.09302, 2.08596,
        2.07961, 2.07387, 2.06866, 2.06390, 2.05954, 2.05553, 2.05183, 2.04841, 2.04523, 2.04227,
    ];
    if let Some(&critical) = TABLE.get(df - 1) {
        return critical;
    }

    // A normal-quantile expansion for Student's t above 30 degrees of freedom.
    let z: f64 = 1.959963984540054;
    let n = df as f64;
    z + (z.powi(3) + z) / (4.0 * n)
        + (5.0 * z.powi(5) + 16.0 * z.powi(3) + 3.0 * z) / (96.0 * n.powi(2))
        + (3.0 * z.powi(7) + 19.0 * z.powi(5) + 17.0 * z.powi(3) - 15.0 * z) / (384.0 * n.powi(3))
}

fn value(number: f64) -> String {
    format!("{number:.6}")
}

fn csv_number(number: Option<f64>) -> String {
    number.map(value).unwrap_or_default()
}

fn csv_estimate(estimate: Option<Estimate>) -> [String; 4] {
    let Some(estimate) = estimate else {
        return [String::new(), String::new(), String::new(), "0".into()];
    };
    let (low, high) = estimate.interval.unzip();
    [
        value(estimate.mean),
        csv_number(low),
        csv_number(high),
        estimate.days.to_string(),
    ]
}

fn summary_csv(summaries: &[Summary]) -> String {
    let mut csv = String::from(concat!(
        "scenario,mean_daily_wait_minutes,wait_ci_low,wait_ci_high,wait_days,",
        "paired_change_vs_s0_minutes,change_ci_low,change_ci_high,paired_days,",
        "p90_wait_minutes,over_target_pct,abandoned_pct,counter_utilization_pct,mean_completed,",
        "mean_queue_at_closing,mean_unserved_at_closing,time_weighted_mean_queue,max_queue,",
        "document_mean_wait_minutes,non_document_mean_wait_minutes\n"
    ));
    for row in summaries {
        let mut fields = vec![row.scenario.id().into()];
        fields.extend(csv_estimate(row.wait));
        fields.extend(csv_estimate(row.difference));
        fields.extend([
            csv_number(row.p90),
            csv_number(row.over_target_pct),
            csv_number(row.abandonment_pct),
            csv_number(row.utilization_pct),
            value(row.mean_completed),
            value(row.mean_closing_queue),
            value(row.mean_unserved_at_closing),
            value(row.mean_queue),
            row.max_queue.to_string(),
            csv_number(row.document_wait),
            csv_number(row.other_wait),
        ]);
        csv.push_str(&fields.join(","));
        csv.push('\n');
    }
    csv
}

fn replication_csv(runs: &[Run], config: &Config) -> String {
    let mut csv = String::from(concat!(
        "day,scenario,accepted_students,completed,abandoned,unserved_at_closing,queue_at_closing,",
        "mean_wait_minutes,over_target_count,busy_scheduled_counter_minutes,scheduled_counter_minutes,max_queue\n"
    ));
    for run in runs {
        for (index, day) in run.days.iter().enumerate() {
            let over_target = day
                .waits
                .iter()
                .flatten()
                .filter(|&&wait| wait > config.target_wait_minutes)
                .count();
            let fields = [
                (index + 1).to_string(),
                run.scenario.id().into(),
                (day.completed + day.abandoned + day.unserved_at_closing).to_string(),
                day.completed.to_string(),
                day.abandoned.to_string(),
                day.unserved_at_closing.to_string(),
                day.closing_queue.to_string(),
                csv_number(daily_wait(day)),
                over_target.to_string(),
                value(day.busy_minutes),
                value(day.scheduled_minutes),
                day.max_queue.to_string(),
            ];
            csv.push_str(&fields.join(","));
            csv.push('\n');
        }
    }
    csv
}

fn hourly_csv(summaries: &[Summary], config: &Config) -> String {
    let mut csv = String::from("scenario,time_slot,mean_students_waiting\n");
    let labels = config.slot_labels();
    for row in summaries {
        for (label, queue) in labels.iter().zip(&row.slot_queues) {
            csv.push_str(&format!("{},{label},{queue:.6}\n", row.scenario.id()));
        }
    }
    csv
}

fn sensitivity_csv(config: &Config, factor: f64, summaries: &[Summary]) -> String {
    let mut csv = String::new();
    for row in summaries {
        let mut fields = vec![
            value(factor),
            value(config.mean_patience_minutes * factor),
            row.scenario.id().into(),
        ];
        fields.extend(csv_estimate(row.wait));
        fields.push(csv_number(row.abandonment_pct));
        csv.push_str(&fields.join(","));
        csv.push('\n');
    }
    csv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confidence_interval_uses_daily_replicates() {
        let result = estimate(&[2.0, 4.0, 6.0]).unwrap();
        assert_eq!(result.mean, 4.0);
        let (low, high) = result.interval.unwrap();
        assert!((low - -0.96828).abs() < 0.001);
        assert!((high - 8.96828).abs() < 0.001);
        assert!(estimate(&[]).is_none());
        assert!(estimate(&[2.0]).unwrap().interval.is_none());
    }
}
