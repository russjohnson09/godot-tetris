# Reinforcement learning post-training

What "post-trained with RL" means, in the context of models like
SWE-2 (see `models/SWE_2.MD`).

## The two phases

- **Pre-training** — the expensive part. The model reads trillions of
  tokens and learns language and statistics. Done once by the foundation
  lab (e.g. Moonshot for Kimi K3).
- **Post-training** — refinement of *behavior*, done by whoever is
  shaping the model for a product. Two common stages:
  - **SFT** (supervised fine-tuning): imitate example input→output
    pairs — "here is a good solution, copy it."
  - **RL** (reinforcement learning): the model attempts tasks, a reward
    signal scores the results, and it is nudged toward behaviors that
    score higher. No single "correct answer" is required — only a way
    to judge outcomes.

## What RL looks like for agentic coding

Roughly: give the model a repo + task → let it call tools, edit files,
run tests → reward = did the tests pass / did it finish efficiently →
repeat at scale. The model learns behaviors that are hard to teach
with examples alone, such as:

- running the tests before declaring the work done
- not breaking unrelated code
- recovering cleanly from a failed command
- choosing economical next actions (fewer tokens, fewer retries)

## Why it matters here

SWE-2 is "post-trained from Kimi K3 with RL" = Cognition did not build
a new foundation model; they took Kimi's and shaped it into a coding
agent via outcome-based training. The value is in the RL-tuned agent
behavior inside Devin's harness, not the raw model — which is also why
it has no independent API and is text-only.
