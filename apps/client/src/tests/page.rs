//! Opens a page of the real app without a browser and hands back what it shows.

use crate::app::App;
use analytify_platform::{Store, write};
use analytify_ui::{Language, Preferences};
use dioxus::{
    core::{AttributeValue, DynamicNode, NoOpMutations, TemplateAttribute, TemplateNode, VNode},
    history::{History, MemoryHistory},
    prelude::*,
};
use std::{
    future::Future,
    pin::pin,
    rc::Rc,
    task::{Context, Waker},
};

/// One element with its text and children, as a browser would receive it.
#[derive(Default, Debug)]
pub struct Node {
    tag: String,
    attributes: Vec<(String, String)>,
    text: String,
    children: Vec<Node>,
    /// The events it reports, such as `onclick`.
    events: Vec<String>,
}

/// Opens a page in German with sample data.
pub fn open(path: &str) -> Node {
    open_with(path, |_| {})
}

pub fn open_with(path: &str, change: impl FnOnce(&mut Preferences)) -> Node {
    let _ = write(Store::Tab, "sample", "1");
    render(path, change)
}

/// Opens a page before anyone signed in.
pub fn open_signed_out(path: &str) -> Node {
    render(path, |_| {})
}

fn render(path: &str, change: impl FnOnce(&mut Preferences)) -> Node {
    let mut prefs = Preferences {
        language: Some(Language::De),
        ..Default::default()
    };
    change(&mut prefs);
    let _ = write(Store::Device, "preferences", &prefs.to_text());
    draw(App, path)
}

/// Draws one part of the app on its own.
pub fn draw_part(part: fn() -> Element) -> Node {
    draw(part, "/")
}

pub fn draw(root: fn() -> Element, path: &str) -> Node {
    let mut dom = VirtualDom::new(root);
    let history: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path(path));
    dom.provide_root_context(history);
    dom.rebuild_in_place();
    // The sample answers at once, so the page is finished when nothing is left to do.
    let mut context = Context::from_waker(Waker::noop());
    while pin!(dom.wait_for_work()).poll(&mut context).is_ready() {
        dom.render_immediate(&mut NoOpMutations);
    }
    let mut page = Node::default();
    read(&dom, dom.base_scope().root_node(), &mut page);
    page
}

fn read(dom: &VirtualDom, node: &VNode, into: &mut Node) {
    for root in node.template.roots {
        read_template(dom, node, root, into);
    }
}

fn read_template(dom: &VirtualDom, node: &VNode, part: &TemplateNode, into: &mut Node) {
    match part {
        TemplateNode::Text { text } => into.push_text(text),
        TemplateNode::Element {
            tag,
            attrs,
            children,
            ..
        } => {
            let mut element = Node {
                tag: tag.to_string(),
                ..Default::default()
            };
            for attribute in *attrs {
                match attribute {
                    TemplateAttribute::Static { name, value, .. } => {
                        element.set(name, value.to_string());
                    }
                    TemplateAttribute::Dynamic { id } => {
                        for attribute in &*node.dynamic_attrs[*id] {
                            let value = match &attribute.value {
                                AttributeValue::Text(text) => text.clone(),
                                AttributeValue::Float(number) => number.to_string(),
                                AttributeValue::Int(number) => number.to_string(),
                                AttributeValue::Bool(on) => on.to_string(),
                                AttributeValue::Listener(_) => {
                                    element.events.push(attribute.name.to_string());
                                    continue;
                                }
                                _ => continue,
                            };
                            element.set(attribute.name, value);
                        }
                    }
                }
            }
            for child in *children {
                read_template(dom, node, child, &mut element);
            }
            into.children.push(element);
        }
        TemplateNode::Dynamic { id } => match &node.dynamic_nodes[*id] {
            DynamicNode::Text(text) => into.push_text(&text.value),
            DynamicNode::Fragment(nodes) => nodes.iter().for_each(|n| read(dom, n, into)),
            DynamicNode::Component(component) => {
                if let Some(scope) = component.mounted_scope(*id, node, dom) {
                    read(dom, scope.root_node(), into);
                }
            }
            DynamicNode::Placeholder(_) => {}
        },
    }
}

impl Node {
    fn push_text(&mut self, text: &str) {
        self.children.push(Node {
            text: text.into(),
            ..Default::default()
        });
    }

    /// Several classes on one element add up, everything else is replaced.
    fn set(&mut self, name: &str, value: String) {
        match self.attributes.iter_mut().find(|(n, _)| n == name) {
            Some((_, old)) if name == "class" => *old = format!("{old} {value}"),
            Some((_, old)) => *old = value,
            None => self.attributes.push((name.into(), value)),
        }
    }

    pub fn get(&self, name: &str) -> &str {
        let found = self.attributes.iter().find(|(n, _)| n == name);
        found.map_or("", |(_, value)| value)
    }

    /// How many of these elements report an event.
    pub fn listeners(&self, selector: &str, event: &str) -> usize {
        let reports = |node: &&&Node| node.events.iter().any(|e| e == event);
        self.all(selector).iter().filter(reports).count()
    }

    /// The visible text with single spaces.
    pub fn text(&self) -> String {
        let mut out = String::new();
        self.collect_text(&mut out);
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn collect_text(&self, out: &mut String) {
        out.push_str(&self.text);
        // Neighbouring elements are read as separate words.
        let gap = if self.tag.is_empty() { "" } else { " " };
        out.push_str(gap);
        self.children.iter().for_each(|c| c.collect_text(out));
        out.push_str(gap);
    }

    /// Finds elements by tag and classes, such as `button.primary`. A space means anywhere inside,
    /// and `*` is any element.
    pub fn all(&self, selector: &str) -> Vec<&Node> {
        let mut found = vec![self];
        for step in selector.split(' ') {
            let mut next: Vec<&Node> = Vec::new();
            for node in found {
                node.inside(step, &mut next);
            }
            found = next;
        }
        found
    }

    fn inside<'a>(&'a self, step: &str, found: &mut Vec<&'a Node>) {
        for child in &self.children {
            if child.is(step) && !found.iter().any(|f| std::ptr::eq(*f, child)) {
                found.push(child);
            }
            child.inside(step, found);
        }
    }

    fn is(&self, step: &str) -> bool {
        let mut parts = step.split('.');
        let tag = parts.next().unwrap_or_default();
        let classes: Vec<_> = self.get("class").split(' ').collect();
        !self.tag.is_empty()
            && (tag.is_empty() || tag == "*" || self.tag == tag)
            && parts.all(|class| classes.contains(&class))
    }

    /// The only match. Fails the test if there is none or more than one.
    pub fn one(&self, selector: &str) -> &Node {
        let found = self.all(selector);
        assert_eq!(found.len(), 1, "{selector} in {}", self.text());
        found[0]
    }

    pub fn texts(&self, selector: &str) -> Vec<String> {
        self.all(selector).iter().map(|n| n.text()).collect()
    }

    /// The place of an element in reading order.
    pub fn place(&self, selector: &str) -> usize {
        let target = self.all(selector);
        let target = target.first().unwrap_or_else(|| panic!("no {selector}"));
        let mut order = Vec::new();
        self.flatten(&mut order);
        order
            .iter()
            .position(|n| std::ptr::eq(*n, *target))
            .unwrap_or_default()
    }

    fn flatten<'a>(&'a self, order: &mut Vec<&'a Node>) {
        for child in &self.children {
            order.push(child);
            child.flatten(order);
        }
    }
}
