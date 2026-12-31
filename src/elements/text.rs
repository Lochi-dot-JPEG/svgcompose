use super::*;
use crate::render_text::wrap_text;
use crate::{Attributes, Rect};

#[derive(Clone)]
pub struct Text {
    bounds: Rect,
    text: String,
    font: &'static Font<'static>,
    wrapped: bool,
}

impl Text {
    pub fn new(bounds: Rect, text: String, font: &'static Font) -> Text {
        Text {
            bounds,
            text,
            font,
            wrapped: true,
        }
    }
    pub fn wrapped(&mut self, wrap: bool) {
        self.wrapped = wrap;
    }
    fn render_line_to_xml(&self, slice: &str, line_number: usize) -> String {
        let mut s = format!("<text");

        let mut attr = Attributes::new();
        attr.add("x", &self.bounds.x);
        if self.wrapped {
            let line_height = self.font.size.expect("Wrapped font must provide a size");
            attr.add("y", self.bounds.y + line_height * (line_number + 1) as f32);
        } else {
            attr.add("y", self.bounds.y);
        }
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

        if self.wrapped {
            let f = ttf_parser::Face::parse(
                self.font.data.expect("Font should have data if wrapped"),
                0,
            );
            if let Ok(face) = &f {
                let slices = wrap_text(&self.text, &face, &self.font, &self.bounds.w.px);
                for i in 0..slices.len() {
                    let slice = &slices[i];
                    s.push_str(&self.render_line_to_xml(&slice, i));
                }
            }
        } else {
            s.push_str(&self.render_line_to_xml(&self.text, 0));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Measure;

    #[test]
    fn unstyled_non_wrapping_text() {
        const FONT: Font = Font {
            data: None,
            family: None,
            size: None,
            style: None,
            weight: None,
        };
        let bounds = Rect::new(
            Measure::px(20.),
            Measure::px(35.),
            Measure::px(30.),
            Measure::px(40.),
        );

        let mut text = Text::new(bounds, String::from("Tester"), &FONT);
        text.wrapped(false);
        let render = Element::new(text).render_to_string();
        assert_eq!(r#"<text x="20" y="35">Tester</text>"#, &render);
    }

    #[test]
    fn generic_text() {
        let font = Box::new(Font::empty());
        let static_ref: &'static mut Font = Box::leak(font);

        let bounds = Rect::new(
            Measure::px(20.),
            Measure::px(35.),
            Measure::px(0.),
            Measure::px(0.),
        );

        let mut text = Text::new(bounds, String::from("My"), static_ref);
        text.wrapped(false);
        let render = Element::new(text).render_to_string();
        assert_eq!(r#"<text x="20" y="35">My</text>"#, &render);
    }

    #[test]
    fn wrapped_text() {
        const TEST_FONT_DATA: &[u8; 17272] = include_bytes!("../assets/PixelOperator.ttf");
        let font = Box::new(Font::new(TEST_FONT_DATA, "Pixel Operator", 16., None, None));
        let static_ref: &'static mut Font = Box::leak(font);

        let bounds = Rect::new(
            Measure::px(10.),
            Measure::px(20.),
            Measure::px(500.),
            Measure::px(40.),
        );

        let text = Text::new(
            bounds,
            String::from(
                "This text should wrap. This text should wrap. This text should wrap. This text should wrap. This text should wrap.",
            ),
            static_ref,
        );
        let render = Element::new(text).render_to_string();
        assert_eq!(
            r#"<text font-family="Pixel Operator" font-size="16" x="10" y="36">This text should wrap. This text should wrap. This text should wrap. This text</text><text font-family="Pixel Operator" font-size="16" x="10" y="52"> should wrap. This text should wrap.</text>"#,
            &render
        );
    }
}
