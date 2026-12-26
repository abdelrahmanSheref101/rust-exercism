fn translate_word(word: &str) -> String {
    // Rule 1: Starts with a vowel, "xr", or "yt"
    if word.starts_with(['a', 'e', 'i', 'o', 'u'])
        || word.starts_with("xr")
        || word.starts_with("yt")
    {
        return format!("{word}ay");
    }

    // Find where the prefix ends
    let mut index = word.len();

    for (i, c) in word.char_indices() {
        // Rule 3: Consonants followed by "qu"
        if word[i..].starts_with("qu") {
            index = i + 2;
            break;
        }

        // Rule 4: Consonants followed by "y"
        if c == 'y' && i > 0 {
            index = i;
            break;
        }

        // Rule 2: First vowel after consonants
        if "aeiou".contains(c) {
            index = i;
            break;
        }
    }

    // Move prefix to the end and append "ay"
    format!("{}{}ay", &word[index..], &word[..index])
}

pub fn translate(input: &str) -> String {
    input
        .split_whitespace()
        .map(translate_word)
        .collect::<Vec<String>>()
        .join(" ")
}
