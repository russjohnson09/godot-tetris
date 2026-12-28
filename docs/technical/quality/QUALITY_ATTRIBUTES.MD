# Software quality attributes (arc42 model)

Guidance for reasoning about **quality attributes** when designing,
reviewing, or adding features — based on the
[arc42 quality model](https://quality.arc42.org/) (Gernot Starke,
CC BY-SA 4.0), with ISO/IEC 25010:2023 as the underlying vocabulary.

Quality attributes are the "-ilities": properties like
maintainability, reliability, and testability that cut across features.
They are easiest to achieve when named explicitly *before* code is
written — retrofitting them is expensive. This doc summarizes the arc42
model and maps it onto this repo's conventions.

## How arc42 organizes quality

The model has three parts:

1. **Quality characteristics** — definitions of quality terms
   (`/qualities/`), each with aliases, related qualities, and the
   standards that mention it.
2. **Quality requirements** — measurable, checkable statements
   (`/requirements/`), each structured as **context → trigger →
   acceptance criteria → monitoring artifact**, and tagged with the
   qualities it serves.
3. **Solution approaches** — architectural tactics and patterns
   (`/approaches/`) that support specific qualities, with noted
   trade-offs.

The workflow this implies: name the qualities that matter → write
requirements with measurable acceptance criteria → pick approaches that
support them → verify with evidence.

```mermaid
flowchart LR
    Q["Name quality<br/>characteristics<br/>(maintainability,<br/>determinism, ...)" ] --> R["Write quality<br/>requirements<br/>context → trigger →<br/>acceptance criteria"]
    R --> A["Choose solution<br/>approaches<br/>(tactics/patterns)"]
    A --> V["Verify with<br/>evidence<br/>(tests, analysis,<br/>inspection)"]
    V -.->|gaps found| Q
```

The loop matters: verification evidence that reveals a gap sends you
back to re-name or re-specify qualities, not just patch code.

## Quality characteristics relevant to this repo

The full catalog has ~190 entries; these are the ones that matter most
for game code here.

### Maintainability cluster

| Quality | Meaning (arc42/ISO 25010) |
| ------- | ------------------------- |
| **Maintainability** | Ease of modifying the product to correct faults, improve performance, or adapt — by the intended maintainers, with effectiveness and efficiency. |
| **Analysability** | Ease of examining the software to understand impact and find root causes. |
| **Modifiability** | Ability to adapt without introducing new defects. |
| **Testability** | Ability to design and perform objective, feasible tests that determine whether a requirement is met. arc42 adds: slow or brittle unit tests undermine it in practice — test speed counts. |
| **Verifiability** | Ability to prove correctness/completeness and replicate results by independent means. Broader than testability — covers analysis and inspection, not just tests. |
| **Debuggability** | Ease of diagnosing and localizing defects. Enablers: contextual logs, correlation IDs, reproducibility aids (seedable randomness, deterministic modes), actionable errors. |
| **Understandability** | A reader can determine what the code does and why without external context. |
| **Modularity / Cohesion / Coupling** | Logic separable into units with clear responsibilities and few dependencies. |

### Reliability cluster

| Quality | Meaning |
| ------- | ------- |
| **Determinism** | Same inputs and initial state → same observable behavior. Three levels: *functional* (same outputs), *temporal* (bounded response times), *sequential* (well-defined event ordering). Foundation for reproducible tests and debugging. |
| **Correctness** | Conformance to requirements. |
| **Fault tolerance / Fault isolation** | Graceful handling of failures; a fault in one part doesn't take down the whole. |
| **Recoverability** | Ability to return to a correct state after interruption. |

### Other useful entries

- **Traceability** — requirements linked to verification evidence.
- **Observability** — signals (logs, metrics, traces) that make system
  behavior visible in operation.
- **Operability** — ability to run, diagnose, and intervene safely.
- **Flexibility / Extensibility / Adaptability** — accommodating change
  without restructuring.
- **Performance / Time behaviour / Resource utilization** — the
  efficiency qualities.

## Writing quality requirements

arc42's requirement format is the most directly reusable artifact. Each
requirement states:

- **Context** — the system/situation the requirement applies to.
- **Trigger** — when it becomes relevant (release, scale event, etc.).
- **Acceptance criteria** — measurable, checkable statements with
  numbers where possible.
- **Monitoring artifact** — what evidence demonstrates compliance.

Example (adapted from arc42): *"Safety requirements traceable to
executable evidence"* requires that 100% of classified requirements link
to an automated verification artifact, trace links
requirement → design → implementation → test are ≥98% complete, and a
release gate blocks promotion when evidence is missing.

### Applying it here

For a new feature, write down — even briefly, in the issue or a `docs/`
note:

- The **qualities** it must serve (e.g., determinism for seeded
  gameplay, testability for rules logic).
- **Acceptance criteria** as observable claims: "clearing a Tetris
  awards 800 points," not "scoring feels right."
- The **verification path** for each criterion: a named test
  (`cargo test -p tetris_core`), a Godot 3 smoke script
  (`xvfb-run godot3 --path godot/board_games_godot3 -s tests/smoke_all.gd`),
  or an explicit manual check.

Vague qualities need measurable proxies: "fast" → a time bound;
"polished" → a screenshot or playback check; "reliable" → a stated
failure mode and its handling.

## Solution approaches that fit this repo

From the arc42 approaches catalog, the tactics already embodied by this
codebase's architecture — and worth applying deliberately:

| Approach | Relevance |
| -------- | --------- |
| **Hexagonal Architecture** (ports & adapters; aliases: Clean Architecture) | What `core/` + front-end already is: display-independent logic behind an interface, Godot/ggez as adapters. Keep new logic in `core/`. |
| **Increase Cohesion / Reduce Coupling** | Small, single-purpose modules; logic owned by exactly one layer. |
| **Preserve Facts, Derive Interpretations** ("facts over state") | Store raw events/state; derive views from them. Enables replay, debugging, and alternative interpretations without rewriting history. |
| **Feature Toggles** | Gate incomplete features; enables safe rollout and A/B comparison of behavior. |
| **Consumer-Driven Contracts** | Where a front-end depends on a Rust core's `#[func]` API, treat the expected inputs/outputs as a contract the core tests enforce. |
| **Defer Binding** | Configuration/parameters bound late (config files, scene exports) rather than hardcoded. |
| **Self-Contained Systems** | Each game workspace owns its logic and tests; no cross-game coupling. |

## Where qualities live in this architecture

The `core/` + front-end split is itself a quality decision — it
concentrates the qualities that matter most (determinism,
testability, modifiability) in one place:

```mermaid
flowchart TB
    subgraph fe["Front-ends (adapters)"]
        G["Godot project<br/>.gd scenes/scripts"]
        Z["ggez app<br/>(app/ crate)"]
        T["TUI / other"]
    end

    subgraph ext["GDNative crate<br/>(godot/board_games_godot3/rust)"]
        E["#[method] API surface<br/>signals, input routing"]
    end

    subgraph core["Display-independent core<br/>(core/ crates)"]
        C["Rules, state, events<br/>deterministic, seeded RNG"]
    end

    G --> E --> C
    Z --> C
    T --> C

    C -.->|"cargo test / clippy<br/>fast, headless"| V1["Verification<br/>at the core"]
    G -.->|"godot3 -s<br/>tests/smoke.gd"| V2["Verification<br/>at the front-end"]
```

Putting logic in `core/` buys analysability and testability nearly for
free: the highest-value verification (Rust unit tests, clippy) runs
without a renderer, and front-end scripts only need to check wiring.

## Checklist for new features

1. **Name the qualities.** Which of the above must this feature serve?
   Write them down.
2. **Spec the behavior.** Checkable acceptance criteria, not vibes.
3. **Put logic in `core/`.** Rules and state transitions live in the
   display-independent Rust core; front-ends wire input and display.
4. **Keep logic deterministic.** Seeded RNG, no wall-clock reads, no
   hidden global state — so tests and replays are reproducible.
5. **Test at the right level.** Core logic → Rust tests. Godot wiring →
   `tests/` scripts under `godot/board_games_godot3/tests/`
   (see AGENTS.md conventions).
6. **Rebuild before judging.** After touching the `board_games_godot3`
   crate or its dependencies, run its `build.sh` (or
   `cargo build --manifest-path godot/board_games_godot3/rust/Cargo.toml`
   and stage the `.so` into `bin/`). A "bug" visible only in the
   editor is often a stale cdylib.
7. **Trace criteria to checks.** Every acceptance criterion names its
   verification artifact, or records why manual verification suffices.

## Anti-patterns

- Logic smeared across front-end and core with no single owner
  (low cohesion, high coupling → poor analysability and modifiability).
- Non-local state, obscure transitions, unseeded randomness, or
  wall-clock dependence in game logic (kills determinism and
  reproducibility).
- Features with no stated expected behavior — unverifiable by
  definition.
- Verification that requires the full editor/GPU when a headless or
  unit-level check would do (slow feedback erodes testability).

## References

- arc42 quality model: https://quality.arc42.org/ — browse
  `/qualities/`, `/approaches/`, `/requirements/`, `/standards/`, or the
  interactive quality graph at `/map/`.
- ISO/IEC 25010:2023 — product quality model.
- ISO/IEC 25012 — data quality (if data-heavy features appear).
- IEEE 14764 — software maintenance terminology.
- Kazman et al., *Software Architecture in Practice* / maintainability
  technical report — deeper treatment of maintainability measurement.
