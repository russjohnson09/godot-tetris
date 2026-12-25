//! Option A (recommended): initialize `ndk-context` lazily from inside the
//! GDExtension — pure Rust + JNI, no Java/Kotlin plugin and no export-preset
//! changes required. See `rust/secure_password_store/ANDROID_SETUP.MD` for
//! the full story.
//!
//! This module is declared Android-only from the crate root (`lib.rs`):
//!
//! ```rust,ignore
//! #[cfg(target_os = "android")]
//! mod android_context_init;
//! ```
//!
//! It relies on the Android-only `jni` 0.22 / `ndk-context` 0.1 dependencies
//! declared in this crate's `Cargo.toml` (`ndk-context` is the same version
//! `android-native-keyring-store` 2.x already pulls in through the
//! `secure_password_store_core` crate, so no new crates enter the tree).
//!
//! [`ensure_android_context`] is called once from `ready()` before the
//! first store operation (restoring the saved Firebase refresh token).
//! A failure is harmless: the core crate keeps converting the
//! missing-context panic into a normal error, so the app degrades
//! gracefully to in-memory-only sessions.
//!
//! Copied from `archive/rust/secure_password_store/secure_password_store_godot`
//! (same implementation, header adapted): both extensions serve the
//! same Android exports, and `ndk-context` allows exactly one
//! initialization per process — whichever extension runs first wins,
//! the other one's `OnceLock`/global registration would fail on a
//! second call. (The two apps are separate exports today, so there
//! is no double-init in practice; if they ever share one export,
//! keep only one copy of this module.)

use std::ffi::{c_char, c_int, c_void};
use std::sync::OnceLock;

use jni::{
    Env, JavaVM, jni_sig, jni_str,
    objects::{Global, JObject},
    refs::Reference,
    sys::{jint, jsize},
};

/// Retained for the process lifetime: the raw `jobject` handed to
/// `ndk-context` is only valid while its global reference lives.
static INIT: OnceLock<Result<Global<JObject<'static>>, String>> = OnceLock::new();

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

fn init_android_context() -> Result<Global<JObject<'static>>, String> {
    let vm = created_java_vm()?;
    let global = vm
        .attach_current_thread(application_context)
        .map_err(|e| e.to_string())?;
    // SAFETY: `vm` is the process JavaVM and `global` is retained by the
    // `INIT` static for the life of the process. `OnceLock` guarantees this
    // runs exactly once, which `ndk-context` requires (a second call aborts);
    // its "before main" wording targets `ndk-glue` apps — an extension has
    // no `main`, and the pointers are only read later by store operations.
    unsafe {
        ndk_context::initialize_android_context(
            vm.get_raw() as *mut c_void,
            global.as_obj().as_raw() as *mut c_void,
        );
    }
    Ok(global)
}

fn application_context(env: &mut Env) -> jni::errors::Result<Global<JObject<'static>>> {
    // `Application` is a `Context`, which is all the store needs (it only
    // ever calls `getSharedPreferences`/`getApplicationContext` on it).
    // Caveat: `ActivityThread.currentApplication()` is a non-SDK interface;
    // it is greylisted and widely used, but if a future Android version
    // blocks the lookup, fall back to the plugin approach — see
    // `rust/secure_password_store/ANDROID_SETUP.MD` ("Non-SDK interface note").
    let application: JObject = env
        .call_static_method(
            jni_str!("android/app/ActivityThread"),
            jni_str!("currentApplication"),
            jni_sig!("()Landroid/app/Application;"),
            &[],
        )?
        .l()?;
    if application.is_null() {
        return Err(jni::errors::Error::NullPtr(
            "ActivityThread.currentApplication() returned null",
        ));
    }
    env.new_global_ref(application)
}

fn created_java_vm() -> Result<JavaVM, String> {
    // `JNI_GetCreatedJavaVMs`: Invocation API entry point exported by the
    // JavaVM implementation; returns every VM created in this process.
    // https://docs.oracle.com/en/java/javase/17/docs/specs/jni/jni.html
    //
    // The symbol lives in libnativehelper.so, which the Android runtime
    // loads into every app process but does not expose to libraries
    // dlopen'd later (it is not in the global symbol scope), so a plain
    // `extern` declaration fails at dlopen time with "cannot locate
    // symbol". The NDK only ships libnativehelper stubs for API 31+,
    // above cargo-ndk's default platform, so linking `-lnativehelper`
    // is not an option either. Resolve it at runtime instead: libdl is
    // already a DT_NEEDED of this library.
    //
    // The dlopen handle must stay open for the process lifetime: the
    // runtime loads libnativehelper in a different linker namespace, so
    // this dlopen creates a separate instance whose only reference is
    // our handle — dlclose would unmap it and the fn pointer would jump
    // into freed memory (observed as SIGSEGV in created_java_vm). The
    // leaked handle is intentional; RTLD_NODELETE additionally blocks
    // any unload.
    type GetCreatedJavaVMs = unsafe extern "system" fn(*mut *mut c_void, jsize, *mut jsize) -> jint;

    unsafe extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }

    // RTLD_NOW | RTLD_NODELETE (LP64 Android); bionic ignores lazy
    // binding anyway.
    const RTLD_NOW: c_int = 0x2;
    const RTLD_NODELETE: c_int = 0x1000;

    // SAFETY: the pointers are valid NUL-terminated C strings for the
    // duration of each call, and the returned fn pointer stays valid
    // because the library is never unloaded (see above).
    let lib = unsafe {
        dlopen(
            b"libnativehelper.so\0".as_ptr().cast(),
            RTLD_NOW | RTLD_NODELETE,
        )
    };
    if lib.is_null() {
        return Err("dlopen(libnativehelper.so) failed".to_string());
    }
    let sym = unsafe { dlsym(lib, b"JNI_GetCreatedJavaVMs\0".as_ptr().cast()) };
    if sym.is_null() {
        return Err("JNI_GetCreatedJavaVMs not found in libnativehelper.so".to_string());
    }
    let get_created_java_vms: GetCreatedJavaVMs = unsafe { std::mem::transmute(sym) };

    let mut vm_ptr: *mut c_void = std::ptr::null_mut();
    let mut count: jsize = 0;
    let status = unsafe { get_created_java_vms(&mut vm_ptr, 1, &mut count) };
    if status != 0 || count < 1 || vm_ptr.is_null() {
        return Err(format!(
            "JNI_GetCreatedJavaVMs failed (status {status}, count {count})"
        ));
    }
    // SAFETY: `vm_ptr` was just returned by the VM as a live `JavaVM*`.
    Ok(unsafe { JavaVM::from_raw(vm_ptr.cast()) })
}
