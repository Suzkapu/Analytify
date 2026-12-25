use super::*;
use jni::objects::{JObject, JString, JValue};
use jni::{Env, JavaVM, jni_sig, jni_str};
use std::sync::atomic::AtomicU64;
use std::time::Duration;

pub const KEEPS_SESSION: bool = true;

/// Android opens this app for addresses that start like this, see `AndroidManifest.xml`.
const SCHEME: &str = "net.dynv6.analytify:/";
const PATIENCE: Duration = Duration::from_secs(15 * 60);

/// Runs `work` with the open screen of the app. `None` if Android reports an error.
fn with_screen<T>(work: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<T>) -> Option<T> {
    let context = ndk_context::android_context();
    // SAFETY: the window library sets this pointer before our code starts and keeps it valid for as
    // long as the app runs.
    #[allow(unsafe_code)]
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) };
    // Also clears what Android threw and frees every object that `work` created.
    vm.attach_current_thread(|env| {
        // SAFETY: as above. The object is only borrowed and never released here.
        #[allow(unsafe_code)]
        let screen = unsafe { JObject::from_raw(env, context.context().cast()) };
        work(env, &screen)
    })
    .ok()
}

/// The text of a Java string. `None` if there is none.
fn text(env: &mut Env, value: JObject) -> jni::errors::Result<Option<String>> {
    if value.is_null() {
        return Ok(None);
    }
    let value = env.cast_local::<JString>(value)?;
    value.try_to_string(env).map(Some)
}

pub fn folder() -> Option<PathBuf> {
    with_screen(|env, screen| {
        let folder = env
            .call_method(
                screen,
                jni_str!("getFilesDir"),
                jni_sig!("()Ljava/io/File;"),
                &[],
            )?
            .l()?;
        let path = env
            .call_method(
                folder,
                jni_str!("getPath"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        Ok(text(env, path)?.map(PathBuf::from))
    })
    .flatten()
}

pub async fn copy_text(text: &str) -> bool {
    with_screen(|env, screen| {
        let name = env.new_string("clipboard")?;
        let clipboard = env
            .call_method(
                screen,
                jni_str!("getSystemService"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[JValue::Object(&name)],
            )?
            .l()?;
        let (label, text) = (env.new_string("Analytify")?, env.new_string(text)?);
        let clip = env
            .call_static_method(
                jni_str!("android/content/ClipData"),
                jni_str!("newPlainText"),
                jni_sig!(
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"
                ),
                &[JValue::Object(&label), JValue::Object(&text)],
            )?
            .l()?;
        env.call_method(
            clipboard,
            jni_str!("setPrimaryClip"),
            jni_sig!("(Landroid/content/ClipData;)V"),
            &[JValue::Object(&clip)],
        )?;
        Ok(())
    })
    .is_some()
}

/// Opens the share menu of Android. It does not tell whether something was chosen.
pub async fn share_link(title: &str, url: &str) -> Handover {
    let opened = with_screen(|env, screen| {
        let action = env.new_string("android.intent.action.SEND")?;
        let intent = env.new_object(
            jni_str!("android/content/Intent"),
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&action)],
        )?;
        let kind = env.new_string("text/plain")?;
        env.call_method(
            &intent,
            jni_str!("setType"),
            jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
            &[JValue::Object(&kind)],
        )?;
        for (key, value) in [
            ("android.intent.extra.SUBJECT", title),
            ("android.intent.extra.TEXT", url),
        ] {
            let (key, value) = (env.new_string(key)?, env.new_string(value)?);
            env.call_method(
                &intent,
                jni_str!("putExtra"),
                jni_sig!("(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;"),
                &[JValue::Object(&key), JValue::Object(&value)],
            )?;
        }
        let title = env.new_string(title)?;
        let menu = env
            .call_static_method(
                jni_str!("android/content/Intent"),
                jni_str!("createChooser"),
                jni_sig!(
                    "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;"
                ),
                &[JValue::Object(&intent), JValue::Object(&title)],
            )?
            .l()?;
        env.call_method(
            screen,
            jni_str!("startActivity"),
            jni_sig!("(Landroid/content/Intent;)V"),
            &[JValue::Object(&menu)],
        )?;
        Ok(())
    });
    match opened {
        Some(()) => Handover::Shared,
        None => Handover::Failed,
    }
}

/// Puts a file into the downloads. Android 10 and later need no permission for that.
pub fn save_file(name: &str, text: &str) -> FileSaved {
    let saved = with_screen(|env, screen| {
        let values = env.new_object(
            jni_str!("android/content/ContentValues"),
            jni_sig!("()V"),
            &[],
        )?;
        for (key, value) in [("_display_name", name), ("mime_type", crate::kind_of(name))] {
            let (key, value) = (env.new_string(key)?, env.new_string(value)?);
            env.call_method(
                &values,
                jni_str!("put"),
                jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
                &[JValue::Object(&key), JValue::Object(&value)],
            )?;
        }
        let downloads = env
            .get_static_field(
                jni_str!("android/provider/MediaStore$Downloads"),
                jni_str!("EXTERNAL_CONTENT_URI"),
                jni_sig!("Landroid/net/Uri;"),
            )?
            .l()?;
        let files = env
            .call_method(
                screen,
                jni_str!("getContentResolver"),
                jni_sig!("()Landroid/content/ContentResolver;"),
                &[],
            )?
            .l()?;
        let place = env
            .call_method(
                &files,
                jni_str!("insert"),
                jni_sig!("(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;"),
                &[JValue::Object(&downloads), JValue::Object(&values)],
            )?
            .l()?;
        let written = write_to(env, &files, &place, text);
        if written.is_err() {
            // Half an export looks like a whole one.
            env.exception_clear();
            env.call_method(
                &files,
                jni_str!("delete"),
                jni_sig!("(Landroid/net/Uri;Ljava/lang/String;[Ljava/lang/String;)I"),
                &[
                    JValue::Object(&place),
                    JValue::Object(&JObject::null()),
                    JValue::Object(&JObject::null()),
                ],
            )?;
        }
        written
    });
    match saved {
        Some(()) => FileSaved::Downloads(name.into()),
        None => FileSaved::Failed,
    }
}

fn write_to(
    env: &mut Env,
    files: &JObject,
    place: &JObject,
    text: &str,
) -> jni::errors::Result<()> {
    let stream = env
        .call_method(
            files,
            jni_str!("openOutputStream"),
            jni_sig!("(Landroid/net/Uri;)Ljava/io/OutputStream;"),
            &[JValue::Object(place)],
        )?
        .l()?;
    let bytes = env.byte_array_from_slice(text.as_bytes())?;
    env.call_method(
        &stream,
        jni_str!("write"),
        jni_sig!("([B)V"),
        &[JValue::Object(&bytes)],
    )?;
    env.call_method(&stream, jni_str!("close"), jni_sig!("()V"), &[])?;
    Ok(())
}

/// Puts the app in the background, as the back button does in other apps.
pub fn leave_app() {
    with_screen(|env, screen| {
        env.call_method(
            screen,
            jni_str!("moveTaskToBack"),
            jni_sig!("(Z)Z"),
            &[JValue::Bool(true)],
        )?;
        Ok(())
    });
}

/// The address another app opened Analytify with, for example the browser after the sign-in.
/// Each one is handed out once.
fn opened_with() -> Option<String> {
    with_screen(|env, screen| {
        let intent = env
            .call_method(
                screen,
                jni_str!("getIntent"),
                jni_sig!("()Landroid/content/Intent;"),
                &[],
            )?
            .l()?;
        if intent.is_null() {
            return Ok(None);
        }
        let address = env
            .call_method(
                &intent,
                jni_str!("getDataString"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        let Some(address) = text(env, address)? else {
            return Ok(None);
        };
        let empty = env.new_object(jni_str!("android/content/Intent"), jni_sig!("()V"), &[])?;
        env.call_method(
            screen,
            jni_str!("setIntent"),
            jni_sig!("(Landroid/content/Intent;)V"),
            &[JValue::Object(&empty)],
        )?;
        Ok(Some(address))
    })
    .flatten()
}

/// Android may have ended the app while the browser was open. Then the answer arrives here.
pub fn path_and_query() -> (String, String) {
    returns::parts(&opened_with().unwrap_or_default(), SCHEME)
}

/// Comes back from another website through an address that only this app opens.
pub struct WayBack {
    path: &'static str,
}

impl WayBack {
    /// The address to register at the other website.
    pub fn registered(path: &str) -> String {
        format!("{SCHEME}{path}")
    }

    pub async fn prepare(path: &'static str) -> Option<Self> {
        Some(Self { path })
    }

    pub fn address(&self) -> String {
        Self::registered(self.path)
    }

    /// Opens the browser and returns the query it comes back with. Answers without `proof`
    /// come from somewhere else and are ignored. `None` if a newer sign-in took over.
    pub async fn visit(self, url: &str, proof: &str) -> Option<String> {
        webbrowser::open(url).ok()?;
        Self::resume(self.path, proof).await
    }

    /// Waits for the browser to come back, also when the app was ended after opening it. Android hands
    /// over the address only after such a start, so `path_and_query` can miss it.
    pub async fn resume(path: &str, proof: &str) -> Option<String> {
        static NEWEST: AtomicU64 = AtomicU64::new(0);
        let wait = returns::wait(&NEWEST, path_and_query, path, proof);
        tokio::time::timeout(PATIENCE, wait).await.ok().flatten()
    }
}
