use common::store::cf_archive::QuestionResult;
use regex::regex;

fn question_result_from_char(value: char) -> Option<QuestionResult> {
    match value {
        '🐟' => Some(QuestionResult::Fish),
        '🐈' => Some(QuestionResult::Cat),
        '🥚' => Some(QuestionResult::Egg),
        _ => None,
    }
}

#[derive(Debug)]
pub struct ParseResult {
    pub game_number: String,
    pub results: [QuestionResult; 10],
    pub message: String,
}

pub fn parse_message(message: &str) -> Option<ParseResult> {
    let game_regex =
        regex!(r"catfishing\.net\n#([0-9]*) - [0-9]*\/[0-9]*\n([🐟🐈🥚]+\n[🐟🐈🥚]+)(?s)(\n.*)?");

    let game_match = game_regex.captures(message)?;
    let game_number = &game_match[1];

    let results = game_match[2].replace("\n", "");

    let results: Vec<QuestionResult> = results
        .chars()
        .map(question_result_from_char)
        .collect::<Option<Vec<QuestionResult>>>()?;

    let additional = &game_match.get(3).map(|m| m.as_str()).unwrap_or("");

    Some(ParseResult {
        game_number: game_number.to_string(),
        results: results.try_into().expect("results should have length 10"),
        message: additional.trim().to_string(),
    })
}

pub fn is_group_cf(messages: &Vec<String>) -> bool {
    // Some bullshit heuristics here:
    let Some(first_msg) = messages.get(0).cloned() else {
        return false;
    };

    let first_msg = first_msg.to_lowercase();

    if first_msg.starts_with("||") {
        // People don't announce joint in spoilers
        return false;
    }

    return first_msg.starts_with("joint") || first_msg.starts_with("with");
}
