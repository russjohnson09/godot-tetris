# Game Design Document — Platformer

**Genre:** 2D run-and-gun platformer · **Audience:** Fans of classic
action platformers · **Scope:** Single-level prototype

## Elevator Pitch

A pixel-art run-and-gun platformer in the spirit of Mega Man X: sprint,
jump, charge-shot, and dash through a compact level full of moving
platforms and clever little enemies. It's about how good the controls
feel, not how much content there is.

## Vision

Prove out one thing first — movement that feels great. Everything else
(level design, enemy variety, polish) is in service of that. Once the
movement loop is satisfying, the game has a foundation worth expanding.

## Who It's For

Players who grew up on 8- and 16-bit action platformers and want that
tight, responsive feel without the nostalgia tax. Also anyone who judges
a platformer by its jump arc and dash recovery time.

## Core Pillars

- **Movement feel** — coyote time, jump buffering, variable jump height,
  a slide-dash, and an air dash that rewards committing to a jump.
- **Weapon depth from one button** — a charge shot with three power
  tiers: faster, harder, piercing.
- **Readable levels** — compact, hand-tuned stages where every platform
  and enemy placement is deliberate; hazards telegraph clearly.
- **Minimal scope, high polish** — one level, four enemy kinds, one
  goal. Finish the feel before adding content.

## Gameplay Loop

Traverse the level, dodging or charging through enemies, riding moving
platforms, and using dash and charge timing to open up the next stretch.
Reach the goal. Fall in a pit and you're back at the last checkpoint in
seconds. Clear it, restart, chase a faster time.

## Controls

| Action | Keys |
|---|---|
| Move | A/D or Left/Right arrows |
| Aim up | W or Up arrow (with shoot) |
| Jump | Space or Z — hold for full height |
| Shoot / charge | J or X — press-release fires, hold charges |
| Dash | Left Shift or L — slide on ground, air dash once per airtime |
| Restart | R |

## Enemies & Hazards

Four archetypes keep things legible: a ground walker that patrols and
flips at ledges, a bobbing air drone, a hopper that lunges at the player,
and pits that cost a quick respawn. Horizontal and vertical moving
platforms carry the level upward and across gaps.

## Art Direction

Pixel art in a Mega Man X register, built from a coherent sprite pack
(CC0) with a few procedurally generated tiles and enemy sprites so the
set stays stylistically consistent. Backgrounds stay muted so gameplay
reads at a glance.

## Success Criteria

- Movement feels responsive on the first jump — no tuning complaints.
- A player can learn every enemy's behavior in under a minute.
- Completing the level takes 2–5 minutes, inviting replay for time.

## Out of Scope (for now)

Multiple levels, menus beyond restart, save/progress, online play,
and sound design polish.
