use crate::font::Font;

// Example font.conf:

/*
# 3
font_family FixedsysExcelsiorIIIb-L2
bold_font auto
italic_font auto
bold_italic_font auto
font_size 26
*/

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

pub fn from_str<'a>(s: &'a str) -> Result<Font<'a>, String> {
    let index: usize = s
        .split_once("\n")
        .ok_or("Format wrong.")?
        .0
        .split_once(" ")
        .ok_or("Format wrong.")?
        .1
        .parse()
        .unwrap();
    Ok(Font {
        index: Some(index),
        font_family: "None",
        bold_font: None,
        italic_font: None,
        bold_italic_font: None,
        font_size: 0.0,
    })
}
