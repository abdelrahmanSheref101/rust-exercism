fn isYelling(input: &str) -> bool {
    input.chars().any(|c| c.is_uppercase()) && !input.chars().any(|c| c.is_lowercase())
}

fn isQuestioning(input: &str) -> bool {
    input.chars().last().unwrap() == '?'
}

pub fn reply(message: &str) -> &str {
    let message = message.trim();
    println!("message : {}", message);
    if message.is_empty() {
        return "Fine. Be that way!";
    }

    let yell = isYelling(message);
    let question = isQuestioning(message);

    if yell && question {
        return "Calm down, I know what I'm doing!";
    } else if yell {
        return "Whoa, chill out!";
    } else if question {
        return "Sure.";
    }

    return "Whatever.";
}
