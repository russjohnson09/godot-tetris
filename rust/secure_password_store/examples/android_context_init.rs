//! Option A (recommended): initialize `ndk-context` lazily from inside the
//! GDExtension — pure Rust + JNI, no Java/Kotlin plugin and no export-preset
//! changes required. See `../ANDROID_SETUP.MD` for the full story.
//!
//! How to use this file:
//!
//! 1. Copy it into the extension crate (e.g.
//!    `godot/board_games_godot3/rust/src/firebase_auth/android_context_init.rs`) and declare
//!    it Android-only from the crate root:
//!
//!    ```ignore
//!    #[cfg(target_os = "android")]
//!    mod android_context_init;
//!    ```
//!
//! 2. Add Android-only dependencies (the same versions
//!    `android-native-keyring-store` 2.x already pulls in, so no new crates
//!    enter the tree):
//!
//!    ```toml
//!    [target.'cfg(target_os = "android")'.dependencies]
//!    jni = "0.21"
//!    ndk-context = "0.1"
//!    ```
//!
//! 3. Call [`ensure_android_context`] once before the first store operation
//!    (e.g. at the top of `ready()` or of `store_password`). A failure is
//!    harmless: the core crate keeps converting the missing-context panic
//!    into a normal error, so the app degrades gracefully.
//!
//! Verified to compile against `jni` 0.21.1 and `ndk-context` 0.1.1 (the
//! versions resolved by `android-native-keyring-store` 2.0.0). Runtime
//! behavior still needs an on-device/emulator check — see the verification
//! checklist in `../ANDROID_SETUP.MD`.

use std::ffi::c_void;
use std::sync::OnceLock;

use jni::{
    JNIEnv, JavaVM,
    objects::{GlobalRef, JObject},
    sys::{jint, jsize},
};

/// Retained for the process lifetime: the raw `jobject` handed to
/// `ndk-context` is only valid while its global reference lives.
static INIT: OnceLock<Result<GlobalRef, String>> = OnceLock::new();

/// Initializes the `ndk-context` Android context exactly once.
///
/// The first call fetches the process `JavaVM` and the `Application`
/// context, pins the context with a global reference, and registers both
/// with `ndk_context::initialize_android_context`. Later calls return the
/// cached result: `ndk-context` requires exactly one initialization (a
/// second one aborts), so the `OnceLock` is load-bearing, not decorative.
pub fn ensure_android_context() -> Result<(), String> {
    match INIT.get_or_init(init_android_context) {
        Ok(_) => Ok(()),
        Err(e) => Err(e.clone()),
    }
}

fn init_android_context() -> Result<GlobalRef, String> {
    let vm = created_java_vm()?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let global = application_context(&mut env)?;
    // SAFETY: `vm` is the process JavaVM and `global` is retained by the
    // `INIT` static for the life of the process. `OnceLock` guarantees this
    // runs exactly once, which `ndk-context` requires (a second call aborts);
    // its "before main" wording targets `ndk-glue` apps — an extension has
    // no `main`, and the pointers are only read later by store operations.
    unsafe {
        ndk_context::initialize_android_context(
            vm.get_java_vm_pointer() as *mut c_void,
            global.as_obj().as_raw() as *mut c_void,
        );
    }
    Ok(global)
}

fn application_context(env: &mut JNIEnv) -> Result<GlobalRef, String> {
    // `Application` is a `Context`, which is all the store needs (it only
    // ever calls `getSharedPreferences`/`getApplicationContext` on it).
    // Caveat: `ActivityThread.currentApplication()` is a non-SDK interface;
    // it is greylisted and widely used, but if a future Android version
    // blocks the lookup, fall back to the plugin approach — see
    // `../ANDROID_SETUP.MD` ("Non-SDK interface note").
    let application: JObject = env
        .call_static_method(
            "android/app/ActivityThread",
            "currentApplication",
            "()Landroid/app/Application;",
            &[],
        )
        .map_err(|e| e.to_string())?
        .l()
        .map_err(|e| e.to_string())?;
    if application.is_null() {
        return Err("ActivityThread.currentApplication() returned null".to_string());
    }
    env.new_global_ref(&application).map_err(|e| e.to_string())
}

fn created_java_vm() -> Result<JavaVM, String> {
    // `JNI_GetCreatedJavaVMs`: Invocation API entry point exported by the
    // JavaVM implementation; returns every VM created in this process.
    // https://docs.oracle.com/en/java/javase/17/docs/specs/jni/jni.html
    unsafe extern "system" {
        fn JNI_GetCreatedJavaVMs(
            vm_buf: *mut *mut c_void,
            buf_len: jsize,
            n_vms: *mut jsize,
        ) -> jint;
    }

    let mut vm_ptr: *mut c_void = std::ptr::null_mut();
    let mut count: jsize = 0;
    let status = unsafe { JNI_GetCreatedJavaVMs(&mut vm_ptr, 1, &mut count) };
    if status != 0 || count < 1 || vm_ptr.is_null() {
        return Err(format!(
            "JNI_GetCreatedJavaVMs failed (status {status}, count {count})"
        ));
    }
    // SAFETY: `vm_ptr` was just returned by the VM as a live `JavaVM*`.
    unsafe { JavaVM::from_raw(vm_ptr.cast()).map_err(|e| e.to_string()) }
}
