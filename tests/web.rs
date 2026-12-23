use serde_json::{json, Value};
use std::{
    fs,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::Duration,
};
struct Browser(Child);
impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
#[test]
#[ignore = "requires local test server and Chrome"]
fn login_renders_in_browser() {
    let dir = std::env::temp_dir().join(format!("analytify-browser-{}", std::process::id()));
    let browser = std::env::var("CHROME").unwrap_or("chromium".into());
    let _browser = Browser(
        Command::new(browser)
            .args(std::env::var("CHROME_TEST_FLAG").ok())
            .env("HOME", std::env::temp_dir())
            .arg(format!("--user-data-dir={}", dir.display()))
            .args([
                "--headless",
                "--disable-gpu",
                "--remote-debugging-port=0",
                "--no-first-run",
                "--disable-background-networking",
                "about:blank",
            ])
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    for _ in 0..100 {
        if dir.join("DevToolsActivePort").exists() {
            break;
        }
        sleep(Duration::from_millis(100));
    }
    let info = fs::read_to_string(dir.join("DevToolsActivePort")).unwrap();
    let port = info.lines().next().unwrap();
    let url = format!("ws://127.0.0.1:{port}{}", info.lines().nth(1).unwrap());
    let (mut socket, _) = tungstenite::connect(url.as_str()).unwrap();
    let mut id = 0;
    let mut call = |method: &str, params: Value, session: &str| {
        id += 1;
        let mut request = json!({"id":id,"method":method,"params":params});
        if !session.is_empty() {
            request["sessionId"] = session.into();
        }
        socket.send(request.to_string().into()).unwrap();
        loop {
            let msg: Value =
                serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
            if msg["method"].as_str().is_some_and(|m| {
                m.starts_with("ServiceWorker.")
                    || m == "Runtime.exceptionThrown"
                    || m == "Log.entryAdded"
            }) {
                eprintln!("{msg}");
            }
            if msg["id"] == id {
                assert!(msg.get("error").is_none(), "{msg}");
                break msg["result"].clone();
            }
        }
    };
    let target = call("Target.createTarget", json!({"url":"about:blank"}), "");
    let sess = call(
        "Target.attachToTarget",
        json!({"targetId":target["targetId"],"flatten":true}),
        "",
    );
    let s = sess["sessionId"].as_str().unwrap();
    for method in ["ServiceWorker.enable", "Log.enable", "Runtime.enable"] {
        call(method, json!({}), s);
    }
    call("Page.navigate", json!({"url":"http://127.0.0.1:4200/"}), s);
    let mut text = String::new();
    for _ in 0..50 {
        sleep(Duration::from_millis(100));
        text = call("Accessibility.getFullAXTree", json!({}), s).to_string();
        if text.contains("Connect Spotify") {
            break;
        }
    }
    for expected in [
        "Connect Spotify",
        "Appearance",
        "Legal & Privacy",
        "Explore sample data",
    ] {
        assert!(text.contains(expected), "missing {expected} in {text}");
    }
    let capture = |v: Value, name: &str| {
        use base64::{engine::general_purpose::STANDARD, Engine};
        fs::write(
            format!("target/{name}.png"),
            STANDARD.decode(v["data"].as_str().unwrap()).unwrap(),
        )
        .unwrap();
    };
    for (width, height) in [(402, 874), (1320, 944)] {
        call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":width,"height":height,"deviceScaleFactor":1,"mobile":width<500}),
            s,
        );
        sleep(Duration::from_millis(100));
        capture(
            call("Page.captureScreenshot", json!({}), s),
            &format!("login-{width}"),
        );
    }
    macro_rules! click{($name:expr)=>{{
 let ax=call("Accessibility.getFullAXTree",json!({}),s);
 let node=ax["nodes"].as_array().unwrap().iter().find(|n|n["role"]["value"]=="button" && n["name"]["value"].as_str().unwrap_or("").contains($name)).unwrap_or_else(||panic!("missing button {}",$name));
 let id=node["backendDOMNodeId"].clone();
 call("DOM.scrollIntoViewIfNeeded",json!({"backendNodeId":id}),s);
 let rect=call("DOM.getBoxModel",json!({"backendNodeId":id}),s);
 let bounds=&rect["model"]["content"];
 let x=(bounds[0].as_f64().unwrap()+bounds[4].as_f64().unwrap())/2.;
 let y=(bounds[1].as_f64().unwrap()+bounds[5].as_f64().unwrap())/2.;
 for event in ["mousePressed","mouseReleased"]{
 call("Input.dispatchMouseEvent",json!({"type":event,"button":"left","x":x,"y":y,"clickCount":1}),s);
 }
 sleep(Duration::from_millis(150));
 }}}
    let install = call("Page.getInstallabilityErrors", json!({}), s);
    assert_eq!(install["installabilityErrors"], json!([]));
    click!("Connect Spotify");
    click!("Back");
    click!("Explore sample data");
    capture(call("Page.captureScreenshot", json!({}), s), "stats");
    click!("Artists");
    click!("June");
    capture(call("Page.captureScreenshot", json!({}), s), "artist");
    click!("Close");
    click!("Genres");
    call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width":402,"height":874,"deviceScaleFactor":1,"mobile":true}),
        s,
    );
    click!("Pop");
    capture(call("Page.captureScreenshot", json!({}), s), "genres");
    click!("Close");
    click!("History");
    assert!(call("Accessibility.getFullAXTree", json!({}), s)
        .to_string()
        .contains("Uferlicht"));
    call("Network.enable", json!({}), s);
    call(
        "Network.emulateNetworkConditions",
        json!({"offline":true,"latency":0,"downloadThroughput":0,"uploadThroughput":0}),
        s,
    );
    call("Page.reload", json!({}), s);
    sleep(Duration::from_secs(2));
    assert!(
        call("Accessibility.getFullAXTree", json!({}), s)
            .to_string()
            .contains("Connect Spotify"),
        "offline startup failed"
    );
}
