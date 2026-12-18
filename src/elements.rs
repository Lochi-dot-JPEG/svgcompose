use crate::units::{Font, Rect};

mod plaintext;
mod root;
mod text;

pub use plaintext::PlainText;
pub use root::Root;
pub use text::Text;

pub trait ElementType {
    //fn get_name(&self) -> String;
    //fn set_container(&self, set: bool);
    fn render_opening_tag(&self) -> String;
    fn render_closing_tag(&self) -> String;
    fn is_container(&self) -> bool;
}

pub struct Element<'a> {
    pub element_type: Box<dyn ElementType + 'a>,
    children: Vec<Element<'a>>,
}

pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b }
    }
    pub fn hex(&self) -> String {
        return format!("#{:02x?}{:02x?}{:02x?}", self.r, self.g, self.b);
    }
}

impl<'a> Element<'a> {
    pub fn new<T: ElementType + 'a>(element_type: T) -> Element<'a> {
        Element {
            element_type: Box::new(element_type),
            children: Vec::new(),
        }
    }

    pub fn render_to_string(&self) -> String {
        let mut s = String::from("");
        s.push_str(&self.element_type.render_opening_tag());
        s.push_str(&self.render_children());
        s.push_str(&self.element_type.render_closing_tag());
        s
    }

    pub fn render_children(&self) -> String {
        let mut s = String::from("");
        for element in &self.children {
            let render = element.render_to_string();
            s.push('\n');
            s.push_str(&render);
        }
        if !self.children.is_empty() {
            s.push('\n');
        }
        s
    }

    /*pub fn new_plain_text(text: String) -> Element {
        Element {
            name: text,
            container: false,
            attributes: Attributes::new(),
            children: Vec::new(),
            plain_text: true,
        }
    }*/

    /*pub fn render_to_string(&mut self) -> String {
        let mut s = format!("<{}", self.name);
        for a in self.attributes.keys_sorted() {
            let item = self.attributes.get(&a);
            match item {
                Some(e) => {
                    s.push(' ');
                    s.push_str(&a);
                    s.push_str("=\"");
                    s.push_str(e);
                    s.push('"');
                }
                None => (),
            }
        }
        if !self.container {
            s.push_str("/>");
        } else {
            s.push('>');

            for element in &mut self.children {
                let render = element.render_to_string();
                s.push('\n');
                s.push_str(&render);
            }
            if !self.children.is_empty() {
                s.push('\n');
            }
            s.push_str("</");
            s.push_str(&self.name);
            s.push_str(">");
        }
        return s;
    }*/

    pub fn add_child(&mut self, child: Element<'a>) {
        if !self.element_type.is_container() {
            panic!("Can't add child without being a container")
        }
        self.children.push(child);
    }
}

pub struct Rectangle {
    bounds: Rect,
    fill: Color,
}
    /* TODO

impl Rectangle {
    pub fn new(bounds: Rect) -> Rectangle {
        Rectangle {
            bounds,
            fill: Color { r: 0, g: 0, b: 0 },
        }
    }
    pub fn fill(self, color: Color) -> Rectangle {
        Rectangle {
            fill: color,
            ..self
        }
    }
    pub fn to_element(&self) -> Element {
        let mut attr = Attributes::new();
        attr.add("x", &self.bounds.x);
        attr.add("y", &self.bounds.y);
        attr.add("width", &self.bounds.w);
        attr.add("height", &self.bounds.h);
        attr.add("fill", &self.fill.hex());
        Element::new();
    }*/
}

/* TODO
pub struct Group {}
pub struct Image {
    bounds: Rect,
    attributes: Attributes,
}
pub struct Circle {
    x: f32,
    y: f32,
    r: f32,
}


pub struct Line {
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}
*/
