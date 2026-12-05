Read `test_targets.md` and pick ONLY the first unchecked `- [ ]` item.

1. Read only the target source file listed on that line.
2. Add ONE unit test using the exact `<test_function_name>` specified:
   - The test must pass against the current implementation (do not change production code).
   - If a potential bug note is listed, add a concise `// BUG NOTE: ...` comment directly above the `#[test]` attribute explaining the discrepancy.
3. Run `cargo test -p tetris_core <test_function_name>` to confirm it compiles and passes.
4. Update `test_targets.md` to mark that single item as `- [x]`.

Stop immediately after completing this one item.