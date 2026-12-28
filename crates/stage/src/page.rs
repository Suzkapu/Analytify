use crate::{
    Node, Shelf,
    event::{Arrived, Broken, Click, Ended, Focused, Pressed, Seen, Typed, prepare},
    picture,
};
use analytify_core::Source;
use analytify_ui::{CopyArea, Language, Preferences, ToastArea, Ui, provide_ui};
use dioxus::{
    core::{ElementId, NoOpMutations, VirtualDom},
    history::{History, MemoryHistory},
    html::{
        PlatformEventData,
        input_data::{
            MouseButton,
            keyboard_types::{Key, Modifiers},
        },
    },
    prelude::*,
};
use std::{
    any::Any,
    cell::{Cell, RefCell},
    collections::HashSet,
    future::Future,
    pin::pin,
    rc::Rc,
    sync::Arc,
    task::{Context, Waker},
};

/// What stands on the stage, and what the test hears from it.
#[derive(Clone)]
struct Set {
    screen: fn() -> Element,
    shelf: Shelf,
    prefs: Preferences,
    notes: Rc<RefCell<Vec<String>>>,
    ui: Rc<Cell<Option<Ui>>>,
    place: Option<[f64; 4]>,
}

/// Tells the test that a screen reported something to whoever uses it.
pub fn note(text: impl Into<String>) {
    let set: Set = consume_context();
    set.notes.borrow_mut().push(text.into());
}

#[derive(Clone, PartialEq, Routable)]
enum Anywhere {
    #[route("/")]
    Start {},
    #[route("/:..path")]
    Screen { path: Vec<String> },
}

/// Pages lead elsewhere, so the screen needs addresses. All of them show the same screen.
#[component]
fn Screen(path: Vec<String>) -> Element {
    let _ = path;
    let screen = use_context::<Set>().screen;
    screen()
}

/// The first page of the app. A screen that leads there is gone afterwards.
#[component]
fn Start() -> Element {
    rsx! {}
}

fn theatre() -> Element {
    let set = use_context::<Set>();
    let ui = provide_ui(
        || set.prefs.clone(),
        || Language::En,
        || true,
        || Source::new(set.shelf.clone()),
    );
    set.ui.set(Some(ui));
    rsx! {
        Router::<Anywhere> {}
        CopyArea { onallow: move |(from, name)| note(format!("allow {from} {name}")) }
        ToastArea {}
    }
}

/// The addresses of a page as in a browser. The one of Dioxus never tells the page when somebody
/// else changes the address.
struct Addresses {
    visited: MemoryHistory,
    changed: RefCell<Arc<dyn Fn() + Send + Sync>>,
}

impl Addresses {
    fn starting(path: &str) -> Self {
        Self {
            visited: MemoryHistory::with_initial_path(path),
            changed: RefCell::new(Arc::new(|| {})),
        }
    }
}

impl History for Addresses {
    fn current_route(&self) -> String {
        self.visited.current_route()
    }
    fn can_go_back(&self) -> bool {
        self.visited.can_go_back()
    }
    fn go_back(&self) {
        self.visited.go_back();
    }
    fn can_go_forward(&self) -> bool {
        self.visited.can_go_forward()
    }
    fn go_forward(&self) {
        self.visited.go_forward();
    }
    fn push(&self, route: String) {
        self.visited.push(route);
    }
    fn replace(&self, path: String) {
        self.visited.replace(path);
    }
    fn updater(&self, callback: Arc<dyn Fn() + Send + Sync>) {
        self.changed.replace(callback);
    }
}

/// How a screen starts.
pub struct Stage {
    set: Set,
    path: String,
}

impl Stage {
    /// In English unless a test asks for something else. The screen may use hooks.
    pub fn new(screen: fn() -> Element, shelf: &Shelf) -> Self {
        Self {
            set: Set {
                screen,
                shelf: shelf.clone(),
                prefs: Preferences::default(),
                notes: Rc::default(),
                ui: Rc::default(),
                place: None,
            },
            path: "/here".into(),
        }
    }

    pub fn german(self) -> Self {
        self.prefers(|prefs| prefs.language = Some(Language::De))
    }

    pub fn prefers(mut self, change: impl FnOnce(&mut Preferences)) -> Self {
        change(&mut self.set.prefs);
        self
    }

    /// The window says that every element is here: left, top, width and height in pixels. Without
    /// this no element has a place.
    pub fn placed(mut self, place: [f64; 4]) -> Self {
        self.set.place = Some(place);
        self
    }

    pub fn open(self) -> Page {
        let dom = VirtualDom::new(theatre).with_root_context(self.set.clone());
        Page::open(dom, &self.path, self.set)
    }
}

/// Opens a whole app at an address. It brings everything itself, so the test has to say what the
/// device and the internet answer.
pub fn open_app(app: fn() -> Element, path: &str) -> Page {
    Page::open(
        VirtualDom::new(app),
        path,
        Stage::new(app, &Shelf::default()).set,
    )
}

/// An open screen. Whatever a person could not do on a real page fails the test, such as pressing a
/// button that is switched off or that is not there.
pub struct Page {
    dom: VirtualDom,
    history: Rc<Addresses>,
    set: Set,
    shown: Node,
    arrived: HashSet<ElementId>,
    focus: Rc<RefCell<String>>,
}

impl std::ops::Deref for Page {
    type Target = Node;
    fn deref(&self) -> &Node {
        &self.shown
    }
}

/// The name a screen reader says: the label if there is one, otherwise the text.
fn name(node: &Node) -> String {
    match node.get("aria-label") {
        "" => node.text(),
        label => label.to_string(),
    }
}

impl Page {
    fn open(mut dom: VirtualDom, path: &str, set: Set) -> Self {
        prepare();
        let history = Rc::new(Addresses::starting(path));
        dom.provide_root_context(history.clone() as Rc<dyn History>);
        dom.rebuild_in_place();
        let mut page = Self {
            dom,
            history,
            set,
            shown: Node::default(),
            arrived: HashSet::new(),
            focus: Rc::default(),
        };
        page.settle();
        page
    }

    /// Lets everything run that does not wait, then looks at the page again.
    pub fn settle(&mut self) {
        for _ in 0..1000 {
            let mut context = Context::from_waker(Waker::noop());
            if pin!(self.dom.wait_for_work()).poll(&mut context).is_ready() {
                self.dom.render_immediate(&mut NoOpMutations);
                continue;
            }
            self.shown = picture(&self.dom);
            if !self.greet() {
                return;
            }
        }
        panic!("the page never comes to rest");
    }

    /// Something happens outside the page that it may hear of.
    pub fn meanwhile(&mut self, happens: impl FnOnce()) {
        self.dom.in_runtime(happens);
        self.settle();
    }

    /// A browser reports elements that arrived. Says whether there was a new one.
    fn greet(&mut self) -> bool {
        let here: Vec<_> = self.shown.all("*");
        let here = here.iter().filter(|node| node.hears("onmounted"));
        let here: Vec<_> = here
            .filter_map(|node| Some((node.id?, node.get("id").to_string(), name(node))))
            .collect();
        let ids: HashSet<_> = here.iter().map(|(id, ..)| *id).collect();
        self.arrived.retain(|id| ids.contains(id));
        let mut news = false;
        for (element, id, name) in here {
            if self.arrived.insert(element) {
                news = true;
                let name = if id.is_empty() { name } else { id };
                let focus = self.focus.clone();
                let place = self.set.place;
                self.send(element, "mounted", Arrived { name, focus, place });
            }
        }
        news
    }

    /// Says whether the browser would still do what it does on its own, such as following a link.
    fn send(&self, to: ElementId, name: &str, data: impl Any) -> bool {
        let bubbles = name != "mounted";
        let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(data)));
        let event = Event::new(data, bubbles);
        self.dom.runtime().handle_event(name, event.clone(), to);
        event.default_action_enabled()
    }

    /// The one element with this name that hears the event.
    fn find(&self, selector: &str, wanted: &str, event: &str) -> &Node {
        let all = self.shown.all(selector);
        let hearing = all.into_iter().filter(|node| node.hears(event));
        let (found, others): (Vec<_>, Vec<_>) = hearing.partition(|node| name(node) == wanted);
        let others: Vec<_> = others.into_iter().map(name).collect();
        assert_eq!(
            found.len(),
            1,
            "{selector} “{wanted}”, others are {others:?}"
        );
        assert_ne!(found[0].get("disabled"), "true", "“{wanted}” is off");
        found[0]
    }

    /// Clicks the element with this name. Says whether the browser would then follow a link.
    fn click(&mut self, selector: &str, wanted: &str, click: Click) -> bool {
        let node = self.find(selector, wanted, "onclick");
        let is_link = !node.get("href").is_empty();
        let id = node.id.expect("an element that hears something");
        let follows = self.send(id, "click", click) && is_link;
        self.settle();
        follows
    }

    /// Presses the button or link with this name.
    pub fn press(&mut self, name: &str) {
        self.press_in("*", name);
    }

    /// The same, if the name appears more than once: `.dialog button`.
    pub fn press_in(&mut self, selector: &str, name: &str) {
        let inside = self.leads_inside(selector, name);
        let follows = self.click(selector, name, Click::PLAIN);
        assert!(!(follows && inside), "the browser would load the page anew");
    }

    fn leads_inside(&self, selector: &str, name: &str) -> bool {
        let node = self.find(selector, name, "onclick");
        node.get("href").starts_with('/')
    }

    /// Presses a link together with Control. The browser then opens it in a new tab, if the page
    /// lets it.
    pub fn press_with_control(&mut self, name: &str) {
        let keys = Modifiers::CONTROL;
        self.opens_a_tab(
            name,
            Click {
                keys,
                ..Click::PLAIN
            },
        );
    }

    /// Presses a link with the middle button of the mouse, which opens it in a new tab as well.
    pub fn press_with_the_wheel(&mut self, name: &str) {
        let button = MouseButton::Auxiliary;
        let click = Click {
            button,
            ..Click::PLAIN
        };
        self.opens_a_tab(name, click);
    }

    fn opens_a_tab(&mut self, name: &str, click: Click) {
        let follows = self.click("*", name, click);
        assert!(follows, "“{name}” opens no tab");
    }

    /// Something that nobody presses happens to the only element of this kind that hears it.
    fn happens(&mut self, selector: &str, event: &str, data: impl Any) {
        let id = self.hearing(selector, event).id;
        let id = id.expect("an element that hears something");
        self.send(id, event, data);
        self.settle();
    }

    fn hearing(&self, selector: &str, event: &str) -> &Node {
        let all = self.shown.all(selector).into_iter();
        let found: Vec<_> = all.filter(|n| n.hears(&format!("on{event}"))).collect();
        assert_eq!(found.len(), 1, "{selector} that hears {event}");
        found[0]
    }

    /// The animation with this name ends on the only element of this kind.
    pub fn animation_ends(&mut self, selector: &str, name: &str) {
        self.happens(selector, "animationend", Ended(name.into()));
    }

    /// The only element of this kind scrolls into view.
    pub fn comes_into_view(&mut self, selector: &str) {
        self.happens(selector, "visible", Seen(true));
    }

    pub fn leaves_the_view(&mut self, selector: &str) {
        self.happens(selector, "visible", Seen(false));
    }

    /// The picture can't be loaded.
    pub fn picture_breaks(&mut self, selector: &str) {
        self.happens(selector, "error", Broken);
    }

    /// Someone moves here with Tab. The page can send the focus on.
    pub fn tab_to(&mut self, selector: &str) {
        let here = name(self.hearing(selector, "focus"));
        self.focus.replace(here);
        self.happens(selector, "focus", Focused);
    }

    /// Presses a key while the only element of this kind has the focus.
    pub fn press_key(&mut self, selector: &str, key: Key) {
        self.happens(selector, "keydown", Pressed(key));
    }

    /// Presses one of several equal elements, counted from 0.
    pub fn press_nth(&mut self, selector: &str, index: usize) {
        let found = self.shown.all(selector);
        let count = found.len();
        let node = found.get(index);
        let node = node.unwrap_or_else(|| panic!("only {count} {selector}"));
        assert_ne!(node.get("disabled"), "true", "{selector} {index} is off");
        assert!(node.hears("onclick"), "{selector} {index} hears nothing");
        let id = node.id.expect("an element that hears something");
        self.send(id, "click", Click::PLAIN);
        self.settle();
    }

    /// Whether the button with this name is there and can be pressed.
    pub fn can_press(&self, wanted: &str) -> bool {
        let all = self.shown.all("button");
        let mut found = all.iter().filter(|node| name(node) == wanted);
        found.any(|node| node.get("disabled") != "true")
    }

    /// Types into a field. A field is found by its label, its `aria-label` or its `id`.
    pub fn fill(&mut self, field: &str, text: &str) {
        let (id, event) = {
            let node = self.field(field);
            let event = if node.hears("oninput") {
                "input"
            } else {
                "change"
            };
            (node.id.expect("a field that hears something"), event)
        };
        self.send(id, event, Typed(text.into()));
        self.settle();
    }

    /// The field itself, to read its value.
    pub fn field(&self, wanted: &str) -> &Node {
        let is_field = |node: &&Node| matches!(node.tag(), "input" | "textarea");
        let labelled = self.shown.all("label").into_iter();
        let labelled = labelled.filter(|label| label.text().starts_with(wanted));
        let labelled = labelled.flat_map(|label| label.all("*"));
        let named = self.shown.all("*").into_iter();
        let named = named.filter(|n| n.get("aria-label") == wanted || n.get("id") == wanted);
        let found: Vec<_> = labelled.chain(named).filter(is_field).collect();
        assert_eq!(found.len(), 1, "field “{wanted}” in {}", self.shown.text());
        found[0]
    }

    /// Chooses the entry with this text in a list where only one can be chosen.
    pub fn choose(&mut self, text: &str) {
        let id = {
            let entry = self.shown.all("label.one-of").into_iter();
            let entry: Vec<_> = entry.filter(|n| n.text().starts_with(text)).collect();
            assert_eq!(entry.len(), 1, "“{text}” in {}", self.shown.text());
            entry[0].one("input").id.expect("a choice")
        };
        self.send(id, "change", Typed(String::new()));
        self.settle();
    }

    /// Sends the form that the button with this name belongs to, as a browser does when it is pressed.
    pub fn submit(&mut self, button: &str) {
        let id = {
            let forms = self.shown.all("form").into_iter();
            let sends = |form: &&Node| {
                let buttons = form.all("button");
                let mut buttons = buttons.iter().filter(|b| name(b) == button);
                buttons.any(|b| b.get("type") == "submit" && b.get("disabled") != "true")
            };
            let forms: Vec<_> = forms.filter(sends).collect();
            assert_eq!(forms.len(), 1, "nothing to send with “{button}”");
            forms[0].id.expect("a form that hears something")
        };
        let reloads = self.send(id, "submit", Typed(String::new()));
        assert!(!reloads, "the browser would load the page anew");
        self.settle();
    }

    /// Presses Escape inside the open dialog.
    pub fn escape(&mut self) {
        let dialog = self.shown.one("section.layer").id;
        self.send(dialog.expect("a layer"), "keydown", Pressed(Key::Escape));
        self.settle();
    }

    /// The heading of the open dialog. Empty if none is open.
    pub fn dialog(&self) -> String {
        self.shown.texts(".dialog .layer-head h2").concat()
    }

    /// The short message at the bottom.
    pub fn message(&self) -> String {
        self.shown.texts(".toast .grow").concat()
    }

    /// `id` or name of the element that got the focus last.
    pub fn focused(&self) -> String {
        self.focus.borrow().clone()
    }

    /// Where the page is now.
    pub fn address(&self) -> String {
        self.history.current_route()
    }

    /// Whether there is an earlier page to go back to.
    pub fn can_go_back(&self) -> bool {
        self.history.can_go_back()
    }

    /// The person presses Back in the browser or on the phone. The page only hears of it afterwards.
    pub fn browser_back(&mut self) {
        assert!(self.can_go_back(), "nothing to go back to");
        self.history.go_back();
        self.moved();
    }

    /// The person returns to the page that they left with Back.
    pub fn browser_forward(&mut self) {
        assert!(self.history.can_go_forward(), "nothing to go forward to");
        self.history.go_forward();
        self.moved();
    }

    fn moved(&mut self) {
        let changed = self.history.changed.borrow().clone();
        self.meanwhile(|| changed());
    }

    /// What the screen reported with [`note`] since the last look.
    pub fn notes(&self) -> Vec<String> {
        self.set.notes.take()
    }

    /// What was chosen on a screen of a [`Stage`]. An app keeps it on the device.
    pub fn prefs(&self) -> Preferences {
        let ui = self.set.ui.get().expect("an open page");
        self.dom.in_runtime(|| ui.prefs.peek().clone())
    }
}
