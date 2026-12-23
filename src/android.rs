//! Android preview. The APK embeds the same Dioxus bundle as desktop.
//! Android opens it in the system browser to keep OAuth out of embedded views.
#![cfg(all(target_os = "android", feature = "bundle"))]
mod desktop;

use jni::{objects::JObject, JNIEnv};
use ndk_sys::ANativeActivity;
use std::{net::TcpListener, sync::OnceLock};

static SERVING: OnceLock<bool> = OnceLock::new();

fn open(env: &mut JNIEnv, activity: &JObject) -> jni::errors::Result<()> {
    let url = env.new_string("http://127.0.0.1:4200/")?;
    let uri = env
        .call_static_method(
            "android/net/Uri",
            "parse",
            "(Ljava/lang/String;)Landroid/net/Uri;",
            &[(&url).into()],
        )?
        .l()?;
    let action = env.new_string("android.intent.action.VIEW")?;
    let intent = env.new_object(
        "android/content/Intent",
        "(Ljava/lang/String;Landroid/net/Uri;)V",
        &[(&action).into(), (&uri).into()],
    )?;
    env.call_method(
        activity,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[(&intent).into()],
    )?;
    Ok(())
}

/// # Safety
/// Called only by Android with a valid NativeActivity on its main thread.
#[no_mangle]
pub unsafe extern "C" fn ANativeActivity_onCreate(
    activity: *mut ANativeActivity,
    _state: *mut std::ffi::c_void,
    _len: usize,
) {
    let Some(native) = activity.as_ref() else {
        return;
    };
    if *SERVING.get_or_init(|| {
        let Ok(server) = TcpListener::bind("127.0.0.1:4200") else {
            return false;
        };
        std::thread::Builder::new()
            .spawn(move || desktop::serve(server))
            .is_ok()
    }) {
        if let Ok(mut env) = JNIEnv::from_raw(native.env) {
            let object = JObject::from_raw(native.clazz);
            if open(&mut env, &object).is_err() {
                let _ = env.exception_clear();
            }
        }
    }
    ndk_sys::ANativeActivity_finish(activity);
}
