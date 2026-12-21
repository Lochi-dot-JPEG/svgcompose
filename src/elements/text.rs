use super::*;
use crate::render_text::{self, get_text_line_length, wrap_text};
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
}

impl ElementType for Text {
    fn render_opening_tag(&self) -> String {
        let mut s = format!("<text");

        let mut attr = Attributes::new();
        attr.add("x", &self.bounds.x);
        let line_height = self.font.size;
        attr.add("y", self.bounds.y + line_height);

        attr.add("width", &self.bounds.w);
        attr.add("height", &self.bounds.h);
        self.font.add_to_attributes(&mut attr);

        s.push_str(&attr.render());
        s.push('>');

        s.push_str(&self.text);
        s.push_str("</");
        s.push_str("text");
        s.push_str(">");

        // TODO line length stuff
        let f = ttf_parser::Face::from_slice(self.font.data, 0);

        if let Ok(face) = &f {
            let line_len = get_text_line_length(&self.text, face, &self.font.size);

            let slices = wrap_text(&self.text, &face, &self.font, &self.bounds.w.px);
            for s in slices
            // TODO generate a bunch of text elements
            {
                println!("{}", s);
            }

            // Debugging rect
            let add = format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"></rect>",
                self.bounds.x, self.bounds.y, line_len, 0.1,
            );
            s.push_str(&add);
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
