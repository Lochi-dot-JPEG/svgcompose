use std::ops::Add;

use crate::Attributes;

/*pub enum Measure {
    Px(f32), // Pixels
    Pc(f32), // Percentage
}*/

#[derive(Debug, Copy, Clone)]
pub struct Measure {
    pub px: f32,
}

impl std::fmt::Display for Measure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.px);
        return Ok(());
    }
}

impl Add for Measure {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        return Measure {
            px: self.px + rhs.px,
        };
    }
}

impl Add<f32> for Measure {
    type Output = Measure;

    fn add(self, other: f32) -> Self::Output {
        Measure {
            px: other + self.px,
        }
    }
}

impl Measure {
    pub fn px(px: f32) -> Measure {
        Measure { px }
    }
    // Gives a length relative to a reference length, needed for percentages
    /*pub fn length_from_reference(&self, reference: f32) -> f32 {
        match &self {
            Self::Px(e) => e.clone(),
            Self::Pc(e) => e / 100. * reference,
        }
    }*/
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
    pub data: Option<&'a [u8]>,
    pub family: Option<&'a str>,
    pub size: Option<f32>,
    pub weight: Option<&'a str>,
    pub style: Option<&'a str>,
}

impl<'a> Font<'a> {
    pub fn new(
        data: &'a [u8],
        family: &'a str,
        size: f32,
        weight: Option<&'a str>,
        style: Option<&'a str>,
    ) -> Font<'a> {
        Font {
            data: Some(data),
            family: Some(family),
            size: Some(size),
            weight: weight,
            style: style,
        }
    }

    pub fn empty() -> Font<'a> {
        Font {
            data: None,
            family: None,
            size: None,
            weight: None,
            style: None,
        }
    }
    pub fn add_to_attributes(&self, attributes: &mut Attributes) {
        if let Some(size) = &self.size {
            attributes.add("font-size", size);
        }
        if let Some(family) = &self.family {
            attributes.add("font-family", family);
        }
        if let Some(weight) = &self.weight {
            attributes.add("font-weight", weight);
        }
        if let Some(style) = &self.style {
            attributes.add("font-style", style);
        }
    }
}
