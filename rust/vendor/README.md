# Vendored Godot 3 GDNative crates

Patched copies of `gdnative-core`/`gdnative-sys` (godot-rust 0.11.3) used by the
`*_godot3` crates via `[patch.crates-io]`. The unpatched source these were
vendored from is the published 0.11.3 release on crates.io —
[`gdnative-core`](https://crates.io/crates/gdnative-core/0.11.3) and
[`gdnative-sys`](https://crates.io/crates/gdnative-sys/0.11.3) (upstream
repository: <https://github.com/godot-rust/godot-rust>). Everything here is
byte-identical to that release except the four changes below (plus the
`Cargo.toml` normalization `cargo vendor` applies). Four changes vs. upstream:

1. **`gdnative-core/src/export/method.rs`** — zero-argument `#[method]` calls
   arrive from Godot 3 with a null `args` pointer under newer rustc;
   `num_args == 0 && args.is_null()` is guarded before `from_raw_parts`
   (would otherwise be UB / crash on rustc 1.8x+).

2. **`gdnative-sys/godot_headers/gdnative/gdnative.h`** — bindgen 0.63 paired
   with libclang >= 20 emits `pub _address: u8` opaque blobs for any struct
   referenced (by typedef or by pointer field) before its definition.
   `godot_gdnative_api_struct`'s typedef/definition order is swapped, and
   `godot_gdnative_init_options.api_struct` is `const void *` instead of a
   forward reference to `godot_gdnative_core_api_struct`.

3. **`gdnative-core/src/private.rs`** — casts `options.api_struct`
   (`*const c_void` now) to `*const godot_gdnative_core_api_struct` for
   `GodotApi::from_raw`.

4. **`gdnative-sys/build.rs`** — allowlists `native_call_cb`, a typedef that
   does not match the `godot.*` allowlist but is referenced by the generated
   `api_wrapper.rs` (`godot_register_native_call_type`). With the opaque-struct
   bug it was never pulled in transitively; the explicit allowlist emits it
   unconditionally.
