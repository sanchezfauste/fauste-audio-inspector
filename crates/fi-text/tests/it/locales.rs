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
    for (system, tag) in [
        ("pt_BR.UTF-8", "pt-PT"),
        ("ca", "ca-ES"),
        ("ca_ES@valencia", "ca-ES"),
        ("nl_BE", "nl-NL"),
        ("de_AT.UTF-8", "de-DE"),
        // Manx, and not Galician.
        ("glv", "en-US"),
    ] {
        assert_eq!(choose(None, Some(system)), tag, "{system}");
    }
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
                    "count" | "unused" | "right" => Value::Count(count),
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

/// The text of each message, with all of its variants.
fn sources(source: &str) -> BTreeMap<&str, String> {
    let mut all: BTreeMap<&str, String> = BTreeMap::new();
    let mut last = "";
    for line in source.lines().filter(|line| !line.starts_with('#')) {
        let (name, text) = match line.split_once(" = ") {
            Some((name, text)) if !line.starts_with(' ') => (name, text),
            _ => (last, line),
        };
        last = name;
        let whole = all.entry(name).or_default();
        whole.push_str(text);
        whole.push('\n');
    }
    all
}

#[test]
fn no_sentence_loses_its_terms() {
    let names = messages(LOCALES[0].source).into_keys();
    let names = names.filter(|name| name.starts_with("term-") && name.ends_with("-help"));
    let names: Vec<String> = names.collect();
    let explained = |texts: &Texts, text: &str| -> BTreeSet<usize> {
        let helps = names.iter().map(|name| texts.get(name, &[]));
        let helps: Vec<String> = helps.collect();
        let found = texts.terms(text).into_iter().filter_map(|piece| piece.help);
        found
            .map(|help| helps.iter().position(|h| *h == help).unwrap())
            .collect()
    };
    let is_sentence = |name: &str| {
        let kinds = [
            "summary-",
            "evidence-",
            "alternative-",
            "advice-",
            "limit-",
            "calibration-",
            "listen-",
            "mastering-",
            "album-",
        ];
        kinds.iter().any(|kind| name.starts_with(kind))
    };
    let english = sources(LOCALES[0].source);
    let source = Texts::new("en-US");
    let mut lost = Vec::new();
    for locale in &LOCALES[1..] {
        let texts = Texts::new(locale.tag);
        let own = sources(locale.source);
        for (name, text) in english.iter().filter(|(name, _)| is_sentence(name)) {
            let wanted = explained(&source, text);
            if !wanted.is_subset(&explained(&texts, &own[name])) {
                lost.push(format!("{} {name}", locale.tag));
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

#[test]
fn polish_counts_as_it_does() {
    let texts = Texts::new("pl-PL");
    for (count, said) in [
        (1, "Jest jeszcze jeden błąd."),
        (2, "Są jeszcze 2 błędy."),
        (5, "Jest jeszcze 5 błędów."),
        (12, "Jest jeszcze 12 błędów."),
        (22, "Są jeszcze 22 błędy."),
        (25, "Jest jeszcze 25 błędów."),
    ] {
        let values = [("count", Value::Count(count))];
        assert_eq!(texts.get("evidence-more-faults", &values), said);
    }
}

#[test]
fn no_finding_is_called_a_proof() {
    for locale in LOCALES {
        let words: &[&str] = match locale.tag {
            "en-US" => &["prove", "proof"],
            "es-ES" => &["prueba", "demuestra"],
            "ca-ES" => &["demostr", "ho prova"],
            "de-DE" => &["beweis"],
            "eu-ES" => &["frog"],
            "fr-FR" => &["prouv", "preuve"],
            "gl-ES" => &["probas", "demostr"],
            "it-IT" => &["prova", "dimostr"],
            "nl-NL" => &["bewij"],
            "pl-PL" => &["dowod", "dowód"],
            "pt-PT" => &["prova ", "demonstra"],
            tag => panic!("the words of {tag}"),
        };
        for (name, text) in sources(locale.source) {
            let is_finding = [
                "evidence-",
                "summary-lossy",
                "summary-upsampled",
                "headline-",
            ];
            if is_finding.iter().any(|kind| name.starts_with(kind)) {
                let text = text.to_lowercase();
                let said = words.iter().find(|word| text.contains(**word));
                assert_eq!(said, None, "{}: {name}", locale.tag);
            }
        }
    }
}
