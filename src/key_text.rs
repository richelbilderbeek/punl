//! Text in which keys are shown as images of keys, instead of words.
//!
//! In a text, a key is written between square brackets, such as
//! 'Press \[Enter\] to start'. The key is then shown as an image of that key:
//! the outline of a key, with on it an arrow, a symbol or a short label.

use crate::svg::{OutlinedText, TEXT_COLOR, outlined_text_image, svg_to_image};
use bevy::ecs::spawn::SpawnIter;
use bevy::prelude::*;

/// A part of a line of text: words, or a key
#[derive(Component, Debug, Clone, PartialEq)]
pub enum Part {
    Text(String),
    Key(KeyCode),
}

/// The keys that can be written in a text, by their names between square brackets
const NAMED_KEYS: [(&str, KeyCode); 13] = [
    ("ArrowLeft", KeyCode::ArrowLeft),
    ("ArrowRight", KeyCode::ArrowRight),
    ("ArrowUp", KeyCode::ArrowUp),
    ("ArrowDown", KeyCode::ArrowDown),
    ("Space", KeyCode::Space),
    ("ShiftLeft", KeyCode::ShiftLeft),
    ("Enter", KeyCode::Enter),
    ("Escape", KeyCode::Escape),
    ("F1", KeyCode::F1),
    ("F2", KeyCode::F2),
    ("F3", KeyCode::F3),
    ("F4", KeyCode::F4),
    ("Tab", KeyCode::Tab),
];

/// The key with a name, as written between square brackets
#[must_use]
pub fn named_key(name: &str) -> Option<KeyCode> {
    NAMED_KEYS
        .iter()
        .find(|(key_name, _)| *key_name == name)
        .map(|&(_, key)| key)
}

/// The lines of a text, each split into words and keys.
/// A name between square brackets that is not a key stays as text
#[must_use]
pub fn parse(text: &str) -> Vec<Vec<Part>> {
    text.lines()
        .map(|line| {
            let mut parts = Vec::new();
            let mut rest = line;
            while let Some(start) = rest.find('[') {
                let Some(length) = rest[start..].find(']') else {
                    break;
                };
                let name = &rest[start + 1..start + length];
                let Some(key) = named_key(name) else {
                    parts.push(Part::Text(rest[..=start + length].to_string()));
                    rest = &rest[start + length + 1..];
                    continue;
                };
                parts.push(Part::Text(rest[..start].to_string()));
                parts.push(Part::Key(key));
                rest = &rest[start + length + 1..];
            }
            parts.push(Part::Text(rest.to_string()));
            merge_texts(parts)
        })
        .collect()
}

/// Join texts that follow each other, and leave out empty texts
fn merge_texts(parts: Vec<Part>) -> Vec<Part> {
    let mut merged: Vec<Part> = Vec::new();
    for part in parts {
        match (merged.last_mut(), part) {
            (_, Part::Text(text)) if text.trim().is_empty() => {}
            (Some(Part::Text(previous)), Part::Text(text)) => previous.push_str(&text),
            (_, part) => merged.push(part),
        }
    }
    merged
}

/// What is shown on a key: a symbol drawn as SVG path data, or a short label
enum Cap {
    Symbol(&'static str),
    Label(String),
}

/// What is on a key. Symbols are drawn in a 10 by 10 square
fn cap(key: KeyCode) -> Cap {
    match key {
        KeyCode::ArrowLeft => Cap::Symbol("M9 5 L1 5 M4.5 1.5 L1 5 L4.5 8.5"),
        KeyCode::ArrowRight => Cap::Symbol("M1 5 L9 5 M5.5 1.5 L9 5 L5.5 8.5"),
        KeyCode::ArrowUp => Cap::Symbol("M5 9 L5 1 M1.5 4.5 L5 1 L8.5 4.5"),
        KeyCode::ArrowDown => Cap::Symbol("M5 1 L5 9 M1.5 5.5 L5 9 L8.5 5.5"),
        KeyCode::ShiftLeft | KeyCode::ShiftRight => {
            Cap::Symbol("M5 1 L9.5 5.5 L7 5.5 L7 9 L3 9 L3 5.5 L0.5 5.5 Z")
        }
        KeyCode::Enter | KeyCode::NumpadEnter => Cap::Symbol("M9 1 L9 6 L3 6 M4.5 4 L2 6 L4.5 8"),
        KeyCode::Space => Cap::Symbol("M1 5 L1 8 L9 8 L9 5"),
        KeyCode::Escape => Cap::Label("Esc".to_string()),
        _ => Cap::Label(crate::controls::key_name(key)),
    }
}

/// The SVG document of the image of a key, as tall as the font size:
/// the outline of a key, with on it what is on that key
#[must_use]
pub fn key_svg(key: KeyCode, font_size: f32) -> String {
    let height = font_size * 1.2;
    let (width, inside) = match cap(key) {
        Cap::Symbol(path) => {
            // A space bar is wide, other keys are square
            let width = if key == KeyCode::Space {
                3.0 * height
            } else {
                height
            };
            let scale = height * 0.6 / 10.0;
            let x = (width - 10.0 * scale) / 2.0;
            let y = height * 0.2;
            let stretch = if key == KeyCode::Space { 2.5 } else { 1.0 };
            let x = if key == KeyCode::Space {
                (width - 10.0 * scale * stretch) / 2.0
            } else {
                x
            };
            (
                width,
                format!(
                    r#"<path transform="translate({x} {y}) scale({sx} {scale})" stroke-width="{stroke}" d="{path}"/>"#,
                    sx = scale * stretch,
                    stroke = 1.0 / scale,
                ),
            )
        }
        Cap::Label(label) => {
            let size = font_size * 0.7;
            let width = (size * 0.8 * label.chars().count() as f32 + height * 0.5).max(height);
            (
                width,
                format!(
                    r#"<text x="{x}" y="{y}" font-family="Ardean Solid" font-size="{size}" text-anchor="middle" fill="{TEXT_COLOR}" stroke="none">{label}</text>"#,
                    x = width / 2.0,
                    y = height * 0.72,
                ),
            )
        }
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><g fill="none" stroke="{TEXT_COLOR}" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round"><rect x="1" y="1" width="{rw}" height="{rh}" rx="{r}"/>{inside}</g></svg>"#,
        w = width + 2.0,
        h = height + 2.0,
        rw = width,
        rh = height,
        r = height * 0.2,
    )
}

/// The image of a key
///
/// # Panics
///
/// Never: the SVG document of a key is always valid
#[must_use]
pub fn key_image(key: KeyCode, font_size: f32) -> Image {
    svg_to_image(key_svg(key, font_size).as_bytes(), 1.0).expect("The key SVG is valid")
}

/// The image of a part of a line of text. Keys are `key_scale` times as big as usual
fn part_image(part: &Part, font_size: f32, key_scale: f32) -> Image {
    match part {
        Part::Text(text) => outlined_text_image(text.trim(), font_size, TEXT_COLOR),
        Part::Key(key) => key_image(*key, font_size * key_scale),
    }
}

/// A UI node that shows text as outlines, with keys written between square brackets
/// shown as images of keys. The whole text is in its `OutlinedText`
pub fn key_text(images: &mut Assets<Image>, text: &str, font_size: f32) -> impl Bundle + use<> {
    key_text_in(images, text, font_size, Node::default())
}

/// A key text in a UI node that places it, such as an absolutely positioned node.
/// Its lines are put below each other, centered
pub fn key_text_in(
    images: &mut Assets<Image>,
    text: &str,
    font_size: f32,
    node: Node,
) -> impl Bundle + use<> {
    parts_text_in(images, parse(text), text, font_size, 1.0, node)
}

/// A UI node that shows lines of words and keys, of which the whole text is `text`
pub fn parts_text(
    images: &mut Assets<Image>,
    lines: Vec<Vec<Part>>,
    text: &str,
    font_size: f32,
) -> impl Bundle + use<> {
    parts_text_in(images, lines, text, font_size, 1.0, Node::default())
}

/// A UI node that shows lines of words and keys, with the keys `key_scale` times as big as usual
pub fn parts_text_with_big_keys(
    images: &mut Assets<Image>,
    lines: Vec<Vec<Part>>,
    text: &str,
    font_size: f32,
    key_scale: f32,
) -> impl Bundle + use<> {
    parts_text_in(images, lines, text, font_size, key_scale, Node::default())
}

/// A UI node that shows lines of words and keys, in a UI node that places it
fn parts_text_in(
    images: &mut Assets<Image>,
    lines: Vec<Vec<Part>>,
    text: &str,
    font_size: f32,
    key_scale: f32,
    node: Node,
) -> impl Bundle + use<> {
    let rows: Vec<_> = lines
        .into_iter()
        .map(|parts| {
            let parts: Vec<_> = parts
                .into_iter()
                .map(|part| {
                    let image = images.add(part_image(&part, font_size, key_scale));
                    (part, ImageNode::new(image))
                })
                .collect();
            (
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    // Big keys, as in the main menu, are 1 pixel from the text after these
                    column_gap: if key_scale > 1.0 {
                        px(1)
                    } else {
                        px(font_size * 0.3)
                    },
                    min_height: px(font_size * 1.3),
                    ..default()
                },
                Children::spawn(SpawnIter(parts.into_iter())),
            )
        })
        .collect();
    (
        OutlinedText(text.to_string()),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..node
        },
        Children::spawn(SpawnIter(rows.into_iter())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_written_between_square_brackets() {
        assert_eq!(
            parse("Press [Enter] to start"),
            vec![vec![
                Part::Text("Press ".to_string()),
                Part::Key(KeyCode::Enter),
                Part::Text(" to start".to_string()),
            ]]
        );
        assert_eq!(
            parse("[ArrowLeft] [ArrowRight]: walk\n\nx"),
            vec![
                vec![
                    Part::Key(KeyCode::ArrowLeft),
                    Part::Key(KeyCode::ArrowRight),
                    Part::Text(": walk".to_string()),
                ],
                vec![],
                vec![Part::Text("x".to_string())],
            ]
        );
        // A name that is not a key stays text, as does an unclosed bracket
        assert_eq!(
            parse("[Hello] [F1 x"),
            vec![vec![Part::Text("[Hello] [F1 x".to_string())]]
        );
    }

    /// Tests R4.3: Keys are shown as images of keys, not as words: an arrow key as a key with an arrow on it
    #[test]
    fn arrow_keys_show_an_arrow_instead_of_words() {
        for key in [
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::Space,
            KeyCode::ShiftLeft,
            KeyCode::ShiftRight,
            KeyCode::Enter,
            KeyCode::NumpadEnter,
        ] {
            let svg = key_svg(key, 32.0);
            assert!(svg.contains("<rect"), "{key:?} has the outline of a key");
            assert!(svg.contains("<path"), "{key:?} has a symbol");
            assert!(!svg.contains("<text"), "{key:?} has no words");
            assert!(key_image(key, 32.0).width() > 0);
        }
        // The up arrow and Shift look different
        assert_ne!(
            key_svg(KeyCode::ArrowUp, 32.0),
            key_svg(KeyCode::ShiftLeft, 32.0)
        );
        // Other keys show a short label
        assert!(key_svg(KeyCode::Escape, 32.0).contains(">Esc<"));
        assert!(key_svg(KeyCode::KeyJ, 32.0).contains(">J<"));
        assert!(key_svg(KeyCode::F1, 32.0).contains(">F1<"));
    }

    #[test]
    fn the_space_bar_is_wider_than_other_keys() {
        assert!(
            key_image(KeyCode::Space, 32.0).width() > 2 * key_image(KeyCode::Enter, 32.0).width()
        );
    }

    #[test]
    fn every_named_key_can_be_written() {
        for (name, key) in NAMED_KEYS {
            assert_eq!(named_key(name), Some(key));
            assert_eq!(parse(&format!("[{name}]")), vec![vec![Part::Key(key)]]);
        }
        assert_eq!(named_key("Hello"), None);
    }

    /// Helps to test R4.3: Keys are shown as images of keys, not as words: an arrow key as a key with an arrow on it
    #[test]
    fn a_key_text_shows_its_keys_as_images() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>();
        let bundle = key_text(
            &mut app.world_mut().resource_mut::<Assets<Image>>(),
            "Press [F1]\n[Escape]: back",
            32.0,
        );
        app.world_mut().spawn(bundle);
        app.update();
        let mut parts: Vec<Part> = app
            .world_mut()
            .query::<&Part>()
            .iter(app.world())
            .cloned()
            .collect();
        parts.sort_by_key(|part| format!("{part:?}"));
        assert_eq!(
            parts,
            vec![
                Part::Key(KeyCode::Escape),
                Part::Key(KeyCode::F1),
                Part::Text(": back".to_string()),
                Part::Text("Press ".to_string()),
            ]
        );
        let mut texts = app.world_mut().query::<&OutlinedText>();
        assert_eq!(
            texts.single(app.world()).unwrap().0,
            "Press [F1]\n[Escape]: back"
        );
    }
}
