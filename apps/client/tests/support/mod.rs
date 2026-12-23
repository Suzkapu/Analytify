//! Chrome DevTools Protocol over private pipes. No driver service or debugging port.
mod site;
mod spotify;
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub struct Browser {
    child: Child,
    profile: PathBuf,
    pipe: BufReader<UnixStream>,
    id: u64,
    session: Value,
    origin: String,
    fixtures: spotify::Fixtures,
}

impl Browser {
    pub fn open() -> Self {
        let origin = site::serve();
        let profile =
            std::env::temp_dir().join(format!("analytify-{}-{}", std::process::id(), name()));
        fs::create_dir(&profile).unwrap();
        let (pipe, chrome) = UnixStream::pair().unwrap();
        pipe.set_read_timeout(Some(Duration::from_secs(15)))
            .unwrap();
        // Chrome reads descriptor 3 and writes descriptor 4. Pass arguments without shell expansion.
        let child = Command::new("sh")
            .args([
                "-c",
                r#"exec "$@" 3<&0 4>&1 </dev/null >/dev/null"#,
                "chrome",
            ])
            .arg(std::env::var("CHROME").unwrap_or_else(|_| "google-chrome".into()))
            .args([
                "--headless",
                "--no-first-run",
                "--disable-background-networking",
                "--remote-debugging-pipe",
                "--lang=en-US",
                "--disable-default-apps",
                "--no-proxy-server",
                "--log-level=3",
                "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("about:blank")
            .stdin(Stdio::from(OwnedFd::from(chrome.try_clone().unwrap())))
            .stdout(Stdio::from(OwnedFd::from(chrome)))
            .spawn()
            .unwrap();
        let mut page = Self {
            child,
            profile,
            pipe: BufReader::new(pipe),
            id: 0,
            session: Value::Null,
            origin,
            fixtures: Default::default(),
        };
        let target = page.call("Target.createTarget", json!({"url":"about:blank"}));
        page.session = page.call(
            "Target.attachToTarget",
            json!({"targetId":target["targetId"],"flatten":true}),
        )["sessionId"]
            .take();
        page.resize(1320, 944);
        page.call("Page.bringToFront", json!({}));
        page.call("Page.navigate", json!({"url":format!("{}/",page.origin)}));
        page.wait("document.querySelector('.login-card') !== null");
        page
    }

    fn send(&mut self, method: &str, params: Value) -> u64 {
        self.id += 1;
        let mut msg = json!({"id":self.id,"method":method,"params":params});
        if !self.session.is_null() {
            msg["sessionId"] = self.session.clone();
        }
        let pipe = self.pipe.get_mut();
        serde_json::to_writer(&mut *pipe, &msg).unwrap();
        pipe.write_all(&[0]).unwrap();
        self.id
    }

    pub fn call(&mut self, method: &str, params: Value) -> Value {
        let id = self.send(method, params);
        loop {
            let mut bytes = Vec::new();
            self.pipe.read_until(0, &mut bytes).unwrap();
            assert!(
                bytes.pop().is_some(),
                "Chrome closed the pipe during {method}"
            );
            let mut reply: Value = serde_json::from_slice(&bytes).unwrap();
            if reply["method"] == "Fetch.requestPaused" {
                self.answer(&reply["params"]);
            }
            if reply["id"] == id {
                assert!(reply["error"].is_null(), "{method}: {}", reply["error"]);
                return reply["result"].take();
            }
        }
    }

    pub fn js(&mut self, expr: &str) -> Value {
        let mut result = self.call(
            "Runtime.evaluate",
            json!({"expression":expr,"returnByValue":true}),
        );
        assert!(
            result["exceptionDetails"].is_null(),
            "DOM probe failed: {expr}"
        );
        result["result"]["value"].take()
    }

    pub fn wait(&mut self, expr: &str) {
        let start = Instant::now();
        while self.js(expr) != true {
            assert!(
                start.elapsed() < Duration::from_secs(8),
                "did not reach {expr}"
            );
            thread::sleep(Duration::from_millis(40));
        }
    }

    pub fn click(&mut self, label: &str) {
        let target = format!(
            r#"[...document.querySelectorAll('button,a')].find(e=>e.getClientRects().length && (e.getAttribute('aria-label')||e.innerText.trim().split('\n')[0])==={})"#,
            json!(label)
        );
        self.wait(&format!("Boolean({target})"));
        let point = self.js(&format!("(()=>{{let e={target};e.scrollIntoView({{block:'center'}});let r=e.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]}})()"));
        for event in ["mousePressed", "mouseReleased"] {
            self.call(
                "Input.dispatchMouseEvent",
                json!({"type":event,"button":"left","clickCount":1,"x":point[0],"y":point[1]}),
            );
        }
    }

    pub fn expect_page(&mut self, path: &str, heading: &str) {
        self.wait(&format!(
            "location.pathname==={path:?} && document.querySelector('h1')?.innerText==={heading:?}"
        ));
    }

    pub fn reload(&mut self) {
        self.js("window.beforeReload=true");
        self.call("Page.reload", json!({}));
        self.wait("!window.beforeReload && document.readyState==='complete'");
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":width,"height":height,"deviceScaleFactor":1,"mobile":false}),
        );
    }

    pub fn contrast(&mut self, selector: &str) {
        let pair = self.js(&format!(r#"(()=>{{
          const node=document.querySelector({selector:?});
          const style=getComputedStyle(node);
          let surface=node;
          while(getComputedStyle(surface).backgroundColor==='rgba(0, 0, 0, 0)') surface=surface.parentElement;
          return [style.color,getComputedStyle(surface).backgroundColor];
        }})()"#));
        let luminance = |color: &Value| {
            let rgb = color
                .as_str()
                .unwrap()
                .strip_prefix("rgb(")
                .expect("opaque surface")
                .trim_end_matches(')');
            rgb.split(", ")
                .map(|c| c.parse::<f64>().unwrap() / 255.0)
                .map(|v| {
                    if v <= 0.04045 {
                        v / 12.92
                    } else {
                        ((v + 0.055) / 1.055).powf(2.4)
                    }
                })
                .zip([0.2126, 0.7152, 0.0722])
                .map(|(v, w)| v * w)
                .sum::<f64>()
        };
        let (a, b) = (luminance(&pair[0]), luminance(&pair[1]));
        let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
        eprintln!("{selector} {ratio:.3}");
        assert!(ratio >= 7.0, "{selector}: {pair} yields {ratio}:1");
    }

    fn screenshot(&mut self) {
        let shot = self.call("Page.captureScreenshot", json!({"format":"png"}));
        let data = shot["data"].as_str().unwrap();
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/browser-failures");
        fs::create_dir_all(&dir).unwrap();
        // Keep the PNG exactly as returned by Chrome, embedded in a standalone local report.
        let path = dir.join(format!("{}.html", name()));
        fs::write(&path,format!(r#"<!doctype html><title>Browser failure</title><img alt="Failure screenshot" src="data:image/png;base64,{data}">"#)).unwrap();
        eprintln!("Screenshot: {}", path.display());
    }
}

fn name() -> String {
    thread::current().name().unwrap_or("browser").to_owned()
}

impl Drop for Browser {
    fn drop(&mut self) {
        if thread::panicking() && !self.session.is_null() {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.screenshot()));
        }
        self.session = Value::Null;
        if self.child.try_wait().is_ok_and(|status| status.is_none()) {
            let _ = self
                .pipe
                .get_mut()
                .write_all(b"{\"id\":0,\"method\":\"Browser.close\"}\0");
            for _ in 0..50 {
                if self.child.try_wait().is_ok_and(|status| status.is_some()) {
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.profile);
    }
}
