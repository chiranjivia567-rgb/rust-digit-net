//! Turning text into words, and words into stems, so that "charging" can find
//! "charged".

/// The words of a text in small letters, without punctuation.
pub fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
}

fn has_vowel(word: &str) -> bool {
    word.contains(['a', 'e', 'i', 'o', 'u', 'y'])
}

/// Cuts common English endings off. The result need not be a real word
/// ("baking" and "bake" both become "bak"). It only has to be the same for
/// words that belong together. Simple rules like these make some mistakes, and
/// know nothing of pairs like "eat" and "ate".
pub fn stem(word: &str) -> String {
    if !word.is_ascii() {
        return word.to_string();
    }
    let mut stem = word.to_string();
    if stem.len() > 4 && (stem.ends_with("ies") || stem.ends_with("ied")) {
        stem.truncate(stem.len() - 3);
        stem.push('y');
        return stem;
    }
    if ["sses", "shes", "ches", "xes"]
        .iter()
        .any(|ending| stem.ends_with(ending))
    {
        stem.truncate(stem.len() - 2);
    } else if stem.len() > 3
        && stem.ends_with('s')
        && !["ss", "us", "is"]
            .iter()
            .any(|ending| stem.ends_with(ending))
    {
        stem.pop();
    }
    let shorter = stem.strip_suffix("ing").or_else(|| {
        stem.strip_suffix("ed").filter(|rest| !rest.ends_with('e')) // "speed" is not "spe" + "ed".
    });
    if let Some(rest) = shorter.filter(|rest| rest.len() >= 3 && has_vowel(rest)) {
        let mut rest = rest.to_string();
        // "stopping" is "stop" with its last letter doubled, but "rolling"
        // and "pressing" have two of their own.
        let bytes = rest.as_bytes();
        let last = bytes[bytes.len() - 1];
        if last == bytes[bytes.len() - 2] && !b"lsz".contains(&last) {
            rest.pop();
        }
        stem = rest;
    }
    if stem.len() > 3 && stem.ends_with('e') {
        stem.pop();
    }
    stem
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_text_into_words() {
        let found: Vec<String> = words("Bread, butter; and 2 EGGS!").collect();
        assert_eq!(found, ["bread", "butter", "and", "2", "eggs"]);
        assert_eq!(words(" ... ").count(), 0);
    }

    #[test]
    fn related_words_share_a_stem() {
        for group in [
            &["bake", "baked", "baking", "bakes"][..],
            &["stop", "stops", "stopped", "stopping"],
            &["charge", "charging", "charged"],
            &["battery", "batteries"],
            &["dry", "dries", "dried", "drying"],
            &["roll", "rolled", "rolling"],
            &["press", "presses", "pressing"],
            &["bus", "bus"],
        ] {
            assert!(group.iter().all(|w| stem(w) == stem(group[0])), "{group:?}");
        }
    }

    #[test]
    fn short_and_unusual_words_survive() {
        for word in ["string", "bring", "speed", "red", "gas", "glass", "ring"] {
            let stem = stem(word);
            assert!(word.starts_with(&stem) && stem.len() >= word.len() - 1);
        }
        assert_eq!(stem("speed"), "speed");
        assert_eq!(stem("string"), "string");
        assert_eq!(stem("élevés"), "élevés");
    }
}
