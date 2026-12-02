use crate::font::Font;

pub fn to_string(value: &Font) -> Result<String, String> {
    Ok(std::format!(
        "# {}\n\
            font_family {}\n\
            bold_font {}\n\
            italic_font {}\n\
            bold_italic_font {}\n\
            font_size {}\n",
        value.index.unwrap(),
        value.font_family,
        value.bold_font.unwrap_or("auto"),
        value.italic_font.unwrap_or("auto"),
        value.bold_italic_font.unwrap_or("auto"),
        value.font_size,
    ))
}
