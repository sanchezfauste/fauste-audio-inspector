use std::collections::{BTreeMap, BTreeSet};

use fi_text::{LOCALES, Texts, Value, choose};
use fluent_syntax::ast::{
    Entry, Expression, InlineExpression, Pattern, PatternElement, VariantKey,
};
use fluent_syntax::parser::parse;

type Messages = BTreeMap<String, BTreeSet<String>>;

fn variables(pattern: &Pattern<&str>, found: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        let PatternElement::Placeable { expression } = element else {
            continue;
        };
        let inline = match expression {
            Expression::Inline(inline) => inline,
            Expression::Select { selector, variants } => {
                variants.iter().for_each(|v| variables(&v.value, found));
                selector
            }
        };
        if let InlineExpression::VariableReference { id } = inline {
            found.insert(id.name.to_owned());
        }
    }
}

fn messages(source: &str) -> Messages {
    let resource = parse(source).expect("a clean file");
    let mut all = Messages::new();
    for entry in &resource.body {
        if let Entry::Message(message) = entry {
            let mut found = BTreeSet::new();
            variables(message.value.as_ref().unwrap(), &mut found);
            let old = all.insert(message.id.name.to_owned(), found);
            assert_eq!(old, None, "{} is there twice", message.id.name);
        }
    }
    all
}

#[test]
fn every_language_has_the_same_messages() {
    let english = messages(LOCALES[0].source);
    assert_eq!(LOCALES[0].tag, "en-US");
    for locale in &LOCALES[1..] {
        assert_eq!(messages(locale.source), english, "{}", locale.tag);
    }
}

#[test]
fn no_text_uses_a_forbidden_word() {
    for locale in LOCALES {
        let text = locale.source.to_lowercase();
        let text: String = text.lines().filter(|l| !l.starts_with('#')).collect();
        let own: &[&str] = match locale.tag {
            "ca-ES" => &["fals", "esborra el", "esborra’l"],
            "de-DE" => &["fälsch", "falsch", "lösche "],
            "eu-ES" => &["faltsu", "ezabatu"],
            "fr-FR" => &["faux", "fausse", "contrefa", "supprime"],
            "gl-ES" => &["fals", "borra o"],
            "it-IT" => &["falso", "falsa", "contraff", "elimina"],
            "nl-NL" => &["vals", "namaak", "nep", "verwijder"],
            "pl-PL" => &["fałszyw", "podrób", "podrob", "skasuj"],
            "pt-PT" => &["fals", "apague", "elimin"],
            _ => &[],
        };
        let all = ["fake", "falso", "falsific", "delete", "borra el", "bórra"];
        for word in all.iter().chain(own) {
            assert!(!text.contains(word), "{}: {word}", locale.tag);
        }
    }
}

#[test]
fn an_unknown_language_falls_back_to_english() {
    assert_eq!(choose(Some("es-ES"), None), "es-ES");
    assert_eq!(choose(Some("es_AR.UTF-8"), None), "es-ES");
    assert_eq!(choose(None, Some("es")), "es-ES");
    assert_eq!(choose(Some("xx"), Some("es-MX")), "es-ES");
    assert_eq!(choose(Some("ja-JP"), Some("C")), "en-US");
    assert_eq!(choose(None, None), "en-US");
}

#[test]
fn the_languages_are_those_of_fauste_player() {
    let tags: Vec<&str> = LOCALES.iter().map(|locale| locale.tag).collect();
    let all = [
        "en-US", "ca-ES", "de-DE", "es-ES", "eu-ES", "fr-FR", "gl-ES", "it-IT", "nl-NL", "pl-PL",
        "pt-PT",
    ];
    assert_eq!(tags, all);
    let names: BTreeSet<&str> = LOCALES.iter().map(|locale| locale.name).collect();
    assert_eq!(names.len(), LOCALES.len());
}

/// The variants of the messages that choose by a count.
fn choices(source: &str) -> BTreeMap<String, BTreeSet<String>> {
    let resource = parse(source).expect("a clean file");
    let mut all = BTreeMap::new();
    for entry in &resource.body {
        let Entry::Message(message) = entry else {
            continue;
        };
        for element in &message.value.as_ref().unwrap().elements {
            if let PatternElement::Placeable {
                expression: Expression::Select { variants, .. },
            } = element
            {
                let keys = variants.iter().map(|variant| match variant.key {
                    VariantKey::Identifier { name } => name.to_owned(),
                    VariantKey::NumberLiteral { value } => value.to_owned(),
                });
                all.insert(message.id.name.to_owned(), keys.collect());
            }
        }
    }
    all
}

#[test]
fn every_count_is_said() {
    let mut wrong = Vec::new();
    let english = messages(LOCALES[0].source);
    for locale in LOCALES {
        let texts = Texts::new(locale.tag);
        for message in choices(locale.source).keys() {
            // Of none, a choice may use words.
            for count in [0, 2, 5, 22] {
                let is_worded = message == "calibration-lossy" && count == 0;
                let value = |name: &String| match name.as_str() {
                    "count" | "unused" => Value::Count(count),
                    _ => Value::Text("…".to_owned()),
                };
                let values = english[message].iter();
                let values: Vec<_> = values.map(|name| (name.as_str(), value(name))).collect();
                let said = texts.get(message, &values);
                let digits = said.split(|c: char| !c.is_ascii_digit());
                let is_said = digits.into_iter().any(|n| n == count.to_string());
                if !is_said && !is_worded {
                    wrong.push(format!("{} {message} {count}: {said}", locale.tag));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn polish_has_all_of_its_plurals() {
    let polish = LOCALES.iter().find(|l| l.tag == "pl-PL").unwrap();
    for (message, keys) in choices(polish.source) {
        let has = |key: &str| keys.contains(key);
        assert!(
            !has("one") || (has("few") && has("many") && has("other")),
            "{message}: {keys:?}"
        );
    }
}

#[test]
fn every_term_is_in_some_text() {
    let mut unused = Vec::new();
    for locale in LOCALES {
        let texts = Texts::new(locale.tag);
        let is_text = |line: &&str| !line.starts_with(['#', '}']) && !line.starts_with("term-");
        let lines = locale.source.lines().filter(is_text);
        let lines: Vec<&str> = lines
            .map(|line| line.split_once(" = ").map_or(line, |(_, text)| text))
            .collect();
        let terms = messages(locale.source).into_keys();
        for term in terms.filter(|name| name.starts_with("term-") && !name.ends_with("-help")) {
            let help = texts.get(&format!("{term}-help"), &[]);
            // This unit is in lines that are not messages.
            let words = texts.get(&term, &[]);
            for words in words.split('|').filter(|words| *words != "dBTP") {
                let explains = |line: &&str| {
                    let mut pieces = texts.terms(line).into_iter();
                    pieces.any(|p| p.text == words && p.help.as_deref() == Some(&help))
                };
                if !lines.iter().any(explains) {
                    unused.push(format!("{}: {term}, {words}", locale.tag));
                }
            }
        }
    }
    assert!(unused.is_empty(), "{unused:#?}");
}
