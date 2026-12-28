package com.example.securepasswordstore;

import android.content.Context;
import android.util.Log;
import org.godotengine.Godot;
import org.godotengine.plugin.GodotPlugin;

/**
 * Option B (fallback): Godot Android plugin that initializes `ndk-context`
 * for the SecurePasswordStore GDExtension.
 *
 * Prefer Option A (`../../android_context_init.rs`, pure Rust/JNI inside the
 * extension) — this plugin only exists for projects that would rather do
 * the one-time setup from Java. See `../../ANDROID_SETUP.MD`.
 *
 * How it works:
 *  - `your extension's .so` statically links
 *    `android-native-keyring-store`, which exports a JNI initializer
 *    (`Java_io_crates_keyring_Keyring_00024Companion_initializeNdkContext`)
 *    meant to be called once from the host app with a `Context`.
 *  - Loading our own library here resolves that symbol; the call itself is
 *    declared by the tiny shim class in `io/crates/keyring/`
 *    (`Keyring$Companion.java`), whose binary name must match the crate's
 *    expectation exactly — do not rename it.
 *  - The constructor runs during `GodotActivity` creation, i.e. before any
 *    GDScript vault call can happen, and the crate's initializer is itself
 *    exactly-once safe. Do NOT also run Option A: initialize via one path.
 *
 * Adaptation checklist:
 *  - Change the package above to your plugin's package.
 *  - Ship these sources with your project (plugin sources under
 *    `android/plugins/`, or a compiled jar/aar under `addons/` for Gradle
 *    exports) and enable the plugin in the Android export preset.
 *  - Requires the Android library for each ABI you export (see the
 *    `android.*` entries in `SecurePasswordStore.gdextension`).
 */
public class SecurePasswordStoreAndroidPlugin extends GodotPlugin {

    private static final String TAG = "SecurePasswordStorePlugin";

    static {
        // Our GDExtension library; also contains the keyring store's JNI
        // initializer. If this throws (missing ABI library), the extension
        // simply reports the ndk-context error and the app falls back.
        System.loadLibrary("your_extension"); // e.g. "secure_password_store"
    }

    public SecurePasswordStoreAndroidPlugin(Godot godot) {
        super(godot);
        try {
            Context context = getActivity().getApplicationContext();
            io.crates.keyring.Keyring$Companion.initializeNdkContext(context);
            Log.i(TAG, "ndk-context initialized");
        } catch (Throwable t) {
            // Never crash the activity over credential storage: the Rust
            // side converts a missing context into a normal error.
            Log.w(TAG, "ndk-context initialization failed; secure storage unavailable", t);
        }
    }

    @Override
    public String getPluginName() {
        return "SecurePasswordStoreAndroidPlugin";
    }
}
