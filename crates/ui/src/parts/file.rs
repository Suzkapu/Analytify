use dioxus::prelude::*;

/// Lets someone choose a file with text. `onpick` gets the text, or nothing if it is not text.
/// Someone who changes their mind causes no answer. The `id` is used only once on a page.
#[component]
pub fn FileField(
    id: String,
    label: String,
    accept: String,
    disabled: bool,
    onpick: EventHandler<Option<String>>,
) -> Element {
    #[cfg(target_os = "android")]
    android::use_files(id.clone(), onpick);
    rsx! {
        label { class: "stack",
            {label}
            input {
                id,
                r#type: "file",
                accept,
                disabled,
                onchange: move |event| async move {
                    if let Some(file) = event.files().into_iter().next() {
                        onpick.call(file.read_string().await.ok());
                    }
                },
            }
        }
    }
}

/// The window library stops every file field and opens a dialog of its own, but it has none for
/// Android. So the page keeps the touch to itself, and Android opens its own list of files.
#[cfg(target_os = "android")]
mod android {
    use super::*;

    const LISTEN: &str = "
        const id = await dioxus.recv();
        let field;
        while (!(field = document.getElementById(id))) await new Promise(requestAnimationFrame);
        const text = async (file) => new TextDecoder('utf-8', { fatal: true })
            .decode(await file.arrayBuffer());
        field.addEventListener('click', (event) => event.stopPropagation());
        field.addEventListener('input', (event) => event.stopPropagation());
        field.addEventListener('change', async (event) => {
            event.stopPropagation();
            const file = field.files[0];
            if (file) dioxus.send(await text(file).catch(() => null));
        });
        await new Promise(() => {});";

    pub fn use_files(id: String, onpick: EventHandler<Option<String>>) {
        use_future(move || {
            let id = id.clone();
            async move {
                let mut page = document::eval(LISTEN);
                let _ = page.send(id);
                while let Ok(text) = page.recv().await {
                    onpick.call(text);
                }
            }
        });
    }
}
