use super::*;
use crate::render_text::{get_text_line_length, wrap_text};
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
    fn render_line_to_xml(&self, slice: &str, line_number: usize) -> String {
        let mut s = format!("<text");

        let mut attr = Attributes::new();
        attr.add("x", &self.bounds.x);
        let line_height = self.font.size;
        attr.add("y", self.bounds.y + line_height * (line_number + 1) as f32);
        self.font.add_to_attributes(&mut attr);

        s.push_str(&attr.render());
        s.push('>');

        let plaintext = PlainText::new(String::from(slice));
        s.push_str(&plaintext.render_opening_tag());
        s.push_str("</");
        s.push_str("text");
        s.push_str(">");
        s
    }
}

impl ElementType for Text {
    fn render_opening_tag(&self) -> String {
        let mut s = String::from("");

        let f = ttf_parser::Face::parse(self.font.data, 0);

        if let Ok(face) = &f {
            let slices = wrap_text(&self.text, &face, &self.font, &self.bounds.w.px);
            for i in 0..slices.len() {
                let slice = &slices[i];
                s.push_str(&self.render_line_to_xml(&slice, i));
            }
        }

        return s;
    }

    fn is_container(&self) -> bool {
        false
    }

    fn render_closing_tag(&self) -> String {
        panic!("Text should not render closing");
    }
}
