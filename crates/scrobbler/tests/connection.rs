//! What the scrobbler and the server say to each other. Every key here is invented.

use analytify_scrobbler::{Delivery, Key, Refused, answer, mark, token, validated};
use serde_json::{Value, json};

#[test]
fn the_token_is_found_however_the_scrobbler_writes_it() {
    // Web Scrobbler and Pano Scrobbler differ in the first letter.
    assert_eq!(token("Token abc"), Some("abc"));
    assert_eq!(token("token  abc "), Some("abc"));
    for wrong in ["", "abc", "Token", "Token ", "Bearer abc", "Token a b"] {
        assert_eq!(token(wrong), None, "{wrong}");
    }
}

#[test]
fn only_the_mark_of_a_key_is_ever_saved() {
    let key = Key::new([7; 32]);
    assert_eq!(key.secret, "07".repeat(32));
    assert_eq!(key.mark, mark(&key.secret));
    assert_ne!(key.mark, key.secret);
    assert_ne!(key.mark, Key::new([8; 32]).mark);
    // Marks are saved, so the way they are made can never change.
    let known = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(mark("abc"), known);
}

#[test]
fn a_key_never_ends_up_in_a_log() {
    let key = Key::new([7; 32]);
    assert_eq!(format!("{key:?}"), "Key { .. }");
}

fn parsed(answer: (u16, String)) -> (u16, Value) {
    (answer.0, serde_json::from_str(&answer.1).unwrap())
}

#[test]
fn the_scrobbler_hears_what_became_of_its_plays() {
    let delivery = Delivery {
        plays: vec![],
        skipped: 3,
    };
    // A bad entry would only be sent again and again.
    assert_eq!(
        parsed(answer(&Ok(delivery))),
        (200, json!({ "status": "ok" }))
    );
    for refused in [Refused::Unreadable, Refused::TooMany] {
        let (code, text) = parsed(answer(&Err(refused)));
        assert_eq!((code, &text["code"]), (400, &json!(400)));
        assert!(text["error"].as_str().is_some_and(|e| !e.is_empty()));
    }
}

#[test]
fn a_scrobbler_can_check_its_key_when_it_is_set_up() {
    let (code, text) = parsed(validated(Some("mira \"m\"")));
    assert_eq!(code, 200);
    assert_eq!(text["valid"], json!(true));
    assert_eq!(text["user_name"], json!("mira \"m\""));
    let (code, text) = parsed(validated(None));
    assert_eq!((code, &text["valid"]), (200, &json!(false)));
    assert_eq!(text.get("user_name"), None);
}
