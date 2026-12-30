use anyhow::{Context, anyhow};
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

pub fn parse_message(message: &str) -> anyhow::Result<Option<ParseResult>> {
    let game_regex = regex!(
        r"catfishing\.net.*\n#([0-9]*) - [0-9]*\/[0-9]*.*\n([🐟🐈🥚]+\n[🐟🐈🥚]+).*(?s)(\n.*)?"
    );

    let Some(game_match) = game_regex.captures(message) else {
        return Ok(None);
    };
    let game_number = &game_match[1];

    let results = game_match[2].replace("\n", "");

    let results: Vec<QuestionResult> = results
        .chars()
        .map(question_result_from_char)
        .collect::<Option<Vec<QuestionResult>>>()
        .context("results should only contain known emoji")?;
    let results: [QuestionResult; 10] = results
        .try_into()
        .map_err(|r: Vec<_>| anyhow!("expected 10 results, got {}", r.len()))?;

    let additional = &game_match.get(3).map(|m| m.as_str()).unwrap_or("");

    Ok(Some(ParseResult {
        game_number: game_number.to_string(),
        results,
        message: additional.trim().to_string(),
    }))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_game_message() {
        let parsed = parse_message("catfishing.net\n#921 - 3/10\n🐟🐟🐈🐈🐟\n🐟🐟🐟🐈🥚\njoint")
            .unwrap()
            .unwrap();

        assert_eq!(parsed.game_number, "921");
        assert_eq!(parsed.results[2], QuestionResult::Cat);
        assert_eq!(parsed.results[9], QuestionResult::Egg);
        assert_eq!(parsed.message, "joint");
    }

    #[test]
    fn non_game_message_is_none() {
        assert!(parse_message("hello").unwrap().is_none());
    }

    #[test]
    fn wrong_result_count_is_error() {
        assert!(parse_message("catfishing.net\n#921 - 3/10\n🐟🐟🐈🐈🐟\n🐟🐟🐟🐈").is_err());
    }
}
