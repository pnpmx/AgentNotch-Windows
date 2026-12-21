//! Light, local transcript cleanup. No text leaves the computer.

/// Hesitation sounds of one language, by its Whisper code. They are kept apart
/// because a sound in one language is a word in another: "um" is an article in
/// Portuguese and a preposition in German, "em" is "in" in Portuguese. Words
/// that also carry meaning in their own language ("este" in Spanish, "eh bien"
/// in French) are left out, and an unknown language has no fillers.
fn fillers(language: &str) -> &'static [&'static str] {
    match language {
        "en" => &["um", "umm", "uh", "uhm", "erm", "hmm", "mmm"],
        "es" => &["eh", "ehh", "ehm", "ehmm", "em", "emm", "mmm", "hmm"],
        "it" => &["ehm", "ehmm", "uhm", "mmm", "hmm"],
        "fr" => &["euh", "heu", "mmm", "hmm"],
        "de" => &["äh", "ähm", "öh", "öhm", "hmm", "mmm"],
        "pt" => &["hã", "ahn", "hum", "hmm", "mmm"],
        _ => &[],
    }
}

/// `language` is the language that was spoken, never "auto". Only standalone
/// words are removed, never parts of other words.
pub fn remove_fillers(text: &str, language: &str) -> String {
    let fillers = fillers(language);
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|word| {
            let bare: String = word
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase();
            !fillers.contains(&bare.as_str())
        })
        .collect();
    let mut out = words.join(" ");
    // Removing a leading filler can leave a stray comma.
    while out.starts_with([',', ';']) {
        out.remove(0);
        out = out.trim_start().to_owned();
    }
    capitalize_first(&out)
}

fn capitalize_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) if text != text.to_lowercase() || first.is_lowercase() => {
            first.to_uppercase().collect::<String>() + chars.as_str()
        }
        Some(first) => first.to_string() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_standalone_fillers_only() {
        assert_eq!(
            remove_fillers("Um, fix the, uh, login bug", "en"),
            "Fix the, login bug"
        );
        assert_eq!(
            remove_fillers("Eh, revisa este bug", "es"),
            "Revisa este bug"
        );
        assert_eq!(
            remove_fillers("the umbrella test", "en"),
            "The umbrella test"
        );
        assert_eq!(remove_fillers("Ähm, bitte testen", "de"), "Bitte testen");
        assert_eq!(
            remove_fillers("Hum, abre o projeto", "pt"),
            "Abre o projeto"
        );
        assert_eq!(remove_fillers("um", "en"), "");
    }

    #[test]
    fn keeps_real_words_of_every_language() {
        for (language, text) in [
            ("es", "Este bug es raro, arregla este archivo"),
            ("pt", "Um erro em produção, abre um ticket"),
            ("de", "Um 5 Uhr geht es um den Test"),
            ("fr", "Eh bien, on y va"),
            ("it", "Eh già, è rotto"),
        ] {
            assert_eq!(remove_fillers(text, language), text);
        }
    }

    #[test]
    fn unknown_language_is_left_alone() {
        for language in ["ca", "auto", ""] {
            assert_eq!(remove_fillers("Um eh em este", language), "Um eh em este");
        }
    }

    #[test]
    fn every_offered_language_has_fillers() {
        for language in crate::settings::LANGUAGES {
            assert!(!fillers(language).is_empty(), "{language}");
        }
    }
}
