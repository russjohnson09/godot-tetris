package io.crates.keyring;

import android.content.Context;

/**
 * JNI shim for the initializer exported by `android-native-keyring-store`
 * 2.x from `libsecure_password_store_godot.so`.
 *
 * The crate exports
 * `Java_io_crates_keyring_Keyring_00024Companion_initializeNdkContext`
 * ("_00024" is the JNI mangling of `$"), expecting host apps to declare the
 * matching Kotlin class `io.crates.keyring.Keyring` with a companion-object
 * `external fun initializeNdkContext(Context)`. We declare the equivalent
 * Java class instead: same binary name, same method name, so the JVM binds
 * this declaration to the crate's exported symbol.
 *
 * The Rust function ignores its second argument, so declaring the method
 * `static` here is fine. Do not rename the package or class — the binary
 * name is the contract.
 */
public final class Keyring$Companion {

    private Keyring$Companion() {
        // Not instantiable; declaration-only shim.
    }

    /** Registers `context` with `ndk-context` (exactly-once, crate-guarded). */
    public static native void initializeNdkContext(Context context);
}
