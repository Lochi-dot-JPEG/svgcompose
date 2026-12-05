use crate::Attributes;

#[derive(Debug, Copy, Clone)]
pub enum Measure {
    Px(f32), // Pixels
    Pc(f32), // Percentage
}

impl std::fmt::Display for Measure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Measure::Px(e) => write!(f, "{}", e),
            Measure::Pc(e) => write!(f, "{}%", e),
        }
    }
}

impl Measure {
    // Gives a length relative to a reference length, needed for percentages
    pub fn length_from_reference(&self, reference: f32) -> f32 {
        match &self {
            Self::Px(e) => e.clone(),
            Self::Pc(e) => e / 100. * reference,
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Rect {
    pub x: Measure,
    pub y: Measure,
    pub w: Measure,
    pub h: Measure,
}

impl Rect {
    pub fn new(x: Measure, y: Measure, w: Measure, h: Measure) -> Rect {
        Rect { x, y, w, h }
    }
}

pub struct Font<'a> {
    pub family: Option<&'a str>,
    pub size: Option<f32>,
    pub weight: Option<f32>,
    pub style: Option<&'a str>,
}

impl<'a> Font<'a> {
    pub fn add_to_attributes(&self, attributes: &mut Attributes) {
        if let Some(family) = &self.family {
            attributes.add("font-family", family);
        }
        if let Some(size) = &self.size {
            attributes.add("font-size", size);
        }
        if let Some(weight) = &self.weight {
            attributes.add("font-weight", weight);
        }
        if let Some(style) = &self.style {
            attributes.add("font-style", style);
        }
    }
}
