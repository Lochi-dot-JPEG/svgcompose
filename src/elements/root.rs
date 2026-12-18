use super::*;
use crate::Attributes;

const OPENING_TAG_ATTRIBUTE: (&str, &str) = ("xmlns", "http://www.w3.org/2000/svg");

pub struct Root {
    width: u32,
    height: u32,
}

impl Root {
    pub fn new(width: u32, height: u32) -> Root {
        Root { width, height }
    }
}

impl ElementType for Root {
    fn render_opening_tag(&self) -> String {
        let mut s = format!("<svg ");

        let mut attr = Attributes::new();
        attr.add("width", &self.width);
        attr.add("height", &self.height);
        attr.add(OPENING_TAG_ATTRIBUTE.0, OPENING_TAG_ATTRIBUTE.1);
        s.push_str(&attr.render());
        s.push('>');
        return s;
    }

    fn is_container(&self) -> bool {
        true
    }

    fn render_closing_tag(&self) -> String {
        let s = format!("</svg>");
        return s;
    }
}
