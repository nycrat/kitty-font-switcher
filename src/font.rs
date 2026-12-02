#[derive(serde::Deserialize, Debug)]
pub struct Font<'a> {
    pub index: Option<usize>,
    pub font_family: &'a str,
    pub bold_font: Option<&'a str>,
    pub italic_font: Option<&'a str>,
    pub bold_italic_font: Option<&'a str>,
    pub font_size: f32,
}
