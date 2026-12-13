# Free maps, roads as collision, and fully local navigation

Status: **research only** — no map code is added by this document.
It covers free-to-use map data that can be turned into drivable
roads with collision for a top-down car game, plus navigation
computed inside the app with no service API calls. Crates.io
metadata and source URLs were checked on 2026-12-13 and are linked
inline, per `../AGENTS.MD`.

## Short answer

- **Data:** OpenStreetMap (OSM) extracts are the practical free
  source — real local roads, buildings, and routing tags, in one
  file per region. The ODbL licence requires attribution (and has
  share-alike conditions for derived databases); see the licence
  note below before shipping.
- **Roads -> collision:** parse `highway=*` ways from an OSM
  `.osm.pbf` extract, project lat/lon to a local metre plane,
  **buffer each road centreline by half its width** (by road class,
  refined by `lanes=*` when present) to get drivable polygons, and
  collide the car against those polygons (or against buildings
  extracted the same way). The Rust `geo` crate provides the
  buffering/geometry types.
- **Navigation, fully local:** build a directed graph from the
  same ways (edges = road segments, weight = length or travel
  time, respecting `oneway=*`) and run A*/Dijkstra in-app — e.g.
  `petgraph`'s A* — between the nearest graph nodes to start and
  finish. No network, no API key, no service. For a single
  city-sized extract this is straightforward; the heavyweight
  C++ engines (Valhalla, OSRM) only become interesting at
  continental scale with turn restrictions and live traffic.

## Free map data sources

| Source | What you get | Notes |
| --- | --- | --- |
| [OpenStreetMap](https://openstreetmap.org/copyright) | The underlying crowd-sourced data: roads (`highway`, `lanes`, `maxspeed`, `oneway`), buildings, land use | Licence: ODbL, "© OpenStreetMap contributors" attribution required. Data completeness varies by place. |
| [Geofabrik](https://download.geofabrik.de/) | Ready-made regional extracts (continent → country → state → area) as `.osm.pbf` | Easiest preload path: ship or download one region file. Updated frequently. |
| BBBike / HOT Export Tool (custom extracts) | Same OSM data clipped to a user-drawn bounding box | Useful to shrink a map to exactly one city or neighbourhood. |
| [Natural Earth](https://www.naturalearthdata.com/) | Public-domain world vector data | Licence-free, but far too coarse for street-level driving; fine only as a backdrop. |
| [PMTiles](https://github.com/protomaps/PMTiles) (Protomaps builds) | OSM rendered once into a single-file vector-tile archive (`.pmtiles`) | Best *rendering* format for offline apps: one file, HTTP-range friendly, no tile server needed. Roads/buildings arrive pre-styled as tile layers. |

For this repo's goals (preload a local map, or download it in-app
later), the natural split is: **PBF extract for physics/routing**
(full tags, exact geometry) and optionally **PMTiles for display**
(pre-tiled, fast to draw). Both come from the same OSM data, so
they stay in sync if regenerated from the same extract date.

## Roads -> collision geometry

1. **Parse** the `.osm.pbf` with the Rust `osmpbf` crate
   (crates.io: `osmpbf` 0.3.8 at fetch time —
   <https://crates.io/crates/osmpbf>), keeping nodes/ways tagged
   `highway=*` and, optionally, `building=*`.
2. **Project** lat/lon to local metres. For a city extract a
   simple equirectangular scaling about the extract centre
   (cos(latitude) correction on longitude) is accurate enough
   for a game; true projections are unnecessary ceremony.
3. **Buffer** each road centreline by half-width. Widths by
   `highway` class (motorway/trunk/primary/secondary/
   residential/service…), scaled by `lanes` when tagged, fall
   back to class defaults otherwise. The `geo` crate
   (<https://crates.io/crates/geo>, 0.34.0 at fetch time)
   provides `LineString` buffering and polygon predicates
   (point-in-polygon, intersection) in pure Rust.
4. **Collide:** the drivable area is the union of road buffers;
   everything else (blocks, building polygons from
   `building=*` ways) is solid. Per-segment capsule/rectangle
   colliders are a cheaper approximation than unioning every
   buffer into one giant polygon — start there, union only if
   the naive version misbehaves at junctions.
5. **Display:** draw the same buffered polygons/centrelines
   (top-down, ggez in this repo's current stack), or decode
   PMTiles vector tiles with the Rust `pmtiles` crate
   (<https://crates.io/crates/pmtiles>, 0.28.1 at fetch time,
   Stadia Maps' Rust implementation).

Caveats: OSM road widths are usually *not* tagged, so class
defaults will occasionally mismatch the painted road at odd
junctions; bridges/tunnels (`bridge=*`, `tunnel=*`) layer roads
that a flat 2D collision model will wrongly merge; dual
carriageways are two one-way ways and behave correctly if each
way is buffered separately.

## Navigation without any service

Build the routing graph from the same extract:

- **Nodes:** way endpoints and intersections (nodes shared by
  two ways), snapped start/finish to the nearest node.
- **Edges:** each way segment between nodes; directed if
  `oneway=*`, weight = length (or length ÷ speed estimate from
  `maxspeed`/`highway` class).
- **Search:** A* with a straight-line heuristic (`petgraph`
  0.8.3 — <https://crates.io/crates/petgraph> — ships `astar` and
  `dijkstra`); Dijkstra alone is fine for a city extract.
- **Filter by mode:** for a car, keep motorised classes
  (motorway…service, tracks per preference), drop
  footway/path/cycleway for routing while still drawing them.

Alternatives considered and set aside for v1:

- **[Valhalla](https://github.com/valhalla/valhalla)** — serious,
  local, tile-based C++ routing engine with turn restrictions
  and complex costing. Powerful but heavy to embed; a
  `valhalla` crate exists on crates.io (0.7.8 at fetch time)
  with far fewer downloads than the pure-Rust geo stack, so
  treat the binding as immature until evaluated hands-on.
- **[OSRM](https://github.com/Project-OSRM/osrm-backend)** —
  excellent C++ router, but designed as a preprocessed dataset +
  HTTP server; that is the opposite shape from "no service, all
  local inside the app" unless you run it as an embedded
  subprocess, which is fragile on mobile.
- GraphHopper (Java) and hosted APIs (OSRM/OpenRouteService
  public servers) — excluded by the all-local requirement.

Escalation path if the simple graph grows up: contraction
hierarchies or Valhalla-style costing, plus `relation=restriction`
turn bans — none of that is needed for a first playable city map.

## Packaging: preload vs download

- **Preload:** bundle one small regional `.osm.pbf` (or a
  PMTiles file) with the game. Simplest possible offline story;
  size depends on the chosen region and tag filtering (keep only
  highway/building data to shrink it).
- **Download-in-app:** offer region packs as optional downloads
  from the same Geofabrik-style extracts, cached on disk. The
  game data itself never depends on a routing/mapping *service*
  at runtime — downloads are static files.
- Either way, ship the OSM attribution in-game/credits: the
  vehicle is fine, but the *data* is the licensed part.

## Licence note (read before shipping ODBL data)

OpenStreetMap data is under the Open Database License (ODbL):
attribution to OSM contributors is required, and a *derived
database* must be share-alike. A game rendering roads on screen
is normally a "produced work" rather than a redistributed
database, but embedding a processed road-network database in
the app sits closer to the grey zone. This is not legal advice:
budget time to read <https://openstreetmap.org/copyright> (and
the ODbL FAQ) against the exact packaging chosen, or sidestep
it with public-domain data (too coarse) or per-region licensed
extracts if a future release needs to be conservative.

## Suggested minimal prototype (future task, not done here)

1. Take one Geofabrik city extract; filter to `highway` +
   `building` ways with `osmpbf`.
2. Project to metres; buffer roads with `geo` by class width;
   render top-down in the repo's existing ggez style
   (`../rust/Cargo.toml` workspace) and drive a rectangle car
   with point-in-polygon collision against road buffers and
   building polygons.
3. Snap two points to the routing graph, run `petgraph` A*,
   draw the route polyline and let an autopilot follow it.
4. Only then decide: PMTiles for prettier rendering, Valhalla
   for bigger maps, or download-in-app region packs.

## Sources

- [OpenStreetMap copyright/licence page](https://openstreetmap.org/copyright)
  — ODbL terms and required attribution.
- [Geofabrik downloads](https://download.geofabrik.de/) — regional
  `.osm.pbf` extracts.
- [PMTiles](https://github.com/protomaps/PMTiles) — single-file
  vector tile archive format.
- [Valhalla](https://github.com/valhalla/valhalla) and
  [OSRM](https://github.com/Project-OSRM/osrm-backend) — C++
  routing engines considered as escalation options.
- crates.io API metadata fetched 2026-12-13:
  [osmpbf](https://crates.io/crates/osmpbf) 0.3.8,
  [geo](https://crates.io/crates/geo) 0.34.0,
  [geojson](https://crates.io/crates/geojson) 1.0.0,
  [pmtiles](https://crates.io/crates/pmtiles) 0.28.1,
  [petgraph](https://crates.io/crates/petgraph) 0.8.3,
  [geozero](https://crates.io/crates/geozero) 0.15.1,
  [flatgeobuf](https://crates.io/crates/flatgeobuf) 7.1.1,
  [valhalla](https://crates.io/crates/valhalla) 0.7.8.
