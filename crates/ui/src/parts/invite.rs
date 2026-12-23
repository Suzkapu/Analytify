use super::{Icon, Symbol};
use crate::use_ui;
use analytify_platform::{self as platform, Handover};
use dioxus::prelude::*;
use qrcodegen::{QrCode, QrCodeEcc};

/// An invitation as a QR code and as a link to pass on.
#[component]
pub fn InviteLink(title: String, link: String) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let address = link.clone();
    let share = move |_| {
        let (title, address) = (title.clone(), address.clone());
        async move {
            match platform::share_link(&title, &address).await {
                Handover::Copied => ui.say(l.t("Link kopiert", "Link copied")),
                Handover::Failed => ui.say(l.t(
                    "Kopieren ging nicht. Markiere den Link und kopiere ihn selbst.",
                    "Could not copy. Select the link and copy it yourself.",
                )),
                Handover::Shared | Handover::Cancelled => {}
            }
        }
    };
    rsx! {
        div { class: "invite",
            if let Some((size, path)) = drawing(&link) {
                svg {
                    class: "qr",
                    view_box: "0 0 {size} {size}",
                    role: "img",
                    "aria-label": l.t("QR-Code mit dem Einladungslink", "QR code with the invitation link"),
                    path { d: path }
                }
            }
            code { class: "link", "{link}" }
            button { class: "primary", r#type: "button", onclick: share,
                Symbol { icon: Icon::Sharing }
                {l.t("Link teilen", "Share link")}
            }
        }
    }
}

/// The dark squares as one path, with the empty border that scanners need.
fn drawing(text: &str) -> Option<(i32, String)> {
    const BORDER: i32 = 4;
    let code = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
    let mut path = String::new();
    for y in 0..code.size() {
        for x in 0..code.size() {
            if code.get_module(x, y) {
                path.push_str(&format!("M{} {}h1v1h-1z", x + BORDER, y + BORDER));
            }
        }
    }
    Some((code.size() + 2 * BORDER, path))
}
