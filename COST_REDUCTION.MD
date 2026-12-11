I think batching might be good? Right now my workflow is simply add a task to BOT_TASKS.MD and through the github action .github\workflows\opencode-implement.yml trigger opencode to work on this and then I commit it in that same job and push it up.


As the project gets bigger there are going to be requests that I know will be isolated and are unlikely to run into conflicts. These are the types of jobs that can be backgrounded and don't need completion in under 1 hour.

The only way to communicate results back that I have now is through the git repo itself, but communicating via slack or discord with a markdown file or a zip would work for things like research that don't need to be fed back into the repo.

Editing the https://github.com/russjohnson09/godot-tetris/wiki may also be a good option or https://github.com/russjohnson09/godot-tetris/issues might be best. I think issues might actually be best for research. They are probably flexible enough with markdown that graphs, images, other visuals can be included. Nice formatting and links to specific pieces of code.


Give me some example code that can use opencode to batch questions and have the results make there way into github issues.


# Summary & Investigation Findings

## 1. Architectural Strategies for Cost & Resource Reduction
- **Model Tiering & Free Tiers**: Leverage OpenRouter free models or cost-effective flash models (`google/gemini-flash-lite-latest`) for backgrounded research, routine documentation generation, and syntax checks. Reserve heavier reasoning models only for complex architectural tasks or persistent build failures.
- **Task Batching**: Instead of triggering separate CI runs per micro-task, group related questions or maintenance tasks into structured arrays (e.g., in a JSON batch queue or multi-line task list). A single invocation loop can process multiple items sequentially in one runner session, amortizing runner startup costs and GitHub Actions minute usage.
- **Asynchronous Off-Repo Reporting (GitHub Issues & Artifacts)**: For research questions, codebase investigations, or code health reports that do not require code changes in the repository, avoid bloating git history. Instead, configure background workflows to write markdown reports and automatically publish them as GitHub Issues using the GitHub CLI (`gh issue create`) or upload them as workflow build artifacts.

---

## 2. Example Code: Batching Research Questions & Publishing to GitHub Issues

Below is an example Python automation script (`scripts/batch_research_to_issues.py`) and a corresponding GitHub Actions workflow (`.github/workflows/batch-research.yml`) that reads a list of batched research questions, queries OpenCode (or an LLM API), and automatically posts the findings as formatted GitHub issues.

### Python Batch Script (`scripts/batch_research_to_issues.py`)
```python
#!/usr/bin/env python3
import json
import subprocess
import sys
import os

def run_opencode_query(question):
    """Invokes opencode CLI to investigate a question and return markdown findings."""
    print(f"Investigating: {question}")
    cmd = [
        "npx", "opencode", "run",
        "--model", os.environ.get("MODEL", "google/gemini-flash-lite-latest"),
        "--auto",
        f"Research the following question thoroughly and provide a detailed markdown report: {question}"
    ]
    result = subprocess.run(cmd, capture_output=True, text=True, check=True)
    return result.stdout

def create_github_issue(title, body):
    """Creates a GitHub issue using the GitHub CLI (gh)."""
    print(f"Creating GitHub issue: {title}")
    subprocess.run([
        "gh", "issue", "create",
        "--title", title,
        "--body", body,
        "--label", "research"
    ], check=True)

def main():
    questions_file = sys.argv[1] if len(sys.argv) > 1 else "batch_questions.json"
    if not os.path.exists(questions_file):
        print(f"Questions file not found: {questions_file}")
        sys.exit(1)

    with open(questions_file, "r") as f:
        batch_data = json.load(f)

    for item in batch_data.get("questions", []):
        q_id = item.get("id")
        title = item.get("title")
        question = item.get("question")

        try:
            report = run_opencode_query(question)
            issue_body = f"### Research Prompt\n> {question}\n\n### Findings & Analysis\n\n{report}"
            create_github_issue(f"[Research] {title} (#{q_id})", issue_body)
        except Exception as e:
            print(f"Failed to process question {q_id}: {e}")

if __name__ == "__main__":
    main()
```

### Batch Questions Input File (`batch_questions.json`)
```json
{
  "questions": [
    {
      "id": 1,
      "title": "Analyze duplicate code across card games",
      "question": "Scan rust/klondike and other card/board game directories for duplicated utility functions and recommend shared library extractions."
    },
    {
      "id": 2,
      "title": "Investigate WebAssembly export size optimization for Godot",
      "question": "Review Godot export presets and cargo build profiles across extensions for techniques to reduce WASM binary sizes."
    }
  ]
}
```

### GitHub Actions Workflow (`.github/workflows/batch-research.yml`)
```yaml
name: batch-research-background

on:
  schedule:
    - cron: '0 2 * * *' # Run nightly at 2 AM UTC
  workflow_dispatch:

jobs:
    background-research:
      runs-on: ubuntu-latest
      permissions:
        issues: write
        contents: read
      steps:
        - uses: actions/checkout@v4
        - uses: actions/setup-node@v4
          with:
            node-version-file: '.nvmrc'
        - name: Install dependencies
          run: npm ci
        - name: Set up Python
          uses: actions/setup-python@v5
          with:
            python-version: '3.10'
        - name: Run Batch Research Script
          env:
            GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
            GOOGLE_GENERATIVE_AI_API_KEY: ${{ secrets.GEMINI_API_KEY }}
            MODEL: google/gemini-flash-lite-latest
          run: |
            python scripts/batch_research_to_issues.py batch_questions.json
```
