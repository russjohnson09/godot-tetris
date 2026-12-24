# SWE-2 model capabilities

Notes on Cognition's SWE-2 family as used through Devin Desktop/CLI.
Sources: <https://cognition.com/blog/swe-2> and
<https://cognitionai.mintlify.app/desktop/models> (checked 2026-12-24).

## SWE-2

- Released 2026-09-10. Post-trained (RL) from Moonshot's Kimi K3
  (~2.8T parameters) specifically for agentic software engineering —
  not a general-purpose model. (See `../REINFORCEMENT_LEARNING.MD` for
  what RL post-training means.)
- Available in Devin Desktop and Devin CLI; rolling out on Devin Web
  and Fusion. **No independent API and no open weights** — it only
  exists inside Devin products.
- Reasoning-effort variants: **Medium** (default), **High**, **Max**.
- Vendor-reported benchmarks: FrontierCode 1.1 Main 50.0%,
  Terminal-Bench 2.1 92.8%. Context window and max output are not
  officially published.
- **Input is text-only — no image/vision support.** Image attachments
  are dropped before the request is sent, so tasks that require looking
  at screenshots, mockups, diagrams, or photos need a different model.

## Related lanes in the Devin catalog

The `devin` provider also serves third-party models with different
capabilities (account/plan dependent — check `devin models list` or
`/model`):

- Claude, GPT, and Gemini families — several of these **do** accept
  image input (e.g. `claude-sonnet-5-5` reports `text`+`image`
  modalities), making them the right choice for visual tasks like
  comparing drawio mockups to reference screenshots.
- `SWE-2 Flash` — faster SWE-2 variant (Medium/High/Max), Desktop/CLI
  only; Medium is on free plans.
- `SWE-2.1` — newer generation (Low–Max effort, plus an Ultrafast
  tier); preferred for new work over SWE-2.
- `SWE-1.7`, `SWE-1.6`, `SWE-1-mini`, plus utility models `swe-grep`
  (context retrieval) and `swe-check` (quick review).

Rule of thumb: SWE-2.x for code, tests, refactors, and repo work;
switch to a vision-capable lane (Claude/GPT/Gemini) when the task
requires interpreting images.
