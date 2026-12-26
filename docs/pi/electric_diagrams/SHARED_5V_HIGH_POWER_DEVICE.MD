# Sharing one 5 V supply between the Pi and a high-power device

Use this pattern when a Raspberry Pi and a high-current 5 V device share the
same USB supply or battery, while a Pi GPIO carries only the low-current data
or control signal.

The central rule is:

> Split power at the supply or distribution board. Do not route the device's
> power through the Raspberry Pi.

The Pi's 5 V header pins are connected to the Pi's 5 V rail, but they are not
high-current power outputs for external loads. A GPIO is a 3.3 V logic pin and
must never supply device power.

## Power distribution diagram

```text
                         5 V USB supply / battery
              rated for Pi current + device current + margin
                                  +
                                  |
                             main switch
                                  |
                              main fuse
                                  |
                    +-------------+-------------+
                    |                           |
              Pi branch fuse             device branch fuse
                2-3 A                   sized for device
                    |                           |
                    |                    +------+------+
             +------+------+             |  5 V power  |
             | Raspberry Pi|             |  input      |
             | 5 V input   |             |             |
             |             |             |  High-power |
             |             |             |  5 V device |
             |             |             |             |
             | GPIO data   |-------------|  DATA IN    |
             |             |   through   |             |
             |             |   level     |             |
             |             |   shifter   |             |
             |             |   if needed |             |
             | GND         |-------------|  GND        |
             +-------------+             +-------------+
                    |                           |
                    +-------------+-------------+
                                  |
                         common 0 V / ground
                                  |
                            power supply -
```

Power and ground should branch close to the supply or at a fused power
distribution board. Keep the high-current loop out of the Pi entirely.

### Power supply sizing

```text
required supply current >= Pi maximum current
                         + device maximum current
                         + 20-30% margin
```

For example, a Pi 3B with a 2.5 A supply requirement plus a device that can
draw 5 A should not be powered from a small USB charger. Use a supply and
wiring suitable for roughly 8 A or more, depending on the real continuous and
peak loads.

### Battery caution

A bare lithium cell or battery pack is not automatically a safe 5 V source.
Use a battery pack with its own protection/BMS and a regulator that can supply
the peak current. Batteries may also need a charger, undervoltage cutoff,
reverse-polarity protection, and a safe mechanical enclosure.

## Raspberry Pi power-input note

Prefer the Pi's normal micro-USB power input when using a USB supply.

It is possible to back-power many Pi models through the 5 V and GND header
pins, but that power enters the Pi downstream of its normal input path and
must be a clean, well-regulated 5 V supply. Do not connect two independent
5 V supplies to the Pi and an add-on board unless the board is explicitly
designed for that. The Raspberry Pi HAT design guide discusses the required
back-powering precautions:

<https://github.com/raspberrypi/hats/blob/master/designguide.md>

## GPIO data connection

The GPIO carries only logic. Even a high-power device's data input normally
uses very little current; the power current flows through the separate 5 V and
GND branch.

### Pi output to a 5 V device input

Use a level shifter when the device requires 5 V logic or when its datasheet
does not guarantee reliable 3.3 V input high levels.

```text
Pi GPIO --[330 ohm]-------------------> 74AHCT125 input (A)
74AHCT125 output (Y) ------------------> device DATA IN
74AHCT125 VCC ------------------------ 5 V
74AHCT125 GND ------------------------ common ground
74AHCT125 OE ------------------------- GND (channel enabled)
```

A `74AHCT125` or `74HCT245` is appropriate for fast one-way signals such as
addressable LED data. For I2C or another bidirectional open-drain bus, use a
bidirectional MOSFET level-shifter module instead.

### Device output to a Pi input

Never connect a 5 V device output directly to a Pi GPIO. Use a level shifter,
or for a slow one-way signal use a resistive divider:

```text
device DATA OUT --[10 kohm]--+------------ Pi GPIO input
                             |
                          [20 kohm]
                             |
                            GND
```

This divides 5 V to approximately 3.3 V.

### If the device accepts 3.3 V logic

Some 5 V-powered devices reliably accept 3.3 V as a logic-high input. If the
datasheet explicitly permits that, the level shifter can be omitted:

```text
Pi GPIO --[330-470 ohm]------------ device DATA IN
Pi GND --------------------------- device GND
```

Do not assume this from the power voltage alone. Check the input-high voltage
specification (`VIH`) in the device's datasheet.

## Additional protection for difficult loads

- Put capacitance near the high-power device where appropriate, commonly
  470-1000 uF electrolytic plus 0.1 uF ceramic for pulsed loads such as LED
  strips. Follow the device-specific recommendation when one exists.
- Motors, solenoids, relays, heaters, and other inductive or high-inrush loads
  need a proper driver. Do not drive them directly from a GPIO. Inductive
  loads need flyback protection unless the driver module already provides it.
- If the device is controlled by power switching rather than a data signal,
  use a suitable MOSFET/relay driver rated for the load and logic level.
- Use adequately thick wire for the high-current branch. Thin jumper wires and
  breadboard rails are not appropriate for several amperes.
- Connect grounds together at a low-impedance common point. Do not rely on a
  long thin jumper wire as the only high-current ground return.

## Off-the-shelf hardware that can handle parts of this

A normal Raspberry Pi case is only mechanical protection. It generally does
**not** provide fused power distribution, a battery UPS, high-current screw
terminals, or 3.3 V-to-5 V logic conversion. The usual practical answer is a
case/enclosure plus one or more of the following boards.

| Option | What it handles | What it does not handle | Notes |
| --- | --- | --- | --- |
| Fused DC power-distribution board | Splitting one DC supply into fused branches with screw terminals | Pi power regulation, battery management, GPIO level shifting | Generic boards such as the Electronics-Salon 5-32 V fused distribution modules are close to the power-distribution part of the diagram. Mount one inside a project/DIN enclosure. Example: <https://electronics-salon.com/products/screw-mount-10-position-power-distribution-fuse-module-board-for-5-to-32v> |
| Electrokit EKM002 Power Supply HAT | Powering Pi 3/4/5 from a regulated 6-32 V DC source at 5.1 V, with expansion/5 V output connections | Battery backup and data level shifting | Documentation says it supports Pi 3, 4, and 5 and has input pads that can splice power for peripherals. The 5 A output is shared by everything, so it is not unlimited. <https://docs.electrokit.com/en/modules/EKM002/> |
| Geekworm X1209 UPS HAT | Battery-backed 5.1 V / 6 A power for Pi 3B/3B+ and accessories, with XH2.54 5 V output connectors | Data level shifting; independent per-device fusing may still be needed | Closest UPS-style option for the Pi 3B family. The 6 A rating is total output shared across the Pi and peripherals, not spare capacity for one device. <https://geekworm.com/products/x1209> |
| Sequent Eight MOSFETS HAT | Switching high-current loads using protected MOSFET outputs; wide-input versions can also power the Pi | Serial/LED data-level conversion; it is a load driver, not a generic data interface | Appropriate when the "device" is a motor/heater/light/solenoid that the Pi switches or PWMs. Advertised compatibility covers Raspberry Pi models up to 5 and includes high-current outputs plus an onboard supply for the Pi. <https://sequentmicrosystems.com/products/eight-mosfets-8-layer-stackable-card-for-raspberry-pi> |
| DIN-rail industrial enclosure/system | Mechanical mounting, screw terminals, protected wide-voltage power input in some products | Usually much more expensive; exact Pi model compatibility varies | RasPiBox Open V3 is an example with terminals, prototype area, and a 5 V/4 A regulator, but it targets Pi 4/5 rather than the Pi 3B. <https://www.hwhardsoft.de/english/projects/rasppibox-open/> |

### Practical conclusion for the Pi 3B

There is no common simple Pi 3B case that completely implements the diagram,
including fused high-current distribution *and* GPIO level shifting. The
closest off-the-shelf routes are:

1. **Power-only / battery-backed device:** use a UPS/power HAT such as the
   X1209 or a power-supply HAT such as the EKM002, then add the correct data
   level shifter separately.
2. **Switched high-current load:** use a MOSFET HAT or external MOSFET driver
   instead of connecting the load as a data-powered device.
3. **Generic custom build:** use a project box or DIN-rail enclosure with a
   fused distribution board, terminal blocks, and a small level-shifter board.

Product compatibility, current ratings, and availability should be rechecked
before purchase. Marketing current ratings are often total ratings shared by
the Pi, USB devices, and every external output.
