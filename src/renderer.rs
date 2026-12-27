use crate::ast::{Document, Element, Node};

use gtk4 as gtk;
use gtk::prelude::*;
use libadwaita as adw;
use adw::prelude::*;

/// Render a whole document. Returns the first top-level widget, or an empty box.
pub fn render_document(doc: &Document, app: Option<&adw::Application>) -> gtk::Widget {
    for node in &doc.nodes {
        if let Some(w) = render_node(node, app) {
            return w;
        }
    }
    gtk::Box::new(gtk::Orientation::Vertical, 0).upcast()
}

pub fn render_node(node: &Node, app: Option<&adw::Application>) -> Option<gtk::Widget> {
    match node {
        Node::Element(el) => Some(render_element(el, app)),
        Node::Text(text) => {
            let t = text.trim();
            if t.is_empty() {
                None
            } else {
                Some(gtk::Label::new(Some(t)).upcast())
            }
        }
        Node::Comment(_) => None,
    }
}

fn render_element(el: &Element, app: Option<&adw::Application>) -> gtk::Widget {
    match el.name.as_str() {
        "AdwApplicationWindow" => {
            let window = if let Some(app) = app {
                adw::ApplicationWindow::builder()
                    .application(app)
                    .build()
            } else {
                adw::ApplicationWindow::builder().build()
            };
            if let Some(title) = attr(el, "title") {
                window.set_title(Some(title.as_str()));
            }
            if let Some(child) = first_child_widget(el, app) {
                window.set_content(Some(&child));
            }
            window.upcast()
        }
        "GtkBox" => {
            let orientation = match attr(el, "orientation").as_deref() {
                Some("horizontal") => gtk::Orientation::Horizontal,
                _ => gtk::Orientation::Vertical,
            };
            let spacing: i32 = attr(el, "spacing")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            let bx = gtk::Box::new(orientation, spacing);
            for child in &el.children {
                if let Some(w) = render_node(child, app) {
                    bx.append(&w);
                }
            }
            bx.upcast()
        }
        "AdwHeaderBar" => adw::HeaderBar::new().upcast(),
        "GtkLabel" => {
            let label = attr(el, "label").unwrap_or_default();
            let text = if label.is_empty() {
                collect_text(el)
            } else {
                label
            };
            gtk::Label::new(Some(text.as_str())).upcast()
        }
        "GtkButton" => {
            let label = attr(el, "label").unwrap_or_default();
            gtk::Button::with_label(label.as_str()).upcast()
        }
        _ => {
            // Unknown tag: render children inside a box so layout still works.
            let bx = gtk::Box::new(gtk::Orientation::Vertical, 0);
            for child in &el.children {
                if let Some(w) = render_node(child, app) {
                    bx.append(&w);
                }
            }
            bx.upcast()
        }
    }
}

fn attr(el: &Element, name: &str) -> Option<String> {
    el.attrs
        .iter()
        .find(|a| a.name == name)
        .and_then(|a| a.value.clone())
}

fn first_child_widget(el: &Element, app: Option<&adw::Application>) -> Option<gtk::Widget> {
    for child in &el.children {
        if let Some(w) = render_node(child, app) {
            return Some(w);
        }
    }
    None
}

fn collect_text(el: &Element) -> String {
    let mut out = String::new();
    for child in &el.children {
        if let Node::Text(t) = child {
            out.push_str(t.trim());
            out.push(' ');
        }
    }
    out.trim().to_string()
}
