use std::{char, collections::HashMap};

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    println!("{}", words);
    let chars: Vec<char> = words.chars().collect();

    let words: String = chars
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            if c == '\''
                && (i == 0
                    || i + 1 == chars.len()
                    || !chars[i - 1].is_alphabetic()
                    || !chars[i + 1].is_alphabetic())
            {
                ' '
            } else {
                c
            }
        })
        .collect();

    let result: Vec<&str> = words
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|s| !s.is_empty())
        .collect();

    let mut output: HashMap<String, u32> = HashMap::new();
    for word in result {
        println!("{}", word);
        *(output.entry(word.to_lowercase().to_string()).or_insert(0)) += 1;
    }
    output
}
