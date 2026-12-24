use std::collections::{BTreeMap, BTreeSet};

use fi_text::{LOCALES, choose};
use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};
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
        for word in ["fake", "falso", "falsific", "delete", "borra el", "bórra"] {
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
