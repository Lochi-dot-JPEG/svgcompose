use super::ElementType;

/// Plain text to be put as a child of container elements
/// e.g. Adding the text inside text elements
pub struct PlainText {
    text: String,
}

pub fn escape_html(text: String) -> String {
    let mut encoded_text = text;
    encoded_text = encoded_text.replace("&", "&amp;");
    encoded_text = encoded_text.replace("<", "&lt;");
    encoded_text = encoded_text.replace(">", "&gt;");
    encoded_text
}

impl PlainText {
    pub fn new(text: String) -> PlainText {
        let encoded_text = escape_html(text);
        PlainText { text: encoded_text }
    }
}

impl ElementType for PlainText {
    fn is_container(&self) -> bool {
        false
    }
    fn render_opening_tag(&self) -> String {
        return self.text.clone();
    }
    fn render_closing_tag(&self) -> String {
        panic!("Should not render closing tag for PlainText");
    }
}
