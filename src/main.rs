mod font;
mod serde_kitty;

use crate::font::Font;

struct Arguments {
    decrement: bool,
}

impl Arguments {
    fn parse_from_args() -> Self {
        let rev = std::env::args().nth(1).unwrap_or_default() == "-d";
        Arguments { decrement: rev }
    }
}

fn main() {
    let args = Arguments::parse_from_args();

    let config_dir = std::format!(
        "{}/.config",
        std::env::var("HOME").expect("$HOME env variable not set.")
    );

    let fonts_file_path = &std::format!("{}/fonts.json", config_dir);
    let fonts_file = std::fs::read_to_string(fonts_file_path)
        .expect(&std::format!("Could not open {}.", fonts_file_path));
    let fonts: Vec<Font> =
        serde_json::from_str(&fonts_file).expect("Config file not in correct font JSON format.");

    let config_file_path = &std::format!("{}/kitty/font.conf", config_dir);
    let config_file_contents = std::fs::read_to_string(config_file_path)
        .expect(&std::format!("Could not open {}.", config_file_path));
    let font_index: usize = config_file_contents
        .split_once("\n")
        .unwrap()
        .0
        .split_once(" ")
        .unwrap()
        .1
        .parse()
        .unwrap();

    let new_font_index = if args.decrement {
        (font_index - 1 + fonts.len()) % fonts.len()
    } else {
        (font_index + 1) % fonts.len()
    };

    let new_font = Font {
        index: Some(new_font_index),
        ..fonts[new_font_index]
    };

    let new_config_file_contents =
        serde_kitty::to_string(&new_font).expect("Error converting font info to kitty config.");

    std::fs::write(config_file_path, new_config_file_contents).unwrap();
}
