//! Explains results in plain words (spec §4.4). The command line and the
//! window take every sentence from here, so that they say the same.
//!
//! The strings are Fluent messages. `en-US` is the source; another language
//! is one file, `locales/<tag>/main.ftl`, and one entry in [`LOCALES`].

mod album;
mod explain;
mod figures;
mod mastering;
mod report;
mod terms;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

pub use album::AlbumExplanation;
pub use explain::{Evidence, Explanation, clock};
pub use report::printable;
pub use terms::Piece;

/// A language of the application.
#[derive(Debug)]
pub struct Locale {
    /// The BCP-47 tag.
    pub tag: &'static str,
    /// The name of the language in that language.
    pub name: &'static str,
    pub source: &'static str,
}

const ENGLISH: Locale = Locale {
    tag: "en-US",
    name: "English",
    source: include_str!("../locales/en-US/main.ftl"),
};

/// Every language; the source first.
pub const LOCALES: &[Locale] = &[
    ENGLISH,
    Locale {
        tag: "ca-ES",
        name: "Català",
        source: include_str!("../locales/ca-ES/main.ftl"),
    },
    Locale {
        tag: "de-DE",
        name: "Deutsch",
        source: include_str!("../locales/de-DE/main.ftl"),
    },
    Locale {
        tag: "es-ES",
        name: "Español",
        source: include_str!("../locales/es-ES/main.ftl"),
    },
    Locale {
        tag: "eu-ES",
        name: "Euskara",
        source: include_str!("../locales/eu-ES/main.ftl"),
    },
    Locale {
        tag: "fr-FR",
        name: "Français",
        source: include_str!("../locales/fr-FR/main.ftl"),
    },
    Locale {
        tag: "gl-ES",
        name: "Galego",
        source: include_str!("../locales/gl-ES/main.ftl"),
    },
    Locale {
        tag: "it-IT",
        name: "Italiano",
        source: include_str!("../locales/it-IT/main.ftl"),
    },
    Locale {
        tag: "nl-NL",
        name: "Nederlands",
        source: include_str!("../locales/nl-NL/main.ftl"),
    },
    Locale {
        tag: "pl-PL",
        name: "Polski",
        source: include_str!("../locales/pl-PL/main.ftl"),
    },
    Locale {
        tag: "pt-PT",
        name: "Português",
        source: include_str!("../locales/pt-PT/main.ftl"),
    },
];

/// The language for the one asked for and that of the system, either as
/// BCP-47 or as `es_AR.UTF-8`: the same tag, else the same language, else
/// English.
pub fn choose(wanted: Option<&str>, system: Option<&str>) -> &'static str {
    wanted
        .and_then(pick)
        .or_else(|| system.and_then(pick))
        .map_or(ENGLISH.tag, |locale| locale.tag)
}

/// Whether there is a language for a tag, in either of those forms.
pub fn is_known(tag: &str) -> bool {
    pick(tag).is_some()
}

fn pick(tag: &str) -> Option<&'static Locale> {
    let tag = tag.split(['.', '@']).next().unwrap_or_default();
    let tag = tag.replace('_', "-");
    let language = |t: &str| t.split('-').next().map(str::to_ascii_lowercase);
    let same = |l: &&Locale| l.tag.eq_ignore_ascii_case(&tag);
    let alike = |l: &&Locale| language(l.tag) == language(&tag);
    let found = LOCALES.iter().find(same);
    found.or_else(|| LOCALES.iter().find(alike))
}

/// The messages of one language, with English behind them.
pub struct Texts {
    bundles: Vec<FluentBundle<FluentResource>>,
}

impl Texts {
    /// `tag` as [`choose`] gives it; an unknown one is English.
    pub fn new(tag: &str) -> Self {
        let wanted = LOCALES.iter().find(|locale| locale.tag == tag);
        Self {
            bundles: wanted
                .into_iter()
                .chain([&ENGLISH])
                .filter_map(bundle)
                .collect(),
        }
    }

    /// The text of a message, or its name if there is none.
    pub fn get(&self, message: &str, values: &[(&str, Value)]) -> String {
        let mut args = FluentArgs::new();
        for (name, value) in values {
            args.set(
                *name,
                match value {
                    Value::Count(n) => FluentValue::from(*n),
                    Value::Text(t) => FluentValue::from(t.as_str()),
                },
            );
        }
        for bundle in &self.bundles {
            if let Some(pattern) = bundle.get_message(message).and_then(|m| m.value()) {
                let text = bundle.format_pattern(pattern, Some(&args), &mut Vec::new());
                return text.into_owned();
            }
        }
        message.to_owned()
    }
}

/// A value inside a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Chooses between singular and plural.
    Count(u64),
    Text(String),
}

fn bundle(locale: &Locale) -> Option<FluentBundle<FluentResource>> {
    let language: LanguageIdentifier = locale.tag.parse().ok()?;
    // A syntax error loses only the messages it touches; the tests keep the
    // files clean.
    let resource = FluentResource::try_new(locale.source.to_owned()).unwrap_or_else(|(r, _)| r);
    let mut bundle = FluentBundle::new(vec![language]);
    // No Unicode isolation marks: they show up in terminals.
    bundle.set_use_isolating(false);
    let _ = bundle.add_resource(resource);
    Some(bundle)
}
