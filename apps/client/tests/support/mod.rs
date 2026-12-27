//! Chrome DevTools Protocol over private pipes. No driver service or debugging port.
pub mod server;
pub mod site;
mod spotify;
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

pub struct Browser {
    child: Child,
    profile: PathBuf,
    pipe: BufReader<UnixStream>,
    id: u64,
    session: Value,
    pub site: site::Site,
    pub fixtures: spotify::Fixtures,
}

impl Browser {
    pub fn open() -> Self {
        Self::open_with_text(16)
    }

    /// Opens the site with another text size in the browser's own settings.
    pub fn open_with_text(pixels: u32) -> Self {
        let mut page = Self::start(pixels);
        page.visit("/");
        page.wait("document.querySelector('.login-card') !== null");
        page
    }

    /// Opens an empty page, so that a test can prepare the site first.
    pub fn start(pixels: u32) -> Self {
        Self::start_with(pixels, site::serve(site::WEBSITE))
    }

    pub fn start_with(pixels: u32, site: site::Site) -> Self {
        // Several devices can take part in one test.
        static NUMBER: AtomicUsize = AtomicUsize::new(0);
        let number = NUMBER.fetch_add(1, Ordering::SeqCst);
        let profile = format!("analytify-{}-{number}", std::process::id());
        let profile = std::env::temp_dir().join(profile);
        fs::create_dir(&profile).unwrap();
        let (pipe, chrome) = UnixStream::pair().unwrap();
        // The first start on a fresh computer loads Chrome from the disk, for several tests at once.
        pipe.set_read_timeout(Some(Duration::from_secs(90)))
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
            ])
            .arg(format!(
                "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE {}",
                site.host()
            ))
            .arg(format!("--blink-settings=defaultFontSize={pixels}"))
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
            site,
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
        let answers = Some(Duration::from_secs(15));
        page.pipe.get_ref().set_read_timeout(answers).unwrap();
        page
    }

    pub fn visit(&mut self, path: &str) {
        let url = format!("{}{path}", self.site.origin);
        self.call("Page.navigate", json!({ "url": url }));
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
        let answer = self.ask(method, params);
        answer.unwrap_or_else(|error| panic!("{method}: {error}"))
    }

    fn ask(&mut self, method: &str, params: Value) -> Result<Value, Value> {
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
                let error = reply["error"].take();
                return if error.is_null() {
                    Ok(reply["result"].take())
                } else {
                    Err(error)
                };
            }
        }
    }

    pub fn js(&mut self, expr: &str) -> Value {
        let answer = self.look(expr);
        answer.unwrap_or_else(|error| panic!("{expr}: {error}"))
    }

    fn look(&mut self, expr: &str) -> Result<Value, Value> {
        let mut result = self.ask(
            "Runtime.evaluate",
            json!({"expression":expr,"returnByValue":true,"awaitPromise":true}),
        )?;
        if !result["exceptionDetails"].is_null() {
            return Err(result["exceptionDetails"]["exception"]["description"].take());
        }
        Ok(result["result"]["value"].take())
    }

    pub fn wait(&mut self, expr: &str) {
        let start = Instant::now();
        loop {
            // Chrome drops a question when another page takes over, and right after that the new page
            // may still lack the element in question. It gets the question again.
            let answer = self.look(expr);
            if answer == Ok(Value::Bool(true)) {
                return;
            }
            assert!(
                start.elapsed() < Duration::from_secs(8),
                "did not reach {expr}: {answer:?}"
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
        // A dialog grows when it opens. A click on a button that still moves can miss it.
        self.wait(&format!(
            "(()=>{{for(let e={target};e;e=e.parentElement) if(e.getAnimations().length) return false; return true}})()"
        ));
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

    /// The device itself loses its connection. The page hears about it from the browser.
    pub fn offline(&mut self, offline: bool) {
        self.call(
            "Network.emulateNetworkConditions",
            json!({"offline":offline,"latency":0,"downloadThroughput":-1,"uploadThroughput":-1}),
        );
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":width,"height":height,"deviceScaleFactor":1,"mobile":false}),
        );
    }

    /// Compares the text with every pixel behind it, so gradients and see-through areas count too.
    pub fn contrast(&mut self, selector: &str) {
        self.js(&format!(
            "document.querySelector({selector:?}).scrollIntoView({{block:'center'}})"
        ));
        self.contrast_in_place(selector);
    }

    /// The same without scrolling, for bars that float over the page.
    pub fn contrast_in_place(&mut self, selector: &str) {
        self.settle();
        let probe = self.js(&format!(
            r#"(()=>{{
          const node=document.querySelector({selector:?});
          const range=document.createRange(); range.selectNodeContents(node);
          const box=range.getBoundingClientRect();
          const text=getComputedStyle(node).color;
          // A colour that changes slowly would still show the letters.
          node.style.setProperty('transition','none','important');
          node.style.setProperty('color','transparent','important');
          return {{text, clip:{{x:box.x+scrollX,y:box.y+scrollY,width:box.width,height:box.height,scale:1}}}};
        }})()"#
        ));
        let shot = self.call(
            "Page.captureScreenshot",
            json!({"format":"png","clip":probe["clip"]}),
        );
        let colors = self.call(
            "Runtime.evaluate",
            json!({"returnByValue":true,"awaitPromise":true,"expression":format!(r#"(async()=>{{
              for(const name of ['color','transition']) document.querySelector({selector:?}).style.removeProperty(name);
              const image=new Image(); image.src='data:image/png;base64,'+{};
              await image.decode();
              const canvas=new OffscreenCanvas(image.width,image.height).getContext('2d');
              canvas.fillStyle={}; canvas.fillRect(0,0,1,1);
              const text=[...canvas.getImageData(0,0,1,1).data].slice(0,3);
              canvas.drawImage(image,0,0);
              const data=canvas.getImageData(0,0,image.width,image.height).data;
              const behind=new Set();
              for(let i=0;i<data.length;i+=4) behind.add(data[i]+','+data[i+1]+','+data[i+2]);
              return [text,[...behind].map(c=>c.split(',').map(Number))];
            }})()"#, shot["data"], probe["text"])}),
        );
        let colors: ([f64; 3], Vec<[f64; 3]>) =
            serde_json::from_value(colors["result"]["value"].clone()).expect("colours");
        let luminance = |rgb: [f64; 3]| {
            let part = |value: f64| {
                let v = value / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * part(rgb[0]) + 0.7152 * part(rgb[1]) + 0.0722 * part(rgb[2])
        };
        let text = luminance(colors.0);
        let (ratio, behind) = colors
            .1
            .iter()
            .map(|c| {
                let b = luminance(*c);
                ((text.max(b) + 0.05) / (text.min(b) + 0.05), c)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("pixels behind the text");
        eprintln!("{selector} {ratio:.3}");
        assert!(
            ratio >= 7.0,
            "{selector}: {:?} on {behind:?} yields {ratio}:1",
            colors.0
        );
    }

    /// Waits for everything that moves only once, such as a page that fades in.
    pub fn settle(&mut self) {
        self.wait("document.getAnimations().every(a=>a.playState!=='running' || a.effect.getComputedTiming().iterations===Infinity)");
    }

    /// The colour shown at a point, which is an expression for `[x, y]` in the window.
    pub fn pixel(&mut self, point: &str) -> [f64; 3] {
        let at = self.js(&format!("(p=>[p[0]+scrollX,p[1]+scrollY])({point})"));
        let shot = self.call(
            "Page.captureScreenshot",
            json!({"format":"png","clip":{"x":at[0],"y":at[1],"width":1,"height":1,"scale":1}}),
        );
        let color = self.call(
            "Runtime.evaluate",
            json!({"returnByValue":true,"awaitPromise":true,"expression":format!(r#"(async()=>{{
              const image=new Image(); image.src='data:image/png;base64,'+{};
              await image.decode();
              const canvas=new OffscreenCanvas(1,1).getContext('2d');
              canvas.drawImage(image,0,0);
              return [...canvas.getImageData(0,0,1,1).data].slice(0,3);
            }})()"#, shot["data"])}),
        );
        serde_json::from_value(color["result"]["value"].clone()).expect("a colour")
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

/// The running test. A test in a module has colons in its name, and GitHub takes no such files.
fn name() -> String {
    let thread = thread::current();
    thread.name().unwrap_or("browser").replace("::", "-")
}

#[test]
fn a_failure_file_can_be_uploaded_for_a_test_in_a_module() {
    assert_eq!(
        name(),
        "support-a_failure_file_can_be_uploaded_for_a_test_in_a_module"
    );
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
