#!/usr/bin/env python3
import csv
import os
import re
import sys
import time
from datetime import datetime


def read_stat(pid):
    with open(f"/proc/{pid}/stat", "r", encoding="ascii") as stat_file:
        data = stat_file.read()
    fields = data[data.rfind(")") + 2 :].split()
    state = fields[0]
    utime = int(fields[11])
    stime = int(fields[12])
    return state, utime + stime


def read_rss_mib(pid):
    try:
        with open(f"/proc/{pid}/status", "r", encoding="ascii") as status_file:
            for line in status_file:
                if line.startswith("VmRSS:"):
                    return int(line.split()[1]) / 1024.0
    except (FileNotFoundError, ProcessLookupError, PermissionError):
        pass
    return 0.0


def read_mem_available_mib():
    try:
        with open("/proc/meminfo", "r", encoding="ascii") as meminfo:
            for line in meminfo:
                if line.startswith("MemAvailable:"):
                    return int(line.split()[1]) / 1024.0
    except OSError:
        pass
    return 0.0


def read_latest_fps(engine_log):
    fps = ""
    try:
        with open(engine_log, "r", encoding="utf-8", errors="replace") as log_file:
            for line in log_file:
                match = re.search(r"Project FPS:\s+(\d+)", line)
                if match:
                    fps = match.group(1)
    except OSError:
        pass
    return fps


def main():
    if len(sys.argv) < 4:
        print("usage: perf_monitor.py PID CSV_LOG ENGINE_LOG [INTERVAL]", file=sys.stderr)
        return 2

    pid = int(sys.argv[1])
    csv_path = sys.argv[2]
    engine_log = sys.argv[3]
    interval = float(sys.argv[4]) if len(sys.argv) > 4 else 1.0
    clock_ticks = os.sysconf("SC_CLK_TCK")

    try:
        _, last_ticks = read_stat(pid)
    except (FileNotFoundError, ProcessLookupError):
        return 0

    start = time.monotonic()
    last_time = start
    write_header = not os.path.exists(csv_path) or os.path.getsize(csv_path) == 0

    with open(csv_path, "a", newline="", encoding="utf-8") as csv_file:
        writer = csv.writer(csv_file)
        if write_header:
            writer.writerow([
                "timestamp",
                "elapsed_seconds",
                "pid",
                "cpu_percent",
                "godot_rss_mib",
                "system_mem_available_mib",
                "fps",
            ])
            csv_file.flush()

        while True:
            time.sleep(interval)
            now = time.monotonic()
            try:
                state, ticks = read_stat(pid)
            except (FileNotFoundError, ProcessLookupError):
                break

            elapsed = now - start
            wall_delta = now - last_time
            cpu_percent = 0.0
            if wall_delta > 0:
                cpu_percent = 100.0 * ((ticks - last_ticks) / clock_ticks) / wall_delta

            writer.writerow([
                datetime.now().isoformat(timespec="seconds"),
                f"{elapsed:.3f}",
                pid,
                f"{cpu_percent:.2f}",
                f"{read_rss_mib(pid):.2f}",
                f"{read_mem_available_mib():.2f}",
                read_latest_fps(engine_log),
            ])
            csv_file.flush()

            last_time = now
            last_ticks = ticks
            if state == "Z":
                break

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
