use super::*;
use crate::Attributes;

pub struct Rectangle {
    bounds: Rect,
    fill: Color,
}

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
}

impl ElementType for Rectangle {
    fn render_opening_tag(&self) -> String {
        let mut s = format!("<rect");

        let mut attr = Attributes::new();
        attr.add("x", &self.bounds.x);
        attr.add("y", &self.bounds.y);
        attr.add("width", &self.bounds.w);
        attr.add("height", &self.bounds.h);
        attr.add("fill", &self.fill.hex());

        s.push_str(&attr.render());
        s.push_str(" />");
        return s;
    }

    fn is_container(&self) -> bool {
        false
    }

    fn render_closing_tag(&self) -> String {
        let s = format!("</rect>");
        return s;
    }
}
