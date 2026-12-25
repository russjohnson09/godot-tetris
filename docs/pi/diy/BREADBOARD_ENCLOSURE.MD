# Breadboard enclosure notes

These notes collect the enclosure options and assembly details discussed for
housing a simple solderless breadboard on the Raspberry Pi workstation.

## Size requirements

A standard full-size 830-point solderless breadboard is approximately:

```text
165 x 55 x 9 mm
6.5 x 2.2 x 0.35 in
```

Jumper wires and components need substantial vertical clearance, so the bare
board dimensions are not enough by themselves. For a full-size breadboard,
use an enclosure with internal dimensions of at least:

```text
180 x 75 x 40 mm
7 x 3 x 1.5 in
```

A more comfortable and commonly available size is a project/junction box with
external dimensions around:

```text
200 x 120 x 75 mm
7.87 x 4.72 x 2.95 in
```

Boxes in this size family typically have internal dimensions around
192-194 x 111-114 x 68-70 mm, which leaves room for the board, jumper wires,
and cable routing.

Do not use the common 158 x 90 mm or 160 x 110 mm variants for a full-size
breadboard. They are too short once wall thickness, screw posts, and cable
clearance are considered. Smaller boxes are only appropriate for half-size or
mini breadboards.

## Candidate enclosures

### eBay multi-size clear-cover junction boxes

The eBay option discussed at approximately $6.97 is reasonable **only if the
selected variation is explicitly 200 x 120 x 75 mm or larger** and shipping is
reasonable. Multi-size listings often advertise a low price for the smallest
variant, then increase the price when a larger size is selected.

A comparable multi-size listing is:

<https://www.ebay.com/itm/196614458965>

Check the exact selected size before buying. For a full-size breadboard, the
important dimensions are the internal length and height, not only the outside
dimensions.

### Amazon clear-cover project boxes

Comparable 200 x 120 x 75 mm enclosures found during the search:

- Raculety clear-cover project box, approximately $9.99, internal size about
  191 x 111 x 68 mm:
  <https://www.amazon.com/Raculety-Waterproof-Electrical-Electronic-Enclosure/dp/B0D5B7HL4Q>
- LeMotech clear-cover project box, approximately $12.79, internal size about
  194 x 114 x 69 mm:
  <https://www.amazon.com/LeMotech-Junction-Dustproof-Waterproof-Electrical/dp/B07BPQH98D>
- Otdorpatio clear-cover project boxes, pack of two, approximately $17.99:
  <https://www.amazon.com/Otdorpatio-Waterproof-Electrical-Electronic-Enclosure/dp/B0D8JNX2ZB>

Prices and availability change, so treat these as examples rather than fixed
recommendations.

### Great Lakes Ace, Farmington Hills

Local store:

```text
Great Lakes Ace
29615 Orchard Lake Rd
Farmington Hills, MI 48334
(248) 851-3083
```

Ace mainly carries conventional electrical junction boxes. Those are usually
opaque gray plastic or metal and intended for building wiring rather than
small electronics projects. The exact clear-cover hobby project enclosure was
not found in Ace's online listings.

One possible low-cost local substitute is:

```text
Bazic clear multipurpose utility box
Ace item: 6826762
Manufacturer part: 840
Approximate size: 8 x 5.24 x 2.36 in
Price seen online: $3.99
```

Product page:

<https://www.acehardware.com/departments/storage-and-organization/office-organization/office-organization/6826762>

This is a clear snap-latch storage box rather than a junction/project box. It
should physically fit a full-size breadboard, but cable openings must be cut
or drilled, and it will not be waterproof. Live stock at the Farmington Hills
store was not verified; call the store and ask for Ace item 6826762 before
making a trip.

## Cable exit using lid spacers or washers

For an indoor low-voltage prototype, the enclosure lid can be intentionally
spaced away from the base so a ribbon cable and USB power cable exit through
the resulting gap. This sacrifices the waterproof and dust-resistant seal.

Washers can be used as spacers:

- Place the same number and thickness of washers at all four corners so the
  lid remains level.
- A typical round USB cable needs roughly a 5 mm / 3/16 in gap, although the
  exact cable should be measured.
- Stacked washers will probably require longer lid screws.
- Replacement screws should have the same diameter and thread type as the
  originals. Excessively long screws can bottom out and crack the plastic
  screw posts.
- Nylon washers are preferable. Metal washers are acceptable only when they
  cannot contact exposed circuitry.
- Do not overtighten the screws; ABS enclosures crack easily.

Protect and secure the cables:

- Put heat-shrink tubing, electrical tape, rubber edging, or another protective
  layer around the ribbon cable where it passes through the gap.
- Add strain relief inside the box so pulling the cable does not stress the
  USB connector or GPIO/header connection.
- Foam or rubber weatherstripping can fill the unused portion of the gap to
  reduce dust entry while still allowing the cables to exit.

This spacer method is appropriate only for low-voltage hobby power such as
5 V USB. Do not use it for mains wiring.

## Cleaner cable-entry alternatives

A neater and more durable approach is to close the lid normally and create
purpose-built cable entries:

1. File or drill a narrow notch in the enclosure rim for the ribbon cable.
2. Drill a round hole or notch for the USB power cable.
3. Use a cable gland where a round power cable enters.
4. Use a panel-mount USB-C, Micro-USB, or barrel-power feedthrough if a more
   finished power connection is desired.

These methods provide better cable support and dust protection than spacing
the entire lid open.

## Parts checklist

Potential parts to buy or reuse:

- 200 x 120 x 75 mm or larger clear-cover project/junction box
- washers or nylon spacers of consistent thickness
- longer screws matching the enclosure's original screw diameter/thread
- foam or rubber weatherstripping
- heat-shrink tubing, electrical tape, or rubber edging for cable protection
- zip ties or adhesive cable anchors for strain relief
- adhesive foam tape, mounting tape, or standoffs for fixing the breadboard
- optional panel-mount USB power connector or cable gland

Before ordering, measure the actual breadboard. A full-size 830-point board
needs the large enclosure; a half-size 400-point board can use a substantially
smaller one.
