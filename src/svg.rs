//! SVG images: loading SVG files as images, and showing text as outlines.

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use resvg::tiny_skia;
use resvg::usvg::fontdb::Database;
use resvg::usvg::{FontdbResolver, Options, Resolvers, Tree};
use std::sync::LazyLock;

/// SVG images are drawn at this many pixels per SVG unit,
/// so that they stay sharp when the game is shown bigger
pub const SVG_SCALE: f32 = 4.0;

/// The open Ardean font, which only has the outer outlines of letters, as the website can use it.
/// It is created by `scripts/create_ardean_font.py`
const FONT: &[u8] = include_bytes!("../assets/fonts/ArdeanFont.ttf");

/// A font that is readable at small sizes, for small text
const READABLE_FONT: &[u8] = include_bytes!("../assets/fonts/DejaVuSans.ttf");
/// The bold version of the font that is readable at small sizes
const READABLE_BOLD_FONT: &[u8] = include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf");

/// The solid Ardean font: a filled-in version of the open Ardean font, used for all text in the game.
/// It is created by `scripts/create_ardean_font.py`
const SOLID_FONT: &[u8] = include_bytes!("../assets/fonts/ArdeanFontSolid.ttf");

/// The fonts available to SVG text: the fonts of the game, and a font for small text
static FONTS: LazyLock<FontdbResolver> = LazyLock::new(|| {
    FontdbResolver::new(|| {
        let mut database = Database::new();
        database.load_font_data(FONT.to_vec());
        database.load_font_data(SOLID_FONT.to_vec());
        database.load_font_data(READABLE_FONT.to_vec());
        database.load_font_data(READABLE_BOLD_FONT.to_vec());
        database
    })
});

fn parse(svg: &[u8]) -> Result<Tree, String> {
    let resolvers = Resolvers {
        font: &*FONTS,
        ..default()
    };
    Tree::from_data(svg, &Options::default(), &resolvers).map_err(|error| error.to_string())
}

/// A transparent image of the given size, in pixels
fn new_pixmap(width: f32, height: f32) -> tiny_skia::Pixmap {
    tiny_skia::Pixmap::new(width.ceil().max(1.0) as u32, height.ceil().max(1.0) as u32)
        .expect("A pixmap of at least 1x1 pixels can be created")
}

/// Convert a drawn SVG to a Bevy image
fn pixmap_to_image(pixmap: &tiny_skia::Pixmap) -> Image {
    let data = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    Image::new(
        Extent3d {
            width: pixmap.width(),
            height: pixmap.height(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Draw an SVG document as an image, with `scale` pixels per SVG unit
///
/// # Errors
///
/// When the SVG document is not valid
pub fn svg_to_image(svg: &[u8], scale: f32) -> Result<Image, String> {
    let tree = parse(svg)?;
    let size = tree.size();
    let mut pixmap = new_pixmap(size.width() * scale, size.height() * scale);
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap_to_image(&pixmap))
}

/// Make text safe to put in an SVG document
fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The SVG document of centered text in the solid Ardean font
#[must_use]
pub fn outlined_text_svg(text: &str, font_size: f32, color: &str) -> String {
    use std::fmt::Write;
    let line_height = font_size * 1.3;
    let lines: Vec<&str> = text.lines().collect();
    let width = font_size
        * lines
            .iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0) as f32;
    let height = line_height * (lines.len() as f32 + 1.0);
    let mut texts = String::new();
    for (index, line) in lines.iter().enumerate() {
        let _ = write!(
            texts,
            r#"<text x="{x}" y="{y}">{line}</text>"#,
            x = width / 2.0,
            y = line_height * (index as f32 + 1.0),
            line = escape_xml(line)
        );
    }
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><g font-family="Ardean Solid" font-size="{font_size}" text-anchor="middle" fill="{color}">{texts}</g></svg>"#,
        width = width.max(1.0),
        height = height,
    )
}

/// An image of centered text, of which only the outlines are drawn,
/// cut to the size of the text
///
/// # Panics
///
/// Never: the SVG document of the text is always valid
#[must_use]
pub fn outlined_text_image(text: &str, font_size: f32, color: &str) -> Image {
    let svg = outlined_text_svg(text, font_size, color);
    let tree = parse(svg.as_bytes()).expect("The text SVG is valid");
    let Some(bounds) = tree.root().abs_bounding_box() else {
        return pixmap_to_image(&new_pixmap(1.0, 1.0));
    };
    let mut pixmap = new_pixmap(bounds.width(), bounds.height());
    resvg::render(
        &tree,
        tiny_skia::Transform::from_translate(-bounds.x(), -bounds.y()),
        &mut pixmap.as_mut(),
    );
    pixmap_to_image(&pixmap)
}

/// An image of small text, in a font that is readable at small sizes, cut to the size of the text.
/// The text is drawn at `SVG_SCALE` pixels per pixel, to stay sharp when the game is shown bigger
///
/// # Panics
///
/// Never: the SVG document of the text is always valid
#[must_use]
pub fn small_text_image(text: &str, font_size: f32, bold: bool) -> Image {
    let size = font_size * SVG_SCALE;
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><text x="0" y="{size}" font-family="DejaVu Sans" font-weight="{weight}" font-size="{size}" fill="{TEXT_COLOR}">{text}</text></svg>"#,
        width = size * text.chars().count() as f32,
        height = size * 1.5,
        weight = if bold { "bold" } else { "normal" },
        text = escape_xml(text),
    );
    let tree = parse(svg.as_bytes()).expect("The text SVG is valid");
    let Some(bounds) = tree.root().abs_bounding_box() else {
        return pixmap_to_image(&new_pixmap(1.0, 1.0));
    };
    let mut pixmap = new_pixmap(bounds.width(), bounds.height());
    resvg::render(
        &tree,
        tiny_skia::Transform::from_translate(-bounds.x(), -bounds.y()),
        &mut pixmap.as_mut(),
    );
    pixmap_to_image(&pixmap)
}

/// Text that is shown as outlines
#[derive(Component, Debug, Clone, PartialEq)]
pub struct OutlinedText(pub String);

/// The color of all text
pub const TEXT_COLOR: &str = "white";

/// A UI node showing text as outlines
pub fn outlined_text(
    images: &mut Assets<Image>,
    text: &str,
    font_size: f32,
) -> impl Bundle + use<> {
    (
        OutlinedText(text.to_string()),
        ImageNode::new(images.add(outlined_text_image(text, font_size, TEXT_COLOR))),
    )
}

/// Loads SVG files as images
#[derive(Default, TypePath)]
pub struct SvgLoader;

impl AssetLoader for SvgLoader {
    type Asset = Image;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Image, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        // A moving outline is drawn without the dashed lines that show no dash
        let text = String::from_utf8_lossy(&bytes);
        let svg = crate::assets::track_svg(&text, 0.0);
        svg_to_image(svg.as_bytes(), SVG_SCALE).map_err(std::io::Error::other)
    }

    fn extensions(&self) -> &[&str] {
        &["svg"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    /// The alpha value of a pixel
    fn alpha(image: &Image, x: u32, y: u32) -> u8 {
        let width = image.width();
        image.data.as_ref().unwrap()[((y * width + x) * 4 + 3) as usize]
    }

    #[test]
    fn svg_is_drawn_at_the_scale() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="8"/>"#;
        let image = svg_to_image(svg, 4.0).unwrap();
        assert_eq!(image.width(), 64);
        assert_eq!(image.height(), 32);
    }

    /// Helps to test R8.2: Every sprite and tile is only an outline, without lines inside it
    #[test]
    fn outline_is_drawn_and_inside_is_transparent() {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16">
            <rect x="2" y="2" width="12" height="12" fill="none" stroke="black"/></svg>"#;
        let image = svg_to_image(svg, 1.0).unwrap();
        assert!(alpha(&image, 2, 8) > 0);
        assert_eq!(alpha(&image, 8, 8), 0);
    }

    #[test]
    fn invalid_svg_gives_an_error() {
        assert!(svg_to_image(b"not an svg", 1.0).is_err());
    }

    #[test]
    fn text_is_escaped() {
        assert_eq!(escape_xml("a<b>&c"), "a&lt;b&gt;&amp;c");
        assert!(outlined_text_svg("<&>", 10.0, "white").contains("&lt;&amp;&gt;"));
    }

    #[test]
    fn text_has_the_color() {
        let svg = outlined_text_svg("Hello", 32.0, "white");
        assert!(svg.contains(r#"fill="white""#));
    }

    #[test]
    fn text_image_has_the_size_of_the_text() {
        let short = outlined_text_image("Hi", 32.0, "white");
        let long = outlined_text_image("Hello world", 32.0, "white");
        assert!(short.width() > 10);
        assert!(long.width() > 2 * short.width());
        let two_lines = outlined_text_image("Hi\nHi", 32.0, "white");
        assert!(two_lines.height() > short.height() + 20);
    }

    /// The number of separate stretches of drawn pixels on a row of an image
    fn ink_runs(image: &Image, y: u32) -> usize {
        let drawn: Vec<bool> = (0..image.width())
            .map(|x| alpha(image, x, y) > 128)
            .collect();
        drawn.windows(2).filter(|pair| !pair[0] && pair[1]).count() + usize::from(drawn[0])
    }

    /// A letter in a font, as an image
    fn letter_in(font_family: &str, letter: &str) -> Image {
        let svg = outlined_text_svg(letter, 200.0, "white").replace(
            r#"font-family="Ardean Solid""#,
            &format!(r#"font-family="{font_family}""#),
        );
        let tree = parse(svg.as_bytes()).unwrap();
        let bounds = tree.root().abs_bounding_box().unwrap();
        let mut pixmap = new_pixmap(bounds.width(), bounds.height());
        resvg::render(
            &tree,
            tiny_skia::Transform::from_translate(-bounds.x(), -bounds.y()),
            &mut pixmap.as_mut(),
        );
        pixmap_to_image(&pixmap)
    }

    /// Tests R19.2: The website can use the open Ardean font: a font that only shows
    /// the outer outline of letters
    #[test]
    fn letters_of_the_open_ardean_font_are_hollow() {
        // A line through the middle of an 'I' Crosses its two sides,
        // so the inside of the 'I' is not drawn
        let image = letter_in("Ardean", "I");
        assert_eq!(ink_runs(&image, image.height() / 2), 2);
        // Only the outer outline of an 'O' is drawn: a line through
        // the middle Crosses the outline twice, not four times
        let o = letter_in("Ardean", "O");
        assert_eq!(ink_runs(&o, o.height() / 2), 2);
        // The triangle inside an 'A' is absent
        let a = letter_in("Ardean", "A");
        assert_eq!(ink_runs(&a, a.height() * 2 / 5), 2);
    }

    /// Tests R19.1: All text in the game uses the solid Ardean font
    #[test]
    fn text_in_the_game_uses_the_solid_ardean_font() {
        assert!(
            outlined_text_svg("Hello", 32.0, "white").contains(r#"font-family="Ardean Solid""#)
        );
        // On the images of keys too
        let key = crate::key_text::key_svg(KeyCode::KeyS, 32.0);
        assert!(key.contains(r#"font-family="Ardean Solid""#), "{key}");
        // The letters are filled in, without holes
        for letter in ["I", "O"] {
            let image = outlined_text_image(letter, 200.0, "white");
            assert_eq!(ink_runs(&image, image.height() / 2), 1, "{letter}");
        }
    }

    #[test]
    fn empty_text_gives_a_tiny_image() {
        let image = outlined_text_image("", 32.0, "white");
        assert_eq!((image.width(), image.height()), (1, 1));
    }

    /// Tests R8.1: The images are SVG files, with placeholder outlines of the characters
    #[test]
    fn svg_files_are_loaded_as_images() {
        let mut app = test_app();
        let handle: Handle<Image> = app
            .world()
            .resource::<AssetServer>()
            .load("sprites/player_1.svg");
        for _ in 0..10_000 {
            app.update();
            if app
                .world()
                .resource::<Assets<Image>>()
                .get(&handle)
                .is_some()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let images = app.world().resource::<Assets<Image>>();
        assert_eq!(images.get(&handle).unwrap().width(), 16 * SVG_SCALE as u32);
    }
}
