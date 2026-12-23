use itertools::Itertools;
use std::collections::{HashMap, hash_map::Keys};

pub mod elements;
mod render_text;
pub mod units;
pub use elements::plaintext::escape_html;
use elements::*;

pub use units::{Measure, Rect};

pub struct Attributes {
    attributes: HashMap<String, String>,
}

impl Attributes {
    pub fn new() -> Attributes {
        Attributes {
            attributes: HashMap::new(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&String> {
        return self.attributes.get(name);
    }
    pub fn keys<'a>(&'a self) -> Keys<'a, String, String> {
        return self.attributes.keys();
    }
    pub fn keys_sorted<'a>(&self) -> Vec<&String> {
        let keys: Vec<&String> = self.attributes.keys().sorted_unstable().collect();
        return keys;
    }
    pub fn add(&mut self, name: &str, value: impl std::fmt::Display) {
        self.attributes
            .insert(String::from(name), format!("{value}"));
    }

    fn render(&self) -> String {
        let mut s = String::from("");
        for a in &self.keys_sorted() {
            let item = &self.get(&a);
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
        return s;
    }
}

pub struct File<'a> {
    root: Element<'a>,
}

impl<'a> File<'a> {
    pub fn new(width: u32, height: u32) -> File<'a> {
        let root = Root::new(width, height);
        let root = Element::new(root);
        File { root }
    }

    pub fn append_element(&mut self, e: Element<'a>) {
        self.root.add_child(e);
    }

    pub fn render(&mut self) -> String {
        return self.root.render_to_string();
    }
}

#[cfg(test)]
mod tests {
    /*
    use super::*;

    #[test]
    fn correct_root_name() {
        let result = File::new();
        assert_eq!(result.root.name, "svg");
    }

    #[test]
    fn correct_root_values() {
        let mut file = File::new();
        let root_attribute = file.root.attributes.get(OPENING_TAG_ATTRIBUTE.0);
        assert_eq!(root_attribute.unwrap(), OPENING_TAG_ATTRIBUTE.1);
    }

    #[test]
    fn setting_root_size() {
        let mut result = File::new();
        result.width(100);
        result.height(600);
        assert!(
            result.root.attributes.get("width").unwrap() == "100"
                && result.root.attributes.get("height").unwrap() == "600"
        );
    }

    #[test]
    fn render_minimal() {
        let mut result = File::new();
        result.width(100);
        result.height(600);

        const MINIMAL_RENDER: &str =
            r#"<svg height="600" width="100" xmlns="http://www.w3.org/2000/svg"></svg>"#;
        assert_eq!(result.render(), MINIMAL_RENDER);
    }TODO */

    /* TODO add back without percentages
    #[test]
    fn render_rectangle() {
        let mut file = File::new();
        let w = 100;
        let h = 600;
        file.width(w);
        file.height(600);
        let rect = Rect::new(
            Measure::px(1.),
            Measure::px(2.),
            Measure::pc(3.),
            Measure::pc(4.),
        );
        let rectangle = Rectangle::new(rect).fill(Color {
            r: 255,
            g: 0,
            b: 128,
        });
        file.append_element(rectangle.to_element());

        const MINIMAL_RENDER: &str = r##"<svg height="600" width="100" xmlns="http://www.w3.org/2000/svg">
<rect fill="#ff0080" height="4%" width="3%" x="1" y="2"/>
</svg>"##;
        assert_eq!(file.render(), MINIMAL_RENDER);
    }

    #[test]
    #[should_panic]
    fn add_child_to_without_container_tag() {
        let mut file = File::new();
        file.width(100);
        file.height(100);
        //let rect = Rect::new(Px(1.), Px(2.), Pc(3.), Pc(4.));
        let rectangle = Rectangle::new(rect);
        //let rect2 = Rect::new(Px(1.), Px(2.), Pc(3.), Pc(4.));
        let rectangle2 = Rectangle::new(rect2);
        rectangle.to_element().add_child(rectangle2.to_element());
    }
    */
}
