# Public-domain car sounds for the racing game — research findings

Date: 2026-12-14
Task: research car sounds under the public domain (findings under
`docs/`), feeding the next task (“some simple top down racing car
game 2d with car noises free to use public domain”).

## TL;DR

Use **Freesound sounds filtered to “Creative Commons 0”** plus a
couple of Wikimedia Commons CC0/public-domain files. CC0 is a
public-domain dedication, so these can be copied, modified,
distributed, and used commercially with no attribution required
(attribution is still polite; keep a provenance note with the
files). The verified shortlist below is enough for a minimal
racing game: engine idle/loop, ignition/rev, pass-by, horn, and
skid.

Do **not** treat “free to download” as public domain: most
Wikimedia Commons car-engine recordings are CC BY, Freesound also
hosts CC BY / CC BY-NC sounds, and the BBC Sound Effects library
is free-to-use under its own terms rather than PD/CC0.

## Verified shortlist (Freesound, CC0)

Licenses below were verified on each sound page on 2026-12-14:
every page links the CC0 deed
(`creativecommons.org/publicdomain/zero/1.0`).
To reproduce the searches, Freesound's advanced filter is
`license:"Creative Commons 0"` — e.g. the “car engine” search
with that filter returned 2,583 CC0 sounds:
<https://freesound.org/search/?q=car%20engine&f=license:%22Creative%20Commons%200%22>

| Role in game | Sound | Author | License |
| --- | --- | --- | --- |
| Engine idle loop (base loop, pitch-shift with speed) | [car_idle_ext_loop.wav](https://freesound.org/people/AndrewAlexander/sounds/369054/) | AndrewAlexander | CC0 |
| Sedan engine loop (alternative loop) | [Sedan engine loop](https://freesound.org/people/Dmitry_mansurev64/sounds/748027/) | Dmitry_mansurev64 | CC0 |
| Ignition start + vintage race-car rev (one-shot) | [Ignition Starting and Engine Rev on a Vintage Race Car](https://freesound.org/people/timothyd4y/sounds/472610/) | timothyd4y | CC0 |
| Approach/pass-by with full rev (opponent cars) | [dune buggy muscle car approach pass medium speed nearby full engine rev and trail off to right](https://freesound.org/people/kyles/sounds/413906/) | kyles | CC0 |
| Close pass-by with revs | [auto real throaty car drive out of alley pass by wet close slow cool revs over speed bumps](https://freesound.org/people/kyles/sounds/455663/) | kyles | CC0 |
| Generic racing car | [Racing Car](https://freesound.org/people/alegemaate/sounds/413658/) | alegemaate | CC0 |
| Brake skid (short) | [auto car or van stop brake skid gravel short](https://freesound.org/people/kyles/sounds/637161/) | kyles | CC0 |
| Horn (alt to Commons below) | [J1_Car_Horn.mp3](https://freesound.org/people/Iamgiorgio/sounds/371853/) | Iamgiorgio | CC0 |

Notes for integration:

- Freesound downloads normally require a free account (or API
  credentials for programmatic download). Download the chosen
  sounds manually at integration time; do not hot-link previews.
  Re-check the CC0 badge on the sound page when downloading — the
  filter is a search aid, the page is the license record.
- The skid above is on *gravel*; for asphalt screech, search
  Freesound CC0 for `car skid` again at integration time
  (candidates seen during research include
  [CarStartSkidCrash.wav](https://freesound.org/people/musicmasta1/sounds/131385/)
  — verify its license on the page before use).
- Author names above are provenance only; CC0 requires no credit.

## Wikimedia Commons (CC0 / public domain)

Commons is uneven for engine sounds — most recordings returned by
“car engine sound” searches are **CC BY 3.0** (e.g. Aston Martin
DB9 / Ferrari F12 engine-and-exhaust uploads), i.e. usable with
attribution but *not* public domain. The PD/CC0 items found:

| Role | File | License | Direct file |
| --- | --- | --- | --- |
| Horn (WAV, ready to use) | [File:Car Horn.wav](https://commons.wikimedia.org/wiki/File:Car_Horn.wav) | CC0 | <https://upload.wikimedia.org/wikipedia/commons/8/8c/Car_Horn.wav> |
| Traffic ambience (passing cars) | [File:Cars passing over bridge.ogg](https://commons.wikimedia.org/wiki/File:Cars_passing_over_bridge.ogg) | Public domain | <https://upload.wikimedia.org/wikipedia/commons/9/96/Cars_passing_over_bridge.ogg> |
| Highway ambience | [File:Highway from bridge center.ogg](https://commons.wikimedia.org/wiki/File:Highway_from_bridge_center.ogg) | Public domain | <https://upload.wikimedia.org/wikipedia/commons/5/5c/Highway_from_bridge_center.ogg> |

The ambiences are background texture, not loopable engine sound;
the CC0 horn WAV is the most directly reusable Commons item.

## Sources checked that are *not* public domain

- **Wikimedia Commons engine recordings** (most “engine and
  exhaust sound” files, plus CC BY-SA race-car recordings of
  historic F1 cars): attribution (and for SA, share-alike)
  required. Fine if the game ships a credits file; excluded here
  because the task asks for public domain.
- **Freesound without the CC0 filter**: mixed licenses including
  CC BY-NC (no commercial use) — always filter
  `license:"Creative Commons 0"` and confirm on the sound page.
- **BBC Sound Effects**: large professional library, free under
  the BBC's own educational/personal terms — not PD/CC0, so not
  used for a freely redistributable game.
- **Kenney “3D Racing Kit”** is CC0 but is 3D *graphics*, not
  audio (checked `kenney.nl/assets/racing-kit`). Kenney audio
  packs exist, but no car-specific CC0 pack was found there;
  the Freesound CC0 set above covers the need.

## Recommended minimal set for task 40 (racing game)

1. `car_idle_ext_loop.wav` (369054) — looped player engine;
   vary playback rate/pitch with speed or RPM.
2. Ignition/rev one-shot (472610) — start rev at countdown/go.
3. Pass-by one-shot (413906 or 455663) — opponent cars passing.
4. `Car Horn.wav` (Commons CC0) — horn button/event.
5. Skid one-shot (637161, or an asphalt CC0 skid found later) —
   triggered on hard steering/braking at speed.

Keep a small `CREDITS`/`SOURCES` note next to the audio files
with source URL + license (CC0) even though CC0 doesn't require
it — it makes future license audits trivial. When integrating:
trim loop points so the engine loop seams cleanly, normalise
loudness across one-shots, and convert to the game's playback
format (WAV/OGG via rodio both fine).

## Pitch-shifting the idle loop with speed (implemented)

`car_idle_ext_loop.wav` (369054) was recorded at engine **idle**, so
its natural playback rate is the idle sound. For a game engine
sound, resample playback faster as the car speeds up: rodio's
`Player::set_speed` raises pitch *and* tempo together, which is
exactly how a real engine behaves (higher RPM = higher pitch, and
the loop cycles faster). No offline pitch-shift processing is
needed — and a tempo-preserving pitch shifter would be wrong here,
since it would keep the idle "putt-putt" rhythm at high pitch.

`rust/racing/app/src/audio.rs` implements this with a linear map
from the player car's speed (racing_core: top speed 300 px/s,
max reverse −80 px/s):

```text
rate(speed) = clamp(1.0 + 1.5 * (speed / 300), 0.75, 2.50)
```

| Car speed | Playback rate | Hear |
|-----------|---------------|------|
| 0 px/s (standstill) | 1.00× | recorded idle, unchanged |
| 60 px/s (pulling away) | 1.30× | gentle rise |
| 150 px/s (half speed) | 1.75× | clearly working harder |
| 300 px/s (top speed) | 2.50× | full-throttle scream |
| −80 px/s (max reverse) | 0.75× | dragged down (clamped) |

The rodio mechanics (0.23, the version used across this repo;
<https://docs.rs/rodio/0.23.0/rodio/struct.Player.html>):

```rust
let sink = DeviceSinkBuilder::open_default_sink()?;
let engine = Player::connect_new(sink.mixer());
engine.append(decoder(bytes)?.repeat_infinite()); // loop the idle clip
engine.set_speed(engine_rate_for_speed(car_speed)); // pitch up with speed
```

Update `set_speed` every frame from the car speed (or whenever it
changes); call it on the same `Player` that owns the looped source.
This is what `CarAudio::update_engine` does, and
`engine_rate_for_speed` is unit-tested against the table above.
Rates above ~2.5× get cartoonish on this recording (formants are
shifted with the pitch), so cap the map there; for a richer sound,
crossfade to a second, higher-RPM recording instead of pushing one
loop further. The other clips (`rev`, `skid`, `horn`) are one-shots
played at rate 1.0 — no pitch mapping.

## References

- Freesound CC0-filtered car-engine search:
  <https://freesound.org/search/?q=car%20engine&f=license:%22Creative%20Commons%200%22>
- CC0 deed: <https://creativecommons.org/publicdomain/zero/1.0/>
- Wikimedia Commons API search used for the Commons findings:
  `https://commons.wikimedia.org/w/api.php?action=query&generator=search&gsrsearch=<query>%20filetype:audio&prop=imageinfo&iiprop=url|extmetadata`
  (license taken from each file's `LicenseShortName` metadata)
- BBC Sound Effects (terms-checked, not PD):
  <https://sound-effects.bbcrewind.co.uk/>
