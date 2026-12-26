//! The languages of the game.
//!
//! The texts of the game are kept in [Fluent](https://projectfluent.org/) files,
//! `assets/locales/<language>/<name>.ftl`: one folder per language, with the same files.
//! Each line holds a key and its text, and the code only uses the keys.
//! The files are part of the game, as a web browser has no files.

use bevy::prelude::*;
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};

/// A language of the game
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Swedish,
}

impl Language {
    /// All languages, in the order in which these are chosen
    pub const ALL: [Language; 2] = [Language::English, Language::Swedish];

    /// The code of the language, which is the name of its folder in `assets/locales`
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Swedish => "sv",
        }
    }

    /// The name of the language, in that language
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Swedish => "Svenska",
        }
    }

    /// The next language, after the last language the first one
    #[must_use]
    pub fn next(self) -> Language {
        let index = Language::ALL
            .iter()
            .position(|&language| language == self)
            .unwrap_or_default();
        Language::ALL[(index + 1) % Language::ALL.len()]
    }
}

/// The Fluent files of the game: the code of their language, their name and their text
pub const FILES: [(&str, &str, &str); 10] = [
    (
        "en",
        "screens.ftl",
        include_str!("../assets/locales/en/screens.ftl"),
    ),
    (
        "sv",
        "screens.ftl",
        include_str!("../assets/locales/sv/screens.ftl"),
    ),
    (
        "en",
        "menu.ftl",
        include_str!("../assets/locales/en/menu.ftl"),
    ),
    (
        "sv",
        "menu.ftl",
        include_str!("../assets/locales/sv/menu.ftl"),
    ),
    (
        "en",
        "journey.ftl",
        include_str!("../assets/locales/en/journey.ftl"),
    ),
    (
        "sv",
        "journey.ftl",
        include_str!("../assets/locales/sv/journey.ftl"),
    ),
    (
        "en",
        "tutorial.ftl",
        include_str!("../assets/locales/en/tutorial.ftl"),
    ),
    (
        "sv",
        "tutorial.ftl",
        include_str!("../assets/locales/sv/tutorial.ftl"),
    ),
    (
        "en",
        "houses.ftl",
        include_str!("../assets/locales/en/houses.ftl"),
    ),
    (
        "sv",
        "houses.ftl",
        include_str!("../assets/locales/sv/houses.ftl"),
    ),
];

/// The texts of a language
fn bundle(language: Language) -> FluentBundle<FluentResource> {
    let id: unic_langid::LanguageIdentifier = language
        .code()
        .parse()
        .expect("The code of a language is valid");
    let mut bundle = FluentBundle::new(vec![id]);
    // The game shows the text as it is: without the Unicode marks around inserted values
    bundle.set_use_isolating(false);
    for (code, _, text) in FILES {
        if code == language.code() {
            let resource = FluentResource::try_new(text.to_string())
                .expect("The Fluent files of the game are valid");
            bundle
                .add_resource(resource)
                .expect("The keys of the Fluent files of a language are unique");
        }
    }
    bundle
}

/// The text of a key in a language, with the values to insert, such as `("up", "[Up]")`.
/// A key without a text in that language is shown as the key itself
#[must_use]
pub fn text(language: Language, key: &str, values: &[(&str, &str)]) -> String {
    let bundle = bundle(language);
    let Some(pattern) = bundle.get_message(key).and_then(|message| message.value()) else {
        return key.to_string();
    };
    let mut args = FluentArgs::new();
    for &(name, value) in values {
        args.set(name, value);
    }
    let mut errors = vec![];
    bundle
        .format_pattern(pattern, Some(&args), &mut errors)
        .into_owned()
}

/// The values inserted in texts, that become images of keys
pub const KEY_VALUES: [(&str, &str); 2] = [("escape", "[Escape]"), ("enter", "[Enter]")];

/// The text of a key in a language, in which `{ $escape }` and `{ $enter }` are images of keys
#[must_use]
pub fn tr(language: Language, key: &str) -> String {
    text(language, key, &KEY_VALUES)
}

/// The keys of a Fluent file
#[must_use]
pub fn keys(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| !line.starts_with(['#', ' ']))
        .filter_map(|line| line.split_once(" = ").map(|(key, _)| key.to_string()))
        .collect()
}

pub struct LocalePlugin;

impl Plugin for LocalePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Language>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests R4.4: The game supports multiple languages: English, which is the default, and Swedish
    #[test]
    fn the_game_is_in_english_and_swedish() {
        assert_eq!(Language::default(), Language::English);
        assert_eq!(Language::ALL, [Language::English, Language::Swedish]);
        assert_eq!(Language::English.next(), Language::Swedish);
        assert_eq!(Language::Swedish.next(), Language::English);
        assert_eq!(
            text(Language::English, "tutorial-jump", &[("up", "[Up]")]),
            "Press [Up] to jump"
        );
        assert_eq!(
            text(Language::Swedish, "tutorial-jump", &[("up", "[Up]")]),
            "Tryck på [Up] för att hoppa"
        );
        assert_eq!(Language::Swedish.name(), "Svenska");
        assert_eq!(text(Language::English, "no-such-key", &[]), "no-such-key");
    }

    /// Tests R4.4.1: The texts of the game are kept in [Fluent](https://projectfluent.org/) files,
    /// `assets/locales/<language>/<name>.ftl`: one folder per language, with the same files
    /// Tests R4.4.1.1: Each line of a Fluent file holds a key and its text, and the code only uses
    /// the keys
    /// Tests R4.4.1.2: Every key of the texts exists in every language
    #[test]
    fn every_key_exists_in_every_language() {
        // The files of the game are all files in the folders of the languages
        let mut on_disk = vec![];
        for language in Language::ALL {
            for entry in std::fs::read_dir(format!("assets/locales/{}", language.code())).unwrap() {
                let name = entry.unwrap().file_name().into_string().unwrap();
                on_disk.push((language.code().to_string(), name));
            }
        }
        on_disk.sort();
        let mut in_game: Vec<(String, String)> = FILES
            .iter()
            .map(|(code, name, _)| ((*code).to_string(), (*name).to_string()))
            .collect();
        in_game.sort();
        assert_eq!(on_disk, in_game);
        // Each language has the same files, with the same keys
        for (_, name, text) in FILES {
            for language in Language::ALL {
                let (_, _, other) = FILES
                    .iter()
                    .find(|(code, other_name, _)| *code == language.code() && *other_name == name)
                    .unwrap_or_else(|| panic!("{name} is not in {}", language.code()));
                assert_eq!(keys(text), keys(other), "{name} in {}", language.code());
            }
            assert!(keys(text).len() > 1, "{name}");
        }
        // Each key has a text in each language
        for (code, _, text) in FILES {
            let language = *Language::ALL
                .iter()
                .find(|language| language.code() == code)
                .unwrap();
            for key in keys(text) {
                assert_ne!(super::text(language, &key, &[]), key, "{key}");
            }
        }
        // The code only uses the keys: the English texts are not in the code
        let source = std::fs::read_to_string("src/tutorial.rs").unwrap();
        let code = source.split("#[cfg(test)]").next().unwrap();
        assert!(!code.contains("Keep moving to the right"));
        assert!(code.contains("\"tutorial-what-is-that\""));
        let source = std::fs::read_to_string("src/journey.rs").unwrap();
        let code = source.split("#[cfg(test)]").next().unwrap();
        assert!(!code.contains("Punl it is"));
        assert!(code.contains("\"journey-punl-it-is\""));
    }

    /// Tests R4.4.2: All texts of the game are in these files, in every language
    #[test]
    fn all_texts_of_the_game_are_in_the_fluent_files() {
        // The code of the game, without its tests
        let code: String = std::fs::read_dir("src")
            .unwrap()
            .map(|entry| {
                let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
                source.split("#[cfg(test)]").next().unwrap().to_string()
            })
            .collect();
        let mut checked = 0;
        for (code_of_language, _, text) in FILES {
            if code_of_language != "en" {
                continue;
            }
            for line in text.lines().filter(|line| !line.starts_with('#')) {
                let Some((_, value)) = line.split_once(" = ") else {
                    continue;
                };
                // The text up to the first value that the game inserts
                let fixed = value.split("{ $").next().unwrap().trim_end();
                if fixed.len() < 4 || fixed == "Punl: a 2D Journey" {
                    continue;
                }
                let quoted = if fixed.len() == value.len() {
                    format!("\"{fixed}\"")
                } else {
                    format!("\"{fixed}")
                };
                assert!(!code.contains(&quoted), "{quoted} is in the code");
                checked += 1;
            }
        }
        assert!(checked > 40, "{checked}");
    }
}
