use super::*;
use crate::{Attributes, escape_html};

pub struct Image {
    bounds: Rect,
    uri: String,
}

impl Image {
    pub fn new(bounds: Rect, uri: String) -> Image {
        let uri = escape_html(uri);
        Image { bounds, uri }
    }
}

impl ElementType for Image {
    fn render_opening_tag(&self) -> String {
        let mut s = format!("<image");

        let mut attr = Attributes::new();
        attr.add("x", &self.bounds.x);
        attr.add("y", &self.bounds.y);
        attr.add("width", &self.bounds.w);
        attr.add("height", &self.bounds.h);
        attr.add("href", &self.uri);

        s.push_str(&attr.render());
        s.push_str(" />");
        return s;
    }

    fn is_container(&self) -> bool {
        false
    }

    fn render_closing_tag(&self) -> String {
        let s = format!("</image>");
        return s;
    }
}
