# Model specification

## Research question

During a registration day, how much does opening an extra counter in the busiest time slot change the mean wait, and does the resulting mean fall below 15 minutes? What happens to the wait for document and other requests if an existing counter is dedicated to documents?

## System

- A replication models one office from opening through the final outcome for everyone admitted. One student visit is an entity. A counter handles one visit at a time.
- S0 uses the scheduled counters and a shared first-in, first-out queue.
- S1 adds a general-purpose counter in the slot with the highest input arrival rate. Ties select the earliest slot. The extra counter finishes its current service when the slot ends.
- S2 dedicates one of the scheduled counters to document requests whenever two or more counters are open. Each group is served in arrival order. If only one counter is open, it serves both groups from the shared queue in arrival order. S2 is applicable when the schedule includes a slot with at least two counters.
- There are no new admissions at or after closing. The configured closing policy either allows the final regular roster to serve the existing queue or releases everyone still waiting. Services already in progress finish in either case.
- The simulator tracks new arrivals, completions, patience deadlines and staffing changes. At simultaneous events it updates the roster, records completions, processes patience deadlines, adds arrivals and dispatches service in that order. Students have left the queue by the time their patience expires.

## Random inputs

| Input | Demonstration model | Estimation with observations |
| --- | --- | --- |
| Arrivals | Poisson process with a constant rate within each time slot | Visits in the slot divided by total observed exposure in hours for that slot |
| Request type | Categorical with four probabilities | Category counts divided by all visits with a known type |
| Service duration | Lognormal by request type | Subtract service start from service end. Inspect the positive durations by category. Compare lognormal and gamma using Q–Q plots when sample sizes permit |
| Patience | Exponential with a configurable mean | Treat a recorded abandonment as an observed duration. Treat service starts and a closing cutoff as right-censored. For an exponential model, estimate the mean as total at-risk waiting time divided by the number of observed abandonments when that count is informative |
| Opening queue | Configured count with elapsed wait measured from opening | Record students already waiting and the office opening time |

The demonstration uses an empty opening queue, eight hourly slots, one counter during the lunch slot, and two otherwise. The 11:00–12:00 peak, service durations and patience are synthetic. The optional initial queue uses the same request and patience model as newly admitted visits. Any wait accumulated before opening is outside the simulation clock.

## Experiment and measures

Each synthetic day is generated once and shared by all staffing scenarios. Independent day seeds support 1,000 replications by default, and the count can be changed in the app or with `--replications`. The 95% t intervals use the day-level mean and the paired change from S0. A negative change indicates a shorter wait. Days with no service starts contribute to operational counts but have no mean waiting time. A paired comparison requires a mean on both corresponding days.

- Waiting time is service start minus arrival. P90 is the nearest-rank 90th percentile among pooled service starts. The share over the target uses the same group and a strict threshold.
- Abandonment is the share of all admitted visits that reach a patience deadline before service. The closing queue counts people waiting immediately before closing. If the closing policy releases them, they are reported separately from patience-related departures.
- The time-weighted queue is the integral of the number waiting divided by elapsed open time. It is reported by slot and across the day. The maximum is the largest observed queue across replications.
- Counter utilization divides busy scheduled counter-minutes by scheduled counter-minutes. This measure uses regular opening hours and the active roster. Work continuing beyond an assigned shift still contributes to completions.
- The document versus other comparison uses pooled mean waits within each group. The patience sensitivity analysis repeats the scenarios with mean patience at two-thirds and one-and-a-half times the configured value.

## Verification and validation

With one counter, arrivals at minutes 0, 2 and 4 and service durations of 5, 3 and 2 yield service starts at 0, 5 and 8 and waits of 0, 3 and 4. The test suite also checks the closing rule, abandonment, document routing, extra-counter shift boundaries and confidence intervals.

If an independent observation day is available, hold it back from fitting and compare observed and simulated waiting and queue patterns. The demonstration establishes that the simulator runs and that the scenarios can be compared under the stated assumptions. Field calibration and validation require office observations.

## References

- Banks, J., Carson, J. S., Nelson, B. L., & Nicol, D. M. (2010). *Discrete-Event System Simulation*. 5th ed. Pearson.
- Law, A. M. (2015). *Simulation Modeling and Analysis*. 5th ed. McGraw-Hill Education.
