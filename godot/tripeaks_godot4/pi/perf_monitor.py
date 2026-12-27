#!/usr/bin/env python3
import csv
import os
import re
import subprocess
import sys
import time
from datetime import datetime

HEALTH_KEYS = [
    "temperature_celsius",
    "arm_frequency_mhz",
    "core_voltage",
    "throttled_hex",
    "under_voltage_now",
    "frequency_capped_now",
    "throttled_now",
    "soft_temperature_limit_now",
    "under_voltage_occurred",
    "frequency_capping_occurred",
    "throttling_occurred",
    "soft_temperature_limit_occurred",
]

THROTTLE_BITS = [
    (0x1, "under_voltage_now"),
    (0x2, "frequency_capped_now"),
    (0x4, "throttled_now"),
    (0x8, "soft_temperature_limit_now"),
    (0x10000, "under_voltage_occurred"),
    (0x20000, "frequency_capping_occurred"),
    (0x40000, "throttling_occurred"),
    (0x80000, "soft_temperature_limit_occurred"),
]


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
                # Godot 4.8 prints "Editor FPS:" for editor builds and
                # "Project FPS:" for exported games.
                match = re.search(r"(?:Project|Editor) FPS:\s+(\d+)", line)
                if match:
                    fps = match.group(1)
    except OSError:
        pass
    return fps


def vcgencmd(*args):
    try:
        return subprocess.check_output(
            ["vcgencmd", *args],
            stderr=subprocess.DEVNULL,
            timeout=1,
        ).decode("ascii", "replace").strip()
    except (OSError, subprocess.SubprocessError):
        return ""


def read_temperature_celsius():
    try:
        with open("/sys/class/thermal/thermal_zone0/temp", "r", encoding="ascii") as temp_file:
            return f"{int(temp_file.read().strip()) / 1000.0:.1f}"
    except (OSError, ValueError):
        pass
    output = vcgencmd("measure_temp")
    match = re.search(r"temp=([0-9.]+)", output)
    return match.group(1) if match else ""


def read_arm_frequency_mhz():
    output = vcgencmd("measure_clock", "arm")
    match = re.search(r"=(\d+)", output)
    if match:
        return f"{int(match.group(1)) / 1000000.0:.0f}"
    try:
        with open("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq", "r", encoding="ascii") as freq_file:
            return f"{int(freq_file.read().strip()) / 1000.0:.0f}"
    except (OSError, ValueError):
        return ""


def collect_pi_health():
    health = {key: "" for key in HEALTH_KEYS}
    health["temperature_celsius"] = read_temperature_celsius()
    health["arm_frequency_mhz"] = read_arm_frequency_mhz()

    volts_output = vcgencmd("measure_volts")
    volts_match = re.search(r"volt=([0-9.]+)V", volts_output)
    if volts_match:
        health["core_voltage"] = volts_match.group(1)

    throttled_output = vcgencmd("get_throttled")
    throttled_match = re.search(r"throttled=(0x[0-9a-fA-F]+)", throttled_output)
    if throttled_match:
        throttled_hex = throttled_match.group(1)
        health["throttled_hex"] = throttled_hex
        throttled_value = int(throttled_hex, 16)
        for bit, key in THROTTLE_BITS:
            health[key] = "1" if throttled_value & bit else "0"

    return health


def main():
    if len(sys.argv) < 4:
        print("usage: perf_monitor.py PID CSV_LOG ENGINE_LOG [INTERVAL]", file=sys.stderr)
        return 2

    pid = int(sys.argv[1])
    csv_path = sys.argv[2]
    engine_log = sys.argv[3]
    interval = float(sys.argv[4]) if len(sys.argv) > 4 else 1.0
    health_interval = float(os.environ.get("TRIPEAKS_HEALTH_INTERVAL", "5"))
    clock_ticks = os.sysconf("SC_CLK_TCK")

    try:
        _, last_ticks = read_stat(pid)
    except (FileNotFoundError, ProcessLookupError):
        return 0

    start = time.monotonic()
    last_time = start
    last_health_time = start - health_interval
    health = {key: "" for key in HEALTH_KEYS}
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
                *HEALTH_KEYS,
            ])
            csv_file.flush()

        while True:
            time.sleep(interval)
            now = time.monotonic()
            try:
                state, ticks = read_stat(pid)
            except (FileNotFoundError, ProcessLookupError):
                break

            if now - last_health_time >= health_interval:
                health = collect_pi_health()
                last_health_time = now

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
                *[health[key] for key in HEALTH_KEYS],
            ])
            csv_file.flush()

            last_time = now
            last_ticks = ticks
            if state == "Z":
                break

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
