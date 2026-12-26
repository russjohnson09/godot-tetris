# OpenCode model selection

Notes on non-Anthropic/non-OpenAI coding models for use with OpenCode.
Model details and prices change quickly; this reflects sources checked
2026-12-26.

## Current recommendation

For basic programming quickly, with environmental impact first and cost
second:

1. **Default: DeepSeek V4.1 Flash**, reasoning `off`/`none` or `low`.
2. **Alternative: GLM-5.3-Flash**, reasoning `low`.
3. Use `high` only when the cheap attempt fails or the task is genuinely
   multi-file/uncertain.
4. Avoid `max` reasoning, flagship GLM models, and DeepSeek Pro for
   routine work.

The goal is not maximum benchmark score. It is enough capability for
ordinary implementation work without paying for large amounts of hidden
reasoning or repeated agent exploration.

## Why DeepSeek V4.1 Flash is the default

DeepSeek V4.1 Flash is designed specifically for efficient agentic and
input-heavy workloads:

- 552B-total-parameter mixture-of-experts model, but only about **8B
  active parameters during input/prefill** and **16B during output/decode**.
- 1M-token context and up to 384K output tokens.
- Heavily compressed KV cache: the vendor reports roughly one quarter of
  the HBM footprint and one eighth of the persistent cache footprint of
  the prior DeepSeek V4 Flash design.
- Supports tool calls and image input.
- Reasoning can be fully disabled, unlike the current GLM-5.3/5.4 family.
- Its post-training uses SFT followed by RL and on-policy distillation,
  with large-scale synthesized agent tasks and environments. This is not
  identical to SWE-2's more specialized pure-RL recipe, but it is still
  agentic RL rather than ordinary chat-model tuning.

Direct DeepSeek API pricing at the time checked:

| Usage | Off-peak per 1M tokens | Peak per 1M tokens |
|---|---:|---:|
| Cached input | $0.003 | $0.006 |
| Uncached input | $0.15 | $0.30 |
| Output, including reasoning | $0.60 | $1.20 |

OpenCode catalog pricing can differ. Reasoning tokens are billed as
output, so disabling or lowering reasoning is both a cost and energy
control.

Recommended settings:

- **Routine edits:** reasoning `off` / `none`
- **Small debugging or unfamiliar code:** `low`
- **Occasionally difficult multi-file work:** `high`
- **Avoid `max`** unless deliberately needed

## GLM options

### GLM-5.3-Flash

GLM-5.3-Flash is the best GLM alternative for this use case:

- 320B total parameters, about **18B active per token**.
- 1M-token context.
- Native multimodal input.
- Hybrid sparse/linear attention designed for lower serving cost.
- Vendor pricing at the time checked: input $0.15/M, cached input
  $0.03/M, output $0.50/M.

The important caveat is that GLM-5.3-Flash uses forced reasoning. It
supports `low`, `high`, and `max`, but reasoning cannot be disabled.
Even when the visible answer is short, hidden reasoning tokens are
generated and billed as output. Therefore its lower output price per
token does not necessarily mean lower cost per completed task.

Use GLM-5.3-Flash at `low` when DeepSeek behaves badly or when its
multimodal/visual behavior is useful.

### GLM-5.3 and GLM-5.4

These are flagship-tier models and are more capability than needed for
basic programming.

- GLM-5.3 is notable because its gains over GLM-5.2 came primarily from
  scaled post-training in executable, verifiable, long-horizon
  environments. In training philosophy, this is one of the closer public
  analogues to SWE-style RL.
- GLM-5.4 is the newer flagship, using a Loop Transformer architecture
  and supporting text/image/video/file input. It is interesting for
  visual coding, games, 3D work, and complex long-horizon tasks, but it
  is expensive and can fall into very long reasoning loops.

For this repository's ordinary work, these are escalation models rather
than defaults.

## Kimi options

Kimi is the closest model family conceptually to SWE-2.x because SWE-2
and SWE-2.1 are post-trained from Kimi K3.

- **Kimi K3.1 Pro** is post-trained from Kimi K3 using large-scale joint
  RL across hundreds of downstream domains, including coding and agentic
  work. It is the closest publicly usable conceptual analogue to SWE-2.x,
  but its training is broader rather than coding-specialized pure RL.
- **Kimi K3.2 Flash** is faster and cheaper, with strong reported coding
  and agentic performance, but is weaker than K3.1 Pro on demanding
  tasks.
- Plain **Kimi K3** is the base-family model from which SWE-2.x was
  post-trained, but it lacks Cognition's specialized post-training.

Kimi models are officially supported in OpenCode through Kimi For Coding.
They are worth considering if maximizing similarity to SWE matters more
than cost. For the current environmental/cost-first use case, DeepSeek
V4.1 Flash is the better default.

These models are far too large to run locally on the Raspberry Pi 3B.
OpenCode can run on the Pi as a client, but inference must be hosted
remotely.

## OpenCode setup

Use direct provider credentials where possible:

```text
/connect
/models
/variants
```

For DeepSeek:

1. Run `/connect` in OpenCode.
2. Select **DeepSeek**.
3. Enter a DeepSeek API key.
4. Run `/models` and select `deepseek-v4.1-flash`.
5. Run `/variants` and choose `off`/`none` or `low` when available.

For GLM:

1. Run `/connect` or `opencode auth login`, depending on OpenCode version.
2. Select **Z.AI** or **Z.AI Coding Plan**.
3. Enter the Z.AI API key.
4. Run `/models` and select `glm-5.3-flash` for routine use.
5. Run `/variants` and choose `low`.

Some OpenCode versions expose reasoning settings differently. If no
`off` or `low` variant is visible, update OpenCode before assuming the
model does not support it.

## Vendor involvement and routing

- **OpenAI-compatible** means only that the HTTP API uses an
  OpenAI-style request format. It does not mean OpenAI is involved.
- Direct DeepSeek or Z.AI provider connections do not route through
  OpenAI or Anthropic.
- OpenCode Go is different: it is an OpenCode-hosted gateway/subscription
  and traffic passes through OpenCode infrastructure. Use direct provider
  keys if minimizing intermediaries is important.
- DeepSeek and Z.AI are Chinese providers. If the reason for avoiding
  Anthropic/OpenAI is privacy or jurisdiction rather than simply avoiding
  those two companies, review the provider terms and consider which
  inference host is used.

## Environmental-impact notes

There is no reliable public per-query carbon accounting for these hosted
models, so exact environmental comparisons are not possible. The main
inference-time factors are:

- active compute per token;
- input tokens reread on every agent step;
- output tokens, especially hidden reasoning;
- KV-cache memory and bandwidth;
- number of tool-use rounds and retries;
- datacenter hardware, utilization, power usage effectiveness, and grid
  carbon intensity.

Cost is an imperfect proxy for environmental impact, but efficient model
architecture and lower token usage usually reduce both. DeepSeek V4.1
Flash is architecturally attractive because it uses fewer active
parameters during prefill, compresses KV cache heavily, and allows
reasoning to be disabled.

Usage behavior matters as much as model choice:

- scope tasks narrowly;
- avoid whole-repository exploration when the relevant files are known;
- use reasoning `off`/`low` by default;
- avoid parallel subagents unless necessary;
- cancel runaway loops quickly;
- reuse sessions so cached context can be reused;
- ask for concise output;
- use `high` only after a cheap attempt fails.

A smaller/weaker model is not automatically greener. If it loops, fails,
and needs repeated retries, it can consume more total compute than a
stronger efficient model that completes the task immediately.

## Sources

- DeepSeek V4.1 Flash architecture and efficiency:
  <https://api-docs.deepseek.com/news/news260910/>
- DeepSeek pricing:
  <https://api-docs.deepseek.com/quick_start/pricing/>
- DeepSeek thinking controls:
  <https://api-docs.deepseek.com/guides/thinking_mode/>
- DeepSeek OpenCode integration:
  <https://api-docs.deepseek.com/quick_start/agent_integrations/opencode/>
- GLM-5.3-Flash architecture:
  <https://z.ai/blog/glm-5.3-flash>
- Z.AI pricing:
  <https://docs.z.ai/guides/overview/pricing>
- Z.AI thinking controls:
  <https://docs.z.ai/guides/capabilities/thinking>
- Z.AI OpenCode integration:
  <https://docs.z.ai/devpack/tool/opencode>
- GLM-5.3 post-training:
  <https://z.ai/blog/glm-5.3>
- GLM-5.4 overview:
  <https://z.ai/blog/glm-5.4?lang=en>
- Kimi in OpenCode:
  <https://www.kimi.com/code/docs/en/third-party-tools/opencode>
- Kimi K3.1 Pro:
  <https://www.kimi.ai/blog/kimi-k3-1-pro>
- Kimi K3.2 Flash:
  <https://www.kimi.ai/blog/kimi-k3-2-flash>
- OpenCode providers:
  <https://opencode.ai/docs/providers/>
