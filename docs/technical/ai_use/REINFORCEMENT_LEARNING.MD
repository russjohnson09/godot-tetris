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

## Is SWE-2 trained specifically for the Devin CLI harness?

Only partly. Public Cognition material says SWE-2 and SWE-2.1 are
post-trained from Kimi K3 using reinforcement learning across many
internal software-engineering and long-horizon task environments. It
does **not** say training is limited to, or narrowly overfit to, the
Devin CLI harness.

Devin CLI is, however, the reference deployment/evaluation harness for
SWE models in several Cognition benchmarks. Training is clearly aligned
with Devin-like tool use: reading repositories, editing files, running
tests, recovering from command failures, following instructions, and
finishing tasks economically. That alignment helps explain why SWE
models often feel better inside Devin CLI than general-purpose chat
models.

SWE-2 also uses cost-aware RL rewards: success is balanced against the
compute/time cost of the rollout. SWE-2.1 broadens the task mix across
short and long horizons, including areas such as performance engineering
and cybersecurity.

## Related public training recipes

These are not identical to SWE, but are useful comparison points:

- **Kimi K3.1 Pro** — post-trained from Kimi K3 with large-scale joint
  RL across hundreds of downstream domains. Closest in lineage to
  SWE-2.x, but broader and less coding-specialized.
- **DeepSeek V4.1 Flash** — SFT followed by RL and on-policy
  distillation, with large-scale synthesized agent tasks/environments.
  Efficient architecture; reasoning can be disabled for cheap routine
  coding.
- **GLM-5.3** — same base model as GLM-5.2, with gains attributed
  primarily to scaled post-training in executable, verifiable,
  long-horizon environments. Conceptually close to SWE-style environment
  RL, though implemented by Z.AI rather than Cognition.
- **GLM-5.4** — newer flagship using a Loop Transformer architecture;
  architectural innovation is a larger part of the story than in the
  GLM-5.3 post-training example.

See `OPENCODE_MODEL_SELECTION.MD` for the practical cost/environmental
tradeoffs of using these models through OpenCode.
