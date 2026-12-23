#!/usr/bin/env python3
"""Refresh XCTest fixtures from CLI experiment output directories."""

import csv
import json
import sys
import tomllib
from pathlib import Path


def read_rows(path):
    with path.open(encoding="utf-8", newline="") as source:
        return list(csv.DictReader(source))


def read_experiment(path):
    config = tomllib.loads((path / "run_config.toml").read_text(encoding="utf-8"))
    hourly = read_rows(path / "hourly_queue.csv")
    rows = read_rows(path / "scenario_summary.csv")
    return {
        "rate": max(slot["arrivals_per_hour"] for slot in config["slots"]),
        "replications": config["replications"],
        "hours": [entry["time_slot"].split("–")[0] for entry in hourly if entry["scenario"] == "S0"],
        "scenarios": [
            {
                "id": row["scenario"],
                "mean": float(row["mean_daily_wait_minutes"]),
                "overTarget": float(row["over_target_pct"]),
                "queues": [
                    float(entry["mean_students_waiting"])
                    for entry in hourly
                    if entry["scenario"] == row["scenario"]
                ],
            }
            for row in rows
        ],
    }


def main():
    if len(sys.argv) != 4:
        raise SystemExit("Usage: refresh-fixtures.py DEFAULT_CLI_OUTPUT RATE_50_CLI_OUTPUT REPLICATIONS_30_CLI_OUTPUT")
    fixtures = [read_experiment(Path(path)) for path in sys.argv[1:]]
    destination = Path(__file__).with_name("Fixtures") / "cli-results.json"
    destination.write_text(json.dumps(fixtures, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
