#!/usr/bin/env bash
# Quick Raspberry Pi health summary: CPU, memory, storage, temperature,
# power/throttling flags, top processes, and failed systemd services.
#
# Usage:
#   ./scripts/pi/health-check.sh
#
# Exits 0 when no warnings are found, or 1 when one or more quick checks
# need attention.

set -euo pipefail

warnings=()

add_warning() {
    warnings+=("$1")
}

join_by() {
    local delimiter="$1"
    shift
    local first=1
    local item
    for item in "$@"; do
        if ((first)); then
            printf '%s' "$item"
            first=0
        else
            printf '%s%s' "$delimiter" "$item"
        fi
    done
}

print_section() {
    printf '\n== %s ==\n' "$1"
}

read_cpu_times() {
    local cpu user nice system idle iowait irq softirq steal guest guest_nice
    read -r cpu user nice system idle iowait irq softirq steal guest guest_nice < /proc/stat
    local active=$((user + nice + system + irq + softirq + steal))
    local idle_all=$((idle + iowait))
    printf '%s %s\n' "$active" "$idle_all"
}

printf 'Pi health check: %s\n' "$(date '+%Y-%m-%d %H:%M:%S %Z')"
printf 'Host: %s\n' "$(hostname)"
printf 'Uptime: %s\n' "$(uptime -p 2>/dev/null || uptime)"

print_section 'CPU'
cores=$(nproc)
read -r load_one load_five load_fifteen _ < /proc/loadavg
read -r active_before idle_before < <(read_cpu_times)
sleep 0.2
read -r active_after idle_after < <(read_cpu_times)
total_delta=$((active_after + idle_after - active_before - idle_before))
idle_delta=$((idle_after - idle_before))
if [[ "$total_delta" -gt 0 ]]; then
    cpu_usage=$(awk -v total="$total_delta" -v idle="$idle_delta" 'BEGIN { printf "%.1f", ((total - idle) / total) * 100 }')
else
    cpu_usage='0.0'
fi
load_per_core=$(awk -v load="$load_one" -v cores="$cores" 'BEGIN { printf "%.2f", load / cores }')
printf 'Cores: %s\n' "$cores"
printf 'CPU usage: %s%%\n' "$cpu_usage"
printf 'Load average: %s %s %s (1/5/15 min, %.2f per core)\n' "$load_one" "$load_five" "$load_fifteen" "$load_per_core"
if awk -v value="$cpu_usage" 'BEGIN { exit !(value >= 90.0) }'; then
    add_warning "CPU usage is high: ${cpu_usage}%"
fi
if awk -v value="$load_per_core" 'BEGIN { exit !(value >= 1.0) }'; then
    add_warning "load average exceeds available cores: ${load_per_core} per core"
fi

print_section 'Memory'
free -h
read -r _ mem_total mem_used mem_free mem_shared mem_cache mem_available < <(free -m | awk '/^Mem:/')
read -r _ swap_total swap_used swap_free < <(free -m | awk '/^Swap:/')
if [[ "$mem_total" -gt 0 ]]; then
    mem_available_percent=$((mem_available * 100 / mem_total))
    printf 'Memory available: %s%%\n' "$mem_available_percent"
    if [[ "$mem_available_percent" -lt 15 ]]; then
        add_warning "memory available is low: ${mem_available_percent}%"
    fi
fi
if [[ "$swap_total" -gt 0 ]]; then
    swap_used_percent=$((swap_used * 100 / swap_total))
    printf 'Swap used: %s%%\n' "$swap_used_percent"
    if [[ "$swap_used_percent" -gt 50 ]]; then
        add_warning "swap usage is high: ${swap_used_percent}%"
    fi
else
    printf 'Swap: not configured\n'
fi

print_section 'Temperature and power'
if [[ -r /proc/device-tree/model ]]; then
    printf 'Model: %s\n' "$(tr -d '\0' < /proc/device-tree/model)"
fi
printf 'Suggested temperatures: aim for <70°C; 70-79°C is warm; >=80°C needs better cooling; ~85°C may throttle.\n'
temperature_celsius=''
if command -v vcgencmd >/dev/null 2>&1; then
    temperature_celsius=$(vcgencmd measure_temp 2>/dev/null | awk -F"[=']" '{print $2}')
fi
if [[ -z "$temperature_celsius" ]]; then
    for temperature_file in /sys/class/thermal/thermal_zone*/temp; do
        if [[ -r "$temperature_file" ]]; then
            temperature_celsius=$(awk '{ printf "%.1f", $1 / 1000 }' "$temperature_file")
            break
        fi
    done
fi
if [[ -n "$temperature_celsius" ]]; then
    printf 'Temperature: %s°C\n' "$temperature_celsius"
    if awk -v value="$temperature_celsius" 'BEGIN { exit !(value >= 80.0) }'; then
        printf 'Temperature status: hot\n'
        add_warning "temperature is high: ${temperature_celsius}°C"
    elif awk -v value="$temperature_celsius" 'BEGIN { exit !(value >= 70.0) }'; then
        printf 'Temperature status: warm\n'
    else
        printf 'Temperature status: normal\n'
    fi
else
    printf 'Temperature: unavailable\n'
fi

if command -v vcgencmd >/dev/null 2>&1; then
    volts=$(vcgencmd measure_volts 2>/dev/null | awk -F= '{print $2}' || true)
    if [[ -n "$volts" ]]; then
        printf 'Core voltage: %s\n' "$volts"
    fi

    throttled_hex=$(vcgencmd get_throttled 2>/dev/null | awk -F= '{print $2}' || true)
    if [[ -n "$throttled_hex" ]]; then
        throttled_value=$((throttled_hex))
        current_flags=()
        history_flags=()
        (( throttled_value & 0x1 )) && current_flags+=('under-voltage')
        (( throttled_value & 0x2 )) && current_flags+=('frequency capped')
        (( throttled_value & 0x4 )) && current_flags+=('throttled')
        (( throttled_value & 0x8 )) && current_flags+=('soft temperature limit')
        (( throttled_value & 0x10000 )) && history_flags+=('under-voltage occurred')
        (( throttled_value & 0x20000 )) && history_flags+=('frequency capping occurred')
        (( throttled_value & 0x40000 )) && history_flags+=('throttling occurred')
        (( throttled_value & 0x80000 )) && history_flags+=('soft temperature limit occurred')

        printf 'Throttle flags: %s\n' "$throttled_hex"
        if ((${#current_flags[@]})); then
            current_flags_text=$(join_by ', ' "${current_flags[@]}")
            printf 'Current: %s\n' "$current_flags_text"
            add_warning "power/thermal throttling is active: $current_flags_text"
        else
            printf 'Current: no active power/thermal throttle flags\n'
        fi
        if ((${#history_flags[@]})); then
            history_flags_text=$(join_by ', ' "${history_flags[@]}")
            printf 'Since boot: %s\n' "$history_flags_text"
            add_warning "power/thermal events since boot: $history_flags_text"
        else
            printf 'Since boot: no power/thermal events recorded\n'
        fi
    fi
else
    printf 'vcgencmd: unavailable\n'
fi

print_section 'Storage'
df -hT -x tmpfs -x devtmpfs 2>/dev/null || df -hT
root_use_percent=$(df -P / | awk 'NR == 2 { gsub(/%/, "", $5); print $5 }')
root_inode_percent=$(df -Pi / | awk 'NR == 2 { gsub(/%/, "", $5); print $5 }')
printf 'Root filesystem usage: %s%%; inode usage: %s%%\n' "$root_use_percent" "$root_inode_percent"
if [[ "$root_use_percent" -ge 90 ]]; then
    add_warning "root filesystem is nearly full: ${root_use_percent}%"
fi
if [[ "$root_inode_percent" -ge 90 ]]; then
    add_warning "root filesystem inodes are nearly exhausted: ${root_inode_percent}%"
fi
if findmnt -rn /boot/firmware >/dev/null 2>&1; then
    boot_use_percent=$(df -P /boot/firmware | awk 'NR == 2 { gsub(/%/, "", $5); print $5 }')
    printf 'Boot filesystem usage: %s%%\n' "$boot_use_percent"
    if [[ "$boot_use_percent" -ge 85 ]]; then
        add_warning "boot filesystem is nearly full: ${boot_use_percent}%"
    fi
fi

print_section 'Top processes by CPU'
ps -eo pid,comm,%cpu,%mem --sort=-%cpu | head -6

print_section 'Top processes by memory'
ps -eo pid,comm,%cpu,%mem --sort=-%mem | head -6

print_section 'System services'
failed_services=$(systemctl --failed --no-legend --plain 2>/dev/null || true)
if [[ -n "$failed_services" ]]; then
    printf '%s\n' "$failed_services"
    failed_count=$(printf '%s\n' "$failed_services" | sed '/^[[:space:]]*$/d' | wc -l)
    add_warning "failed systemd services: ${failed_count}"
else
    printf 'No failed systemd services.\n'
fi

print_section 'Summary'
if ((${#warnings[@]} == 0)); then
    printf 'OK - no quick health warnings.\n'
    exit 0
fi

printf 'WARN - %s health warning(s):\n' "${#warnings[@]}"
for warning in "${warnings[@]}"; do
    printf '  - %s\n' "$warning"
done
exit 1
