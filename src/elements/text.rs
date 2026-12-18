use super::*;
use crate::{Attributes, Rect};

#[derive(Clone)]
pub struct Text {
    bounds: Rect,
    text: String,
    font: &'static Font<'static>,
}

impl Text {
    pub fn new(bounds: Rect, text: String, font: &'static Font) -> Text {
        Text { bounds, text, font }
    }

    pub fn to_element(&self) -> Element {
        let mut element = Element::new(self.clone());
        let plain_text = PlainText::new(self.text.clone());
        element.add_child(Element::new(plain_text));
        element
    }
}

impl ElementType for Text {
    fn render_opening_tag(&self) -> String {
        let mut s = format!("<text");

        let mut attr = Attributes::new();
        attr.add("x", &self.bounds.x);
        let line_height = self.font.size;
        match line_height {
            Some(h) => attr.add("y", self.bounds.y + h),
            None => attr.add("y", &self.bounds.y),
        }

        attr.add("width", &self.bounds.w);
        attr.add("height", &self.bounds.h);
        self.font.add_to_attributes(&mut attr);

        s.push_str(&attr.render());
        s.push('>');
        s.push_str(&self.text);
        s.push_str("</");
        s.push_str("text");
        s.push_str(">");
        return s;
    }

    fn is_container(&self) -> bool {
        false
    }

    fn render_closing_tag(&self) -> String {
        panic!("Text should not render closing");
    }
}
