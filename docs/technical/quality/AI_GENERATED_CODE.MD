# Quality attributes and AI-generated code

How the quality-attribute concerns in `QUALITY_ATTRIBUTES.MD` apply when
code is written by an AI assistant/agent rather than (or alongside) a
human. Based on recent empirical research; see references at the end.

## Core finding: functional correctness is not quality

LLMs pass functional benchmarks but produce code with distinct defect
profiles:

- **Security**: empirical studies of Copilot/Codeium/CodeWhisperer
  output found ~25–30% of generated snippets contained weaknesses across
  dozens of CWE categories ([ACM TOSEM](https://dl.acm.org/doi/full/10.1145/3716848)).
- **Maintainability**: AI code tends to be simpler and more repetitive,
  with more unused constructs and hardcoded debugging; human code shows
  more structural complexity and maintainability issues
  ([arXiv 2508.21634](https://arxiv.org/html/2508.21634)).
- **No pass-rate correlation**: SonarQube analysis of 4,442 assignments
  across five models found no correlation between unit-test pass rate
  and static-analysis quality — passing tests do not imply clean code
  ([arXiv 2508.14727](https://arxiv.org/abs/2508.14727)).

## Verifiability gets harder, not easier

- **Generated tests encode the model's notion of "correct,"** not the
  developer's intent — passing AI-written test suites can create false
  confidence ([ScenarioBench](https://doi.org/10.1145/3832783.3844564)).
  Even agent-generated tests (incl. Claude Code) miss a large share of
  expert-curated critical scenarios.
- **Benchmark suites are too thin** to catch subtle faults
  ([NeurIPS 2025](https://proceedings.neurips.cc/paper_files/paper/2025/file/c8ec1867837f5cdaa9e61d40a8b8bb4a-Paper-Conference.pdf));
  property-based testing exposes correctness gaps unit tests miss —
  18–32% of generated solutions pass unit tests but violate extracted
  logical properties ([ACM](https://dlnext.acm.org/doi/10.1145/3696630.3728702)).
- **Agents struggle specifically with maintainability.** The Needle in
  the Repo benchmark (23 coding-agent configurations) found only ~36%
  average success on maintainability-preserving repo edits; the hardest
  failures were architectural — dependency control (~4%) and
  responsibility decomposition (~15%). Notably, 13% of outcomes passed
  all functional tests yet failed the structural (maintainability)
  oracle — behaviorally correct but unmaintainable
  ([arXiv 2603.27745](https://arxiv.org/abs/2603.27745)).

## What the research says helps

- **Name qualities and criteria up front.** The arc42 requirement
  format (context → trigger → measurable acceptance criteria →
  monitoring artifact) is effectively the spec an agent needs;
  verifiability determines whether drift can even be detected.
- **Tests in the prompt measurably improve output** — providing test
  cases during generation improved correctness ~5% on MBPP/HumanEval
  ([arXiv 2402.13521](https://arxiv.org/abs/2402.13521)).
- **Static analysis is the recommended verification layer**
  (SonarQube, clippy, `-D warnings`) — treat it as a gate, not a nicety.
- **Most "quality-improvement" prompting techniques underperform** a
  budget-matched best-of-n baseline on independent measures
  ([arXiv 2610.38977](https://arxiv.org/abs/2610.38977)) — don't assume
  a clever prompt fixes quality; measure it.
- **Maintainability is the neglected dimension**: academic work
  emphasizes security/performance, while practitioners report the real
  risk is accelerated technical debt
  ([arXiv 2511.10271](https://ar5iv.labs.arxiv.org/html/2511.10271)).

## Practical implications for this repo

Reviewing AI-generated code is a pipeline, not a single test pass —
functional tests are necessary but demonstrably insufficient:

```mermaid
flowchart LR
    GEN["AI-generated<br/>code + tests"] --> FT{"Functional<br/>tests pass?"}
    FT -->|no| REJ["Reject / fix"]
    FT -->|yes| SA["Static analysis<br/>clippy -D warnings,<br/>build clean"]
    SA -->|issues| REJ
    SA -->|clean| ST["Structural review<br/>logic in core/?<br/>deterministic?<br/>boundaries respected?"]
    ST -->|rotten| REJ
    ST -->|ok| TREV["Review generated tests<br/>against stated<br/>requirements"]
    TREV --> ACC["Accept + rebuild<br/>_godot cdylib,<br/>run headless tests"]
```

The NITR result — 13% of agent outputs pass all functional tests yet
fail the structural oracle — is why the pipeline can't stop at the
first green test run. Apply the same checklist as for human code —
arguably more strictly:

1. **Verify against stated criteria, not the model's tests.** If the
   agent wrote both code and tests, check the tests encode the *intended*
   behavior, not just whatever the code does.
2. **Run the full quality gates**: `cargo clippy --all-targets --
   -D warnings`, `cargo test`, and the project's headless Godot tests —
   plus rebuild the `_godot` cdylib before judging editor-visible
   behavior.
3. **Watch for AI-specific smells**: hardcoded debug values, unused
   constructs, plausible-but-wrong edge cases, and "simpler" code that
   duplicates logic the core already owns.
4. **Check architecture, not just behavior.** The NITR result —
   functional tests passing while structure rots — is the exact failure
   mode to guard against: logic must still land in `core/`, stay
   deterministic, and keep front-end/core boundaries clean.
5. **Treat generated tests as drafts.** They need review against the
   requirements, and critical paths deserve human-written or
   property-based coverage.

## References

- [Evaluating and Improving the Quality of LLM-Generated Code](https://dl.acm.org/doi/pdf/10.1145/3803437.3804900) — tutorial pipeline (SonarQube/Bandit) for post-generation quality evaluation.
- [Needle in the Repo: A Benchmark for Maintainability in AI-Generated Repository Edits](https://arxiv.org/abs/2603.27745)
- [Beyond Passing Tests: Systematic Review and Controlled Re-evaluation of Techniques for Improving LLM-Generated Code Quality](https://arxiv.org/abs/2610.38977)
- [Quality Assurance of LLM-generated Code: Non-Functional Quality Characteristics](https://ar5iv.labs.arxiv.org/html/2511.10271)
- [Human-Written vs. AI-Generated Code: Large-Scale Study](https://arxiv.org/html/2508.21634)
- [Assessing the Quality and Security of AI-Generated Code](https://arxiv.org/abs/2508.14727)
- [Security Weaknesses of Copilot-Generated Code in GitHub Projects](https://dl.acm.org/doi/full/10.1145/3716848)
- [Correct According to Whom? Auditing What LLM-Generated Tests Actually Check](https://doi.org/10.1145/3832783.3844564)
- [From Prompts to Properties: Rethinking LLM Code Generation with Property-Based Testing](https://dlnext.acm.org/doi/10.1145/3696630.3728702)
- [Rethinking Verification for LLM Code Generation (NeurIPS 2025)](https://proceedings.neurips.cc/paper_files/paper/2025/file/c8ec1867837f5cdaa9e61d40a8b8bb4a-Paper-Conference.pdf)
- [Test-Driven Development and LLM-based Code Generation](https://arxiv.org/abs/2402.13521)
