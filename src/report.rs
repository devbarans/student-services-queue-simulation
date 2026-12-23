use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

use crate::config::Config;
use crate::experiment::{Estimate, Summary};

const COLORS: [&str; 3] = ["#425774", "#076f67", "#a34b28"];
const DASHES: [&str; 3] = ["", "11 6", "3 7"];
const LEFT: f64 = 92.0;
const RIGHT: f64 = 857.0;
const TOP: f64 = 100.0;
const BOTTOM: f64 = 330.0;

pub fn write(config: &Config, rows: &[Summary], output: &Path) -> io::Result<()> {
    fs::write(output.join("queue_by_time.svg"), queue_chart(config, rows))?;
    fs::write(output.join("wait_by_request.svg"), wait_chart(rows))?;
    fs::write(output.join("report.html"), summary_page(config, rows))?;
    Ok(())
}

fn chart(title: &str, description: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 920 435" role="img" aria-label="{title}"><style>text{{font-family:system-ui,sans-serif;fill:#193249}}.muted{{fill:#445b70}}</style><rect width="920" height="435" fill="#fff"/><text x="46" y="45" font-size="25" font-weight="700">{title}</text><text class="muted" x="46" y="72" font-size="15">{description}</text>"##
    )
}

fn axis(svg: &mut String, maximum: f64) -> f64 {
    let step = (maximum / 4.0).ceil().max(1.0);
    let limit = step * 4.0;
    for index in 0..=4 {
        let value = f64::from(index) * step;
        let y = height(value, limit);
        writeln!(
            svg,
            r##"<line x1="{LEFT}" y1="{y}" x2="{RIGHT}" y2="{y}" stroke="#dce5eb"/><text class="muted" x="76" y="{}" font-size="13" text-anchor="end">{value:.0}</text>"##,
            y + 4.0
        )
        .unwrap();
    }
    limit
}

fn height(value: f64, limit: f64) -> f64 {
    BOTTOM - (BOTTOM - TOP) * value / limit
}

fn legend(svg: &mut String, rows: &[Summary]) {
    for (index, row) in rows.iter().enumerate() {
        let x = 92 + index * 252;
        writeln!(
            svg,
            r#"<line x1="{x}" y1="396" x2="{}" y2="396" stroke="{}" stroke-width="5" stroke-dasharray="{}"/><text x="{}" y="401" font-size="15">{} {} </text>"#,
            x + 33,
            COLORS[index],
            DASHES[index],
            x + 45,
            row.scenario.id(),
            row.scenario.label(),
        )
        .unwrap();
    }
}

fn queue_chart(config: &Config, rows: &[Summary]) -> String {
    let mut svg = chart(
        "Queue by time of day",
        "Average number of students waiting across simulated days",
    );
    let maximum = rows
        .iter()
        .flat_map(|row| row.slot_queues.iter().copied())
        .fold(0.0, f64::max);
    let limit = axis(&mut svg, maximum);
    let duration: u32 = config.slots.iter().map(|slot| slot.minutes).sum();
    let span = (RIGHT - LEFT) / f64::from(duration);
    let mut elapsed = 0;
    let mut last_label = -f64::INFINITY;
    for slot in &config.slots {
        let x = LEFT + f64::from(elapsed) * span;
        if x - last_label >= 68.0 && RIGHT - x >= 59.0 {
            clock_label(&mut svg, x, config.opening_hour * 60 + elapsed);
            last_label = x;
        }
        elapsed += slot.minutes;
    }
    clock_label(&mut svg, RIGHT, config.opening_hour * 60 + duration);
    let peak = config.peak_slot();
    let before_peak: u32 = config.slots[..peak].iter().map(|slot| slot.minutes).sum();
    let peak_x = LEFT + f64::from(before_peak) * span;
    let peak_width = f64::from(config.slots[peak].minutes) * span;
    writeln!(
        svg,
        r##"<rect x="{peak_x:.2}" y="{TOP}" width="{peak_width:.2}" height="{}" fill="#d9eee9" fill-opacity=".61"><title>Extra-counter time slot</title></rect>"##,
        BOTTOM - TOP,
    )
    .unwrap();
    for (index, row) in rows.iter().enumerate() {
        let mut path = String::new();
        let mut elapsed = 0;
        for (slot, &queue) in config.slots.iter().zip(&row.slot_queues) {
            let y = height(queue, limit);
            let operation = if elapsed == 0 { "M" } else { "L" };
            write!(
                path,
                "{operation} {:.2} {y:.2} ",
                LEFT + f64::from(elapsed) * span
            )
            .unwrap();
            elapsed += slot.minutes;
            write!(path, "H {:.2} ", LEFT + f64::from(elapsed) * span).unwrap();
        }
        writeln!(
            svg,
            r#"<path d="{path}" stroke="{}" stroke-width="3" stroke-dasharray="{}" fill="none"><title>{}</title></path>"#,
            COLORS[index], DASHES[index], row.scenario.label()
        )
        .unwrap();
    }
    legend(&mut svg, rows);
    svg.push_str("</svg>\n");
    svg
}

fn clock_label(svg: &mut String, x: f64, minutes: u32) {
    writeln!(
        svg,
        r#"<text class="muted" x="{x:.2}" y="354" font-size="13" text-anchor="middle">{:02}:{:02}</text>"#,
        minutes / 60,
        minutes % 60,
    )
    .unwrap();
}

fn wait_chart(rows: &[Summary]) -> String {
    let mut svg = chart(
        "Wait by request group",
        "Pooled mean among students who started service, in minutes",
    );
    let maximum = rows
        .iter()
        .flat_map(|row| [row.document_wait, row.other_wait])
        .flatten()
        .fold(0.0, f64::max);
    let limit = axis(&mut svg, maximum * 1.13);
    let count = rows.len() as f64;
    for (group, label) in ["Document requests", "All other requests"]
        .into_iter()
        .enumerate()
    {
        let center = LEFT + (RIGHT - LEFT) * (0.25 + group as f64 * 0.5);
        for (index, row) in rows.iter().enumerate() {
            let x = center + (index as f64 - (count - 1.0) / 2.0) * 74.0;
            let value = [row.document_wait, row.other_wait][group];
            if let Some(value) = value {
                let y = height(value, limit);
                writeln!(
                    svg,
                    r#"<rect x="{:.2}" y="{y:.2}" width="54" height="{:.2}" fill="{}"/><text x="{x:.2}" y="{:.2}" font-size="13" text-anchor="middle">{value:.1}</text>"#,
                    x - 27.0, BOTTOM - y, COLORS[index], y - 7.0,
                )
                .unwrap();
            } else {
                writeln!(
                    svg,
                    r#"<text x="{x:.2}" y="315" font-size="13" text-anchor="middle">n/a</text>"#
                )
                .unwrap();
            }
        }
        writeln!(
            svg,
            r#"<text x="{center:.2}" y="354" font-size="15" text-anchor="middle">{label}</text>"#
        )
        .unwrap();
    }
    legend(&mut svg, rows);
    svg.push_str("</svg>\n");
    svg
}

fn summary_page(config: &Config, rows: &[Summary]) -> String {
    let mut html = String::from(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Student Services Queue Simulation</title>
<style>
* { box-sizing: border-box; }
body { margin: 0; color: #193249; background: #edf2f5; font: 1rem/1.55 system-ui,sans-serif; }
main { width: min(1130px, 100%); margin: auto; padding: 3rem clamp(1rem, 5vw, 3rem); }
header { margin-bottom: 1.75rem; }
h1 { font-size: clamp(2rem, 6vw, 3.7rem); margin: 0.45em 0 0.15em; line-height: 1.03; letter-spacing: -.04em; }
h2 { font-size: 1.22rem; margin: 0 0 .75rem; }
section, figure { margin: 0 0 1rem; padding: clamp(.9rem, 3vw, 1.5rem); background: white; border: 1px solid #dce5eb; border-radius: 12px; }
small, figcaption { color: #445b70; }
figure img { display: block; width: 100%; height: auto; }
figcaption { padding-inline: .25rem; }
.source { margin: 0; color: #075e57; font-weight: 700; }
.table-container { overflow-x: auto; }
table { width: 100%; min-width: 740px; border-collapse: collapse; font-variant-numeric: tabular-nums; }
th, td { padding: .55rem .6rem; text-align: left; border-bottom: 1px solid #dce5eb; }
thead { background: #edf6f3; }
p { margin-block: .6rem; }
a { color: #075e57; }
ul { padding-left: 1.3rem; }
</style>
</head>
<body><main><header>
"#,
    );
    let peak_label = &config.slot_labels()[config.peak_slot()];
    writeln!(
        html,
        "<p class=\"source\">{}</p><h1>Student Services Queue Simulation</h1><p>{} replications per scenario, one independent registration day each · Seed {} · Extra counter open {peak_label}</p>",
        escape(&config.data_source),
        config.replications,
        config.seed,
    )
    .unwrap();
    html.push_str("</header><section><h2>Scenario comparison</h2><div class=\"table-container\"><table><thead><tr><th scope=\"col\">Scenario</th><th scope=\"col\">Mean wait<br>(95% CI), min</th><th scope=\"col\">Change vs S0<br>(95% CI), min</th><th scope=\"col\">P90 wait<br>(min)</th>");
    write!(
        html,
        "<th scope=\"col\">Over {} min</th>",
        config.target_wait_minutes
    )
    .unwrap();
    html.push_str(
        "<th scope=\"col\">Abandoned</th><th scope=\"col\">Counter use</th></tr></thead><tbody>",
    );
    for row in rows {
        writeln!(
            html,
            "<tr><th scope=\"row\">{} {}</th><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            row.scenario.id(),
            row.scenario.label(),
            formatted_estimate(row.wait),
            formatted_estimate(row.difference),
            formatted_number(row.p90, ""),
            formatted_number(row.over_target_pct, "%"),
            formatted_number(row.abandonment_pct, "%"),
            formatted_number(row.utilization_pct, "%"),
        ).unwrap();
    }
    html.push_str("</tbody></table></div><p><small>Wait and change intervals use the simulated day as the unit of analysis. Other percentages are pooled across days. The target applies to daily mean waiting.</small></p>");
    if let Some(estimate) = rows[1].wait {
        if let Some((low, high)) = estimate.interval {
            let interpretation = if high < config.target_wait_minutes {
                "The entire interval is below the target."
            } else if low > config.target_wait_minutes {
                "The entire interval is above the target."
            } else {
                "The interval includes the target."
            };
            writeln!(
                html,
                "<p><strong>S1 target check.</strong> The 95% interval for mean wait is [{low:.2}, {high:.2}] minutes. {interpretation}</p>"
            )
            .unwrap();
        }
    }
    html.push_str(r#"</section>
<figure><img src="queue_by_time.svg" alt="Stepped lines for mean queue length by time slot and staffing scenario"><figcaption>Shading identifies the time slot when the extra counter is open in S1.</figcaption></figure>
<figure><img src="wait_by_request.svg" alt="Grouped bars showing average waits for document and other requests"><figcaption>Each bar includes students who started service in its request group.</figcaption></figure>
<section><h2>Data files</h2>
<ul>
<li><a href="scenario_summary.csv">Scenario summary and confidence intervals</a></li>
<li><a href="replication_metrics.csv">Day-level results</a></li>
<li><a href="hourly_queue.csv">Average queue by time slot</a></li>
<li><a href="patience_sensitivity.csv">Sensitivity to assumed student patience</a></li>
<li><a href="run_config.toml">Inputs and seed used for this run</a></li>
</ul></section></main></body></html>
"#);
    html
}

fn formatted_estimate(estimate: Option<Estimate>) -> String {
    let Some(estimate) = estimate else {
        return "—".into();
    };
    match estimate.interval {
        Some((low, high)) => format!("{:.2} [{low:.2}, {high:.2}]", estimate.mean),
        None => format!("{:.2}", estimate.mean),
    }
}

fn formatted_number(number: Option<f64>, suffix: &str) -> String {
    number
        .map(|value| format!("{value:.2}{suffix}"))
        .unwrap_or_else(|| "—".into())
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
