

npm install -g @opencode/cli


opencode



I don't think I really have a working sprite sheet here.


I think I'll just use a single image and rotate it when the rust extension sends the rotate_clockwise or rotate_counterclockwise event on a piece.



ollama run qwen2.5-coder:7b


ollama pull qwen3:8b
ollama serve


ollama launch opencode



ollama create qwen3.5:4b-16k -f .\qwen-35-16



ollama run qwen2.5-coder:7b

ollama create qwen3.5:4b-32k -f .\qwen-35-32

opencode run --model ollama/qwen3.5:4b-32k --agent build "Look for potential bugs in tetris_core/src/lib.rs, add unit tests to expose those bugs, and exit after confirming that the tests run and expose the bugs. Include a log of your work in bug-fixes-log.txt"


opencode run  --format json --model ollama/qwen3.5:4b-32k --agent build "Create a new rust project under math_misc. It should work as a shareable library. It should start out with a single function fib that returns the nth number in a fibonacci sequence."


opencode run --model ollama/qwen3.5:4b-32k --agent build "Create a new rust project under math_misc. It should work as a shareable library. It should start out with a single function fib that returns the nth number in a fibonacci sequence."


ollama stop qwen3.5:4b-16k

cd misc/fibonacci_lib

opencode run --model ollama/qwen3.5:4b-32k --agent build "Add some information on the history of the fibonacci sequence under docs."



opencode run --model ollama/qwen3.5:4b-32k --agent build "Create a docs folder with a placeholder file HISTORY.md"


Get-Content "$env:LOCALAPPDATA\Ollama\server.log" -Tail 50 -Wait


ollama run qwen3.5:4b-8k "ready"


ollama run qwen3.5:4b-32k "ready"


ollama run qwen3.5:4b-16k "ready"



opencode run --model ollama/qwen3.5:4b-32k --agent build "Add some information on the history of the fibonacci sequence under docs."



opencode run --model ollama/qwen3.5:4b --agent build "Add some information on the history of the fibonacci sequence under docs."



Inspect `tetris_core` and add at most 4 focused unit tests covering core game rules (e.g., piece movement, rotation, collision, or line clears).

Constraints:
- All new tests must pass against the current implementation; do not change production logic.
- Add a one-line `// NOTE (potential bug): ...` comment on any test where current behavior looks questionable.
- Keep reasoning and explanations brief; write the tests directly and run `cargo test -p tetris_core` to confirm they pass.
