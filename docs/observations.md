# Observation guide

Record two or three registration days if access and timing permit. Separate visits and staffing changes into the two CSV templates. Use anonymous visit IDs such as `V001` and record times consistently as `HH:MM:SS`.

| Visit field | Recording rule |
| --- | --- |
| date, visit_id | Observation date and an anonymous identifier unique within that date |
| request_type | Use `document`, `registration`, `fee` or `other` |
| arrival_time | When the student joins the physical queue |
| service_start_time, service_end_time | Record both times for a student who starts and completes service |
| queue_exit_time | Record the departure time when the student leaves while waiting or is released at closing |
| outcome | Use `served`, `abandoned`, `released_at_closing` or `unknown` |

Staffing rows mark the observed start and end of each interval with a constant number of active counters. Record the opening queue count and the policy for people still waiting at closing along with the day's observation notes. Calculate slot arrival rates using the actual duration observed across days, including intervals with zero arrivals.

Use copies of the templates rather than overwriting them. Keep completed observations in a separate local file such as `data/observations.csv`. Publish the empty templates and aggregated inputs with the code. The simulator reads its parameters from TOML. Transfer estimates from the observation sheets into a new copy of `config/demo.toml` and update the data source description.

When observations are unavailable, use the included synthetic configuration and describe the findings as outcomes for the modeled scenario. A small or incomplete observation set should be documented alongside the parameters it supports.
