use std::panic::catch_unwind;

use crate::{
    demo::{self, DemoError},
    experiment,
};

const SUCCESS: i32 = 0;
const INVALID_RATE: i32 = 1;
const INVALID_COUNTERS: i32 = 2;
const ENGINE_ERROR: i32 = 3;
const INVALID_REPLICATIONS: i32 = 4;
const SCENARIO_COUNT: usize = 3;
const SLOT_COUNT: usize = 8;

#[repr(C)]
pub struct QueueDefaults {
    pub peak_rate: f64,
    pub minimum_rate: f64,
    pub maximum_rate: f64,
    pub regular_counters: u32,
    pub minimum_counters: u32,
    pub maximum_counters: u32,
    pub replications: u32,
    pub minimum_replications: u32,
    pub maximum_replications: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct QueueScenario {
    pub mean_wait_minutes: f64,
    pub over_target_pct: f64,
    pub slot_queues: [f64; SLOT_COUNT],
}

#[derive(Debug, Default, PartialEq)]
#[repr(C)]
pub struct QueueResults {
    pub seed: u64,
    pub target_wait_minutes: f64,
    pub replications: u32,
    pub demand_slot_index: u32,
    pub extra_counter_slot_index: u32,
    pub slot_start_minutes: [u32; SLOT_COUNT],
    pub scenarios: [QueueScenario; SCENARIO_COUNT],
}

fn defaults() -> Result<QueueDefaults, DemoError> {
    let config = demo::bundled_config()?;
    let peak_slot = &config.slots[config.peak_slot()];
    Ok(QueueDefaults {
        peak_rate: peak_slot.arrivals_per_hour,
        minimum_rate: demo::MINIMUM_RATE,
        maximum_rate: demo::MAXIMUM_RATE,
        regular_counters: peak_slot.counters as u32,
        minimum_counters: demo::MINIMUM_COUNTERS,
        maximum_counters: demo::MAXIMUM_COUNTERS,
        replications: config.replications as u32,
        minimum_replications: demo::MINIMUM_REPLICATIONS,
        maximum_replications: demo::MAXIMUM_REPLICATIONS,
    })
}

fn run(rate: f64, counters: u32, replications: u32) -> Result<QueueResults, DemoError> {
    let config = demo::config(rate, counters, replications)?;
    if config.slots.len() != SLOT_COUNT {
        return Err(DemoError::Configuration);
    }
    let rows = experiment::evaluate(&config);
    if rows.len() != SCENARIO_COUNT {
        return Err(DemoError::Configuration);
    }
    let mut result = QueueResults {
        seed: config.seed,
        target_wait_minutes: config.target_wait_minutes,
        replications: config.replications as u32,
        demand_slot_index: demo::bundled_config()?.peak_slot() as u32,
        extra_counter_slot_index: config.peak_slot() as u32,
        ..QueueResults::default()
    };

    let mut minute = config.opening_hour * 60;
    for (start, slot) in result.slot_start_minutes.iter_mut().zip(&config.slots) {
        *start = minute;
        minute += slot.minutes;
    }
    for (out, row) in result.scenarios.iter_mut().zip(rows) {
        out.mean_wait_minutes = row.wait.ok_or(DemoError::Configuration)?.mean;
        out.over_target_pct = row.over_target_pct.ok_or(DemoError::Configuration)?;
        out.slot_queues.copy_from_slice(&row.slot_queues);
    }
    Ok(result)
}

fn write_result<T>(
    out: *mut T,
    compute: impl FnOnce() -> Result<T, DemoError> + std::panic::UnwindSafe,
) -> i32 {
    if out.is_null() {
        return ENGINE_ERROR;
    }
    match catch_unwind(compute) {
        Ok(Ok(value)) => {
            // The C caller provides writable, aligned storage for one T.
            unsafe { out.write(value) };
            SUCCESS
        }
        Ok(Err(DemoError::ArrivalRate)) => INVALID_RATE,
        Ok(Err(DemoError::Counters)) => INVALID_COUNTERS,
        Ok(Err(DemoError::Replications)) => INVALID_REPLICATIONS,
        Ok(Err(DemoError::Configuration)) | Err(_) => ENGINE_ERROR,
    }
}

/// # Safety
/// A non-null output pointer must be aligned and writable for one QueueDefaults.
#[no_mangle]
pub unsafe extern "C" fn queue_demo_defaults(out: *mut QueueDefaults) -> i32 {
    write_result(out, defaults)
}

/// # Safety
/// A non-null output pointer must be aligned and writable for one QueueResults.
#[no_mangle]
pub unsafe extern "C" fn queue_demo_run(
    rate: f64,
    counters: u32,
    replications: u32,
    out: *mut QueueResults,
) -> i32 {
    write_result(out, || run(rate, counters, replications))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_bundled_experiment() {
        let mut inputs = std::mem::MaybeUninit::uninit();
        assert_eq!(unsafe { queue_demo_defaults(inputs.as_mut_ptr()) }, SUCCESS);
        let inputs = unsafe { inputs.assume_init() };
        let original = demo::bundled_config().unwrap();
        let actual = run(
            inputs.peak_rate,
            inputs.regular_counters,
            inputs.replications,
        )
        .unwrap();
        assert_eq!(actual.seed, original.seed);
        assert_eq!(actual.replications as usize, original.replications);
        for (actual, expected) in actual.scenarios.iter().zip(experiment::evaluate(&original)) {
            assert_eq!(actual.mean_wait_minutes, expected.wait.unwrap().mean);
            assert_eq!(actual.over_target_pct, expected.over_target_pct.unwrap());
            assert_eq!(actual.slot_queues.as_slice(), expected.slot_queues);
        }
    }

    #[test]
    fn repeated_runs_use_the_same_seed_and_updated_inputs() {
        let mut initial = QueueResults::default();
        let mut updated = QueueResults::default();
        let mut repeated = QueueResults::default();
        assert_eq!(
            unsafe { queue_demo_run(37.0, 2, 30, &mut initial) },
            SUCCESS
        );
        assert_eq!(
            unsafe { queue_demo_run(50.0, 2, 30, &mut updated) },
            SUCCESS
        );
        assert_eq!(
            unsafe { queue_demo_run(37.0, 2, 30, &mut repeated) },
            SUCCESS
        );
        assert_eq!(initial, repeated);
        for (earlier, later) in initial.scenarios.iter().zip(updated.scenarios) {
            assert_ne!(earlier.mean_wait_minutes, later.mean_wait_minutes);
            assert_ne!(earlier.slot_queues, later.slot_queues);
        }
        let higher_staffing = run(37.0, 3, 30).unwrap();
        assert!(
            higher_staffing.scenarios[0].mean_wait_minutes < initial.scenarios[0].mean_wait_minutes
        );
    }

    #[test]
    fn invalid_calls_leave_existing_output_in_place() {
        let mut output = run(37.0, 2, 30).unwrap();
        let previous = run(37.0, 2, 30).unwrap();
        for rate in [f64::NAN, f64::INFINITY, 0.0, 201.0] {
            assert_eq!(
                unsafe { queue_demo_run(rate, 2, 30, &mut output) },
                INVALID_RATE
            );
        }
        for counters in [0, 1, 9] {
            assert_eq!(
                unsafe { queue_demo_run(37.0, counters, 30, &mut output) },
                INVALID_COUNTERS
            );
        }
        for replications in [0, 1, 10_001, u32::MAX] {
            assert_eq!(
                unsafe { queue_demo_run(37.0, 2, replications, &mut output) },
                INVALID_REPLICATIONS
            );
        }
        assert_eq!(
            unsafe { queue_demo_run(37.0, 2, 30, std::ptr::null_mut()) },
            ENGINE_ERROR
        );
        assert_eq!(output, previous);
    }

    #[test]
    fn replication_count_changes_only_the_sample_size() {
        let short = run(37.0, 2, 30).unwrap();
        let long = run(37.0, 2, 1_000).unwrap();
        assert_eq!((short.replications, long.replications), (30, 1_000));
        assert_eq!(short.seed, long.seed);
        for (short, long) in short.scenarios.iter().zip(&long.scenarios) {
            assert_ne!(short.mean_wait_minutes, long.mean_wait_minutes);
        }
        for replications in [demo::MINIMUM_REPLICATIONS, demo::MAXIMUM_REPLICATIONS] {
            let config = demo::config(37.0, 2, replications).unwrap();
            assert_eq!(config.replications, replications as usize);
        }
    }

    #[test]
    fn reduced_lunch_roster_stays_in_place() {
        let config = demo::config(50.0, 4, 30).unwrap();
        assert_eq!(config.slots[2].arrivals_per_hour, 50.0);
        assert_eq!(config.slots[3].counters, 1);
        assert!(config
            .slots
            .iter()
            .enumerate()
            .all(|(index, slot)| index == 3 || slot.counters == 4));
        assert_eq!(config.scenarios().count(), SCENARIO_COUNT);
    }
}
