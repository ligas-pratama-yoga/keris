use crate::ast::{Attribute, Document, Element, Node};

use gtk4 as gtk;
use gtk::prelude::*;
use libadwaita as adw;
use adw::prelude::*;

#[derive(Debug)]
pub enum RenderError {
    MissingRoot(String),
    UnknownTag(String),
    UnknownAttr { tag: String, attr: String },
    InvalidAttrValue { tag: String, attr: String, value: String },
    MissingAttrValue { tag: String, attr: String },
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RenderError::MissingRoot(t) => write!(f, "Missing root element: {}", t),
            RenderError::UnknownTag(t) => write!(f, "Unknown tag: {}", t),
            RenderError::UnknownAttr { tag, attr } => {
                write!(f, "Unknown attribute '{}' on '{}'", attr, tag)
            }
            RenderError::InvalidAttrValue { tag, attr, value } => {
                write!(f, "Invalid value '{}' for '{}' on '{}'", value, attr, tag)
            }
            RenderError::MissingAttrValue { tag, attr } => {
                write!(f, "Missing value for '{}' on '{}'", attr, tag)
            }
        }
    }
}

impl std::error::Error for RenderError {}

// --- Typed value parsers ---

fn parse_align(raw: &str) -> Option<gtk::Align> {
    match raw {
        "fill" => Some(gtk::Align::Fill),
        "start" => Some(gtk::Align::Start),
        "end" => Some(gtk::Align::End),
        "center" => Some(gtk::Align::Center),
        _ => None,
    }
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

fn parse_i32(raw: &str) -> Option<i32> {
    raw.parse().ok()
}

// --- Attribute helpers ---

fn attr<'a>(elem: &'a Element, key: &str) -> Option<&'a str> {
    elem.attrs
        .iter()
        .find(|a| a.name == key)
        .and_then(|a| a.value.as_deref())
}

fn attr_req<'a>(elem: &'a Element, key: &str) -> Result<&'a str, RenderError> {
    let found = elem
        .attrs
        .iter()
        .find(|a| a.name == key)
        .ok_or_else(|| RenderError::MissingAttrValue {
            tag: elem.name.clone(),
            attr: key.to_string(),
        })?;
    found.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: key.to_string(),
    })
}

fn collect_text(nodes: &[Node]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            Node::Text(t) => out.push_str(t),
            Node::Element(el) => out.push_str(&collect_text(&el.children)),
            Node::Comment(_) => {}
        }
    }
    out
}

// --- Typed widget setters ---

type WidgetSetter = fn(&gtk::Widget, &Element, &Attribute) -> Result<(), RenderError>;

fn set_valign(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    let align = parse_align(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    widget.set_valign(align);
    Ok(())
}

fn set_halign(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    let align = parse_align(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    widget.set_halign(align);
    Ok(())
}

fn set_hexpand(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let raw = attr.value.as_deref().unwrap_or("true");
    let val = parse_bool(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    widget.set_hexpand(val);
    Ok(())
}

fn set_vexpand(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let raw = attr.value.as_deref().unwrap_or("true");
    let val = parse_bool(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    widget.set_vexpand(val);
    Ok(())
}

fn set_margin_top(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    let val = parse_i32(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    widget.set_margin_top(val);
    Ok(())
}

fn set_margin_bottom(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    let val = parse_i32(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    widget.set_margin_bottom(val);
    Ok(())
}

fn set_margin_start(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    let val = parse_i32(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    widget.set_margin_start(val);
    Ok(())
}

fn set_margin_end(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    let val = parse_i32(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    widget.set_margin_end(val);
    Ok(())
}

// GtkBox setters
fn set_box_orientation(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let bx = widget.downcast_ref::<gtk::Box>().ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: "not a box".into(),
    })?;
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    let orientation = match raw {
        "horizontal" => gtk::Orientation::Horizontal,
        _ => gtk::Orientation::Vertical,
    };
    bx.set_orientation(orientation);
    Ok(())
}

fn set_box_spacing(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let bx = widget.downcast_ref::<gtk::Box>().ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: "not a box".into(),
    })?;
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    let val = parse_i32(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    bx.set_spacing(val);
    Ok(())
}

// GtkLabel setters
fn set_label_text(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let label = widget.downcast_ref::<gtk::Label>().ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: "not a label".into(),
    })?;
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    label.set_label(raw);
    Ok(())
}

// GtkButton setters
fn set_button_label(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let button = widget.downcast_ref::<gtk::Button>().ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: "not a button".into(),
    })?;
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    button.set_label(raw);
    Ok(())
}

// GtkText setters
fn set_text_value(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let text = widget.downcast_ref::<gtk::Text>().ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: "not a text".into(),
    })?;
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    text.buffer().set_text(raw);
    Ok(())
}

fn set_text_placeholder(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let text = widget.downcast_ref::<gtk::Text>().ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: "not a text".into(),
    })?;
    let raw = attr.value.as_deref().ok_or_else(|| RenderError::MissingAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
    })?;
    text.set_placeholder_text(Some(raw));
    Ok(())
}

fn set_text_editable(widget: &gtk::Widget, elem: &Element, attr: &Attribute) -> Result<(), RenderError> {
    let text = widget.downcast_ref::<gtk::Text>().ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: "not a text".into(),
    })?;
    let raw = attr.value.as_deref().unwrap_or("true");
    let val = parse_bool(raw).ok_or_else(|| RenderError::InvalidAttrValue {
        tag: elem.name.clone(),
        attr: attr.name.clone(),
        value: raw.to_string(),
    })?;
    text.set_editable(val);
    Ok(())
}

// --- Registry ---

pub struct WidgetRegistry {
    common_props: std::collections::HashMap<&'static str, WidgetSetter>,
    tag_props: std::collections::HashMap<&'static str, std::collections::HashMap<&'static str, WidgetSetter>>,
}

impl WidgetRegistry {
    pub fn new() -> Self {
        use std::collections::HashMap;

        let mut common_props: HashMap<&'static str, WidgetSetter> = HashMap::new();
        common_props.insert("valign", set_valign);
        common_props.insert("halign", set_halign);
        common_props.insert("hexpand", set_hexpand);
        common_props.insert("vexpand", set_vexpand);
        common_props.insert("margin_top", set_margin_top);
        common_props.insert("margin_bottom", set_margin_bottom);
        common_props.insert("margin_start", set_margin_start);
        common_props.insert("margin_end", set_margin_end);

        let mut box_props: HashMap<&'static str, WidgetSetter> = HashMap::new();
        box_props.insert("orientation", set_box_orientation);
        box_props.insert("spacing", set_box_spacing);

        let mut label_props: HashMap<&'static str, WidgetSetter> = HashMap::new();
        label_props.insert("label", set_label_text);

        let mut button_props: HashMap<&'static str, WidgetSetter> = HashMap::new();
        button_props.insert("label", set_button_label);

        let mut text_props: HashMap<&'static str, WidgetSetter> = HashMap::new();
        text_props.insert("text", set_text_value);
        text_props.insert("placeholder", set_text_placeholder);
        text_props.insert("editable", set_text_editable);

        let mut tag_props: HashMap<&'static str, HashMap<&'static str, WidgetSetter>> = HashMap::new();
        tag_props.insert("GtkBox", box_props);
        tag_props.insert("GtkLabel", label_props);
        tag_props.insert("GtkButton", button_props);
        tag_props.insert("GtkText", text_props.clone());
        tag_props.insert("AdwText", text_props);

        Self {
            common_props,
            tag_props,
        }
    }

    fn apply_props(
        &self,
        widget: &gtk::Widget,
        elem: &Element,
        skip: &[&str],
    ) -> Result<(), RenderError> {
        for attr in &elem.attrs {
            if skip.contains(&attr.name.as_str()) {
                continue;
            }
            let setter = self
                .tag_props
                .get(elem.name.as_str())
                .and_then(|m| m.get(attr.name.as_str()))
                .or_else(|| self.common_props.get(attr.name.as_str()));
            match setter {
                Some(f) => f(widget, elem, attr)?,
                None => {
                    return Err(RenderError::UnknownAttr {
                        tag: elem.name.clone(),
                        attr: attr.name.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    // --- Rendering ---

    pub fn render_node(&self, node: &Node) -> Result<Option<gtk::Widget>, RenderError> {
        match node {
            Node::Comment(_) => Ok(None),
            Node::Text(text) => {
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    return Ok(None);
                }
                let entry = gtk::Text::new();
                entry.buffer().set_text(trimmed);
                entry.set_editable(false);
                Ok(Some(entry.upcast()))
            }
            Node::Element(elem) => self.render_element(elem).map(Some),
        }
    }

    pub fn render_element(&self, elem: &Element) -> Result<gtk::Widget, RenderError> {
        match elem.name.as_str() {
            "AdwApplicationWindow" | "AdwApplication" => {
                // Window creation is handled by build_window; here render children as a box.
                let bx = gtk::Box::new(gtk::Orientation::Vertical, 0);
                for child in &elem.children {
                    if let Some(w) = self.render_node(child)? {
                        bx.append(&w);
                    }
                }
                Ok(bx.upcast())
            }
            "GtkBox" => {
                let orientation = match attr(elem, "orientation") {
                    Some("horizontal") => gtk::Orientation::Horizontal,
                    _ => gtk::Orientation::Vertical,
                };
                let spacing: i32 = attr(elem, "spacing")
                    .and_then(parse_i32)
                    .unwrap_or(0);
                let bx = gtk::Box::new(orientation, spacing);
                let widget: gtk::Widget = bx.upcast();
                self.apply_props(&widget, elem, &["orientation", "spacing"])?;
                let bx = widget.downcast_ref::<gtk::Box>().unwrap();
                for child in &elem.children {
                    if let Some(w) = self.render_node(child)? {
                        bx.append(&w);
                    }
                }
                Ok(widget)
            }
            "AdwHeaderBar" => Ok(adw::HeaderBar::new().upcast()),
            "GtkLabel" => {
                let text = match attr(elem, "label") {
                    Some(v) => v.to_string(),
                    None => collect_text(&elem.children).trim().to_string(),
                };
                let label = gtk::Label::new(Some(text.as_str()));
                let widget: gtk::Widget = label.upcast();
                self.apply_props(&widget, elem, &["label"])?;
                Ok(widget)
            }
            "GtkButton" => {
                let label = attr(elem, "label").unwrap_or("");
                let button = gtk::Button::with_label(label);
                let widget: gtk::Widget = button.upcast();
                self.apply_props(&widget, elem, &["label"])?;
                Ok(widget)
            }
            "GtkText" | "AdwText" => {
                let entry = gtk::Text::new();
                let body = collect_text(&elem.children);
                if !body.trim().is_empty() {
                    entry.buffer().set_text(body.trim());
                }
                let widget: gtk::Widget = entry.upcast();
                self.apply_props(&widget, elem, &[])?;
                Ok(widget)
            }
            other => Err(RenderError::UnknownTag(other.to_string())),
        }
    }

    pub fn build_window(
        &self,
        app: &adw::Application,
        doc: &Document,
    ) -> Result<adw::ApplicationWindow, RenderError> {
        // Find the root element.
        let root = doc
            .nodes
            .iter()
            .find_map(|n| match n {
                Node::Element(el)
                    if el.name == "AdwApplication"
                        || el.name == "AdwApplicationWindow" =>
                {
                    Some(el)
                }
                _ => None,
            })
            .ok_or_else(|| RenderError::MissingRoot("AdwApplication or AdwApplicationWindow".into()))?;

        if root.name == "AdwApplicationWindow" {
            let title = attr(root, "title").unwrap_or("Keris App");
            let width: i32 = attr(root, "default_width")
                .and_then(parse_i32)
                .unwrap_or(640);
            let height: i32 = attr(root, "default_height")
                .and_then(parse_i32)
                .unwrap_or(400);

            let window = adw::ApplicationWindow::builder()
                .application(app)
                .title(title)
                .default_width(width)
                .default_height(height)
                .build();

            let mut children_widgets = Vec::new();
            for child in &root.children {
                if let Some(w) = self.render_node(child)? {
                    children_widgets.push(w);
                }
            }
            let content = if children_widgets.len() == 1 {
                children_widgets.remove(0)
            } else {
                let bx = gtk::Box::new(gtk::Orientation::Vertical, 0);
                for w in children_widgets {
                    bx.append(&w);
                }
                bx.upcast()
            };
            window.set_content(Some(&content));

            let widget: gtk::Widget = window.clone().upcast();
            self.apply_props(&widget, root, &["title", "default_width", "default_height"])?;
            Ok(window)
        } else {
            // AdwApplication style: container with margins.
            let title = attr(root, "title").unwrap_or("Keris App");
            let width: i32 = attr(root, "default_width")
                .and_then(parse_i32)
                .unwrap_or(640);
            let height: i32 = attr(root, "default_height")
                .and_then(parse_i32)
                .unwrap_or(400);

            let window = adw::ApplicationWindow::builder()
                .application(app)
                .title(title)
                .default_width(width)
                .default_height(height)
                .build();

            let container = gtk::Box::new(gtk::Orientation::Vertical, 12);
            container.set_margin_top(24);
            container.set_margin_bottom(24);
            container.set_margin_start(24);
            container.set_margin_end(24);

            for attr_item in &root.attrs {
                match attr_item.name.as_str() {
                    "title" | "default_width" | "default_height" => {}
                    "valign" => {
                        let raw = attr_item.value.as_deref().ok_or_else(|| {
                            RenderError::MissingAttrValue {
                                tag: root.name.clone(),
                                attr: attr_item.name.clone(),
                            }
                        })?;
                        let align = parse_align(raw).ok_or_else(|| {
                            RenderError::InvalidAttrValue {
                                tag: root.name.clone(),
                                attr: attr_item.name.clone(),
                                value: raw.to_string(),
                            }
                        })?;
                        container.set_valign(align);
                        container.set_vexpand(true);
                    }
                    other => {
                        // Allow common props via registry on the container.
                        let setter = self
                            .common_props
                            .get(other)
                            .copied();
                        if let Some(f) = setter {
                            let w: gtk::Widget = container.clone().upcast();
                            f(&w, root, attr_item)?;
                        } else {
                            return Err(RenderError::UnknownAttr {
                                tag: root.name.clone(),
                                attr: other.to_string(),
                            });
                        }
                    }
                }
            }

            for child in &root.children {
                if let Some(widget) = self.render_node(child)? {
                    container.append(&widget);
                }
            }

            window.set_content(Some(&container));
            Ok(window)
        }
    }
}
