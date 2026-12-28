# Raspberry Pi undervoltage and performance

Undervoltage means the Pi's **5 V input rail is dipping below the
firmware's safe threshold**. It is usually a power-supply, cable,
connector, or shared-load problem — not a software problem and not the
same thing as high-temperature throttling.

When the firmware detects undervoltage it protects the board by
reducing or capping clocks. On this Pi 3 the observed effect was the
ARM clock dropping from the nominal **1200 MHz** to about **600 MHz**,
so CPU-heavy work can lose roughly half its performance while the flag
is active. Performance can also fluctuate as the voltage dips and
recovers, which produces stutter and inconsistent benchmarks.

## Check the current state

From the repository root:

```bash
./scripts/pi/health-check.sh
```

Direct firmware checks:

```bash
vcgencmd get_throttled
vcgencmd measure_clock arm
vcgencmd measure_temp
vcgencmd measure_volts
```

`measure_volts` reports the SoC core voltage rail, not the 5 V input
supply. A normal-looking `volt=1.2000V` does **not** rule out
undervoltage on the micro-USB input.

## Decode `get_throttled`

The result is a bitfield:

| Bit | Hex | Meaning |
| --- | --- | --- |
| 0 | `0x1` | under-voltage is active now |
| 1 | `0x2` | ARM frequency is capped now |
| 2 | `0x4` | throttling is active now |
| 3 | `0x8` | soft temperature limit is active now |
| 16 | `0x10000` | under-voltage has occurred since boot |
| 17 | `0x20000` | frequency capping has occurred since boot |
| 18 | `0x40000` | throttling has occurred since boot |
| 19 | `0x80000` | soft temperature limiting has occurred since boot |

Example from this machine:

```text
throttled=0x50005
```

That decodes as:

```text
0x1     under-voltage active now
0x4     throttling active now
0x10000 under-voltage occurred since boot
0x40000 throttling occurred since boot
```

There were no temperature-limit bits. The matching health check showed:

```text
Temperature: 46.2°C
Core voltage: 1.2000V
Current: under-voltage, throttled
```

So the cause was power delivery, not cooling.

History bits remain set until reboot. The low "active now" bits can
clear as soon as input power becomes stable.

## What this means for benchmarks and games

Treat any benchmark recorded while active undervoltage or throttling
bits are set as **power-constrained**, not as a clean measurement of
the software.

Effects depend on the workload:

- **CPU-bound work** — Rust builds, asset imports, software rendering,
  compression, and game logic scale almost directly with clock speed.
  A drop from 1200 MHz to 600 MHz can nearly double runtime.
- **GPU-accelerated rendering** — the VideoCore IV may still do much of
  the frame work, so a simple 2D game can look better than expected
  even while the ARM cores are capped. The result is still not a final
  performance number.
- **Inconsistent frame times** — voltage may dip only during bursts of
  CPU, USB, Wi-Fi, display, or peripheral load. Average FPS can hide
  those drops.
- **System stability** — severe undervoltage can cause USB disconnects,
  input loss, network drops, filesystem corruption, or reboots.

## Measured example from the TriPeaks Godot 3 proof of concept

On 2026-12-26, a short physical-display X11/GLES2 run on this Pi 3
recorded approximately:

| Metric | Observed range/value |
| --- | --- |
| FPS | 34–39 |
| Godot CPU | mostly 30–41% after startup |
| Godot RSS | up to 129.5 MiB |
| Temperature | 47.2–49.4°C |
| ARM frequency | 600 MHz in every sample |
| Throttle flags | `0x50005` in every sample |

The encouraging rendering result does not invalidate the power warning:
the GPU was helping, but the ARM cores were still running at half their
nominal clock. Builds, imports, CPU-heavy scenes, and future online
play would be affected more strongly. Re-run the benchmark after fixing
power before using these numbers for a deploy-target decision.

The performance logger records these fields automatically when using:

```bash
./scripts/pi-start-display  # or any launcher that wraps
                            # scripts/pi/health-check.sh logging
```

The original TriPeaks launcher (`godot/tripeaks_godot3/run-with-health-checks.sh`)
was removed with that project; `scripts/pi/health-check.sh` still
records the same fields.

Relevant CSV columns include `arm_frequency_mhz`, `throttled_hex`,
`under_voltage_now`, `throttled_now`, `temperature_celsius`, and the
since-boot history flags.

## Common causes

Most likely, in rough order:

1. **USB charger not rated for the load** — use a good 5 V / 2.5 A
   micro-USB supply for a Pi 3. The Pi does not draw 2.5 A all the
   time; the rating provides headroom for peaks and USB peripherals.
2. **Lossy micro-USB cable** — long, thin, or worn cables often drop
   several tenths of a volt under load. Try a short, thick, known-good
   cable.
3. **Powering from the wrong source** — TV USB ports, PC USB ports,
   unpowered hubs, and low-current battery outputs are usually
   unsuitable.
4. **USB/peripheral load** — USB storage, Wi-Fi adapters, controllers,
   displays with powered converters, and HATs add peak current draw.
5. **Shared high-current devices** — LED strips, motors, or other 5 V
   devices must not pull their power through the Pi. Split power at the
   supply or distribution board; see
   [../electric_diagrams/SHARED_5V_HIGH_POWER_DEVICE.MD](../electric_diagrams/SHARED_5V_HIGH_POWER_DEVICE.MD).
6. **Battery/regulator limits** — battery-powered handheld builds need
   a regulator and battery path that can supply peak current without
   voltage sag.

## Fix and verify

1. Connect a known-good 5 V / 2.5 A supply with a short, thick cable.
2. Disconnect unnecessary USB devices for the first retest.
3. Start the game or benchmark.
4. While it is under load, run:

   ```bash
   ./scripts/pi/health-check.sh
   vcgencmd get_throttled
   vcgencmd measure_clock arm
   ```

5. Confirm the active low bits (`0x1`, `0x2`, `0x4`) are clear. Under
   load the ARM clock should be able to reach about 1200 MHz. Lower
   clocks while idle can also be normal frequency scaling, so check
   during load rather than at an idle shell.
6. Reboot if you need the since-boot history bits cleared before a
   clean benchmark run.
7. Re-run the performance measurement and compare FPS, CPU, memory,
   frequency, and throttle flags.

Do not respond to undervoltage by adding cooling. Heatsinks help only
when temperature or soft-temperature-limit bits indicate thermal
throttling; see
[../../technical/deploy_targets/raspberry_pi/heatsinks/README.MD](../../technical/deploy_targets/raspberry_pi/heatsinks/README.MD).

## Related

- `scripts/pi/health-check.sh` — quick local CPU, memory, temperature,
  power, storage, process, and service check
- `godot/tripeaks_godot3/run-with-health-checks.sh` — the TriPeaks
  launcher that recorded power/thermal health every second (removed
  with the `tripeaks_godot3` project; the scene-matched Godot 4
  counterpart was also removed; see
  [../../technical/deploy_targets/raspberry_pi/gles3_vs_gles2/](../../technical/deploy_targets/raspberry_pi/gles3_vs_gles2/)
  for the GLES2-versus-GLES3 comparison notes)
- [../electric_diagrams/](../electric_diagrams/) — safe power
  distribution for Pi peripherals
- [../../technical/deploy_targets/raspberry_pi/RASPBERRY_PI_3.MD](../../technical/deploy_targets/raspberry_pi/RASPBERRY_PI_3.MD)
  — Pi 3 deploy-target notes
