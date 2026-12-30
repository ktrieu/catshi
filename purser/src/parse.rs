use anyhow::{Context, anyhow};
use common::store::cf_archive::QuestionResult;
use regex::regex;

fn question_result_from_char(value: char) -> Option<QuestionResult> {
    match value {
        '🐟' | '❄' | '⚰' | '0' => Some(QuestionResult::Fish),
        '🐈' | '🎅' | '👻' | '💃' => Some(QuestionResult::Cat),
        '🥚' | '🥕' | '🎃' | '🪩' => Some(QuestionResult::Egg),
        _ => None,
    }
}

#[derive(Debug)]
pub struct ParseResult {
    pub headline: String,
    pub game_number: String,
    pub results: [QuestionResult; 10],
    pub message: String,
}

pub fn parse_message(message: &str) -> anyhow::Result<Option<ParseResult>> {
    let game_regex = regex!(
        r"(?x)
        catfishing\.net (?<headline> .*) \n
        \#(?<game_number>[0-9]*)\ -\ [0-9.]*/[0-9]* .* \n
        (?<results>
            (?: [\p{Extended_Pictographic}0] [\p{Emoji_Modifier}\x{FE0F}\x{20E3}]* ){1,5} \n
            (?: [\p{Extended_Pictographic}0] [\p{Emoji_Modifier}\x{FE0F}\x{20E3}]* ){1,5}
        ) .*
        (?<message> \n (?s:.*) )?
        "
    );

    let Some(game_match) = game_regex.captures(message) else {
        return Ok(None);
    };
    let game_number = &game_match["game_number"];

    let results = game_match["results"].replace("\n", "");

    let results: Vec<QuestionResult> = results
        .chars()
        .filter(|c| !matches!(c, '\u{FE0F}' | '\u{20E3}' | '\u{1F3FB}'..='\u{1F3FF}'))
        .map(question_result_from_char)
        .collect::<Option<Vec<QuestionResult>>>()
        .context("results should only contain known emoji")?;
    let results: [QuestionResult; 10] = results
        .try_into()
        .map_err(|r: Vec<_>| anyhow!("expected 10 results, got {}", r.len()))?;

    let additional = game_match.name("message").map_or("", |m| m.as_str());

    Ok(Some(ParseResult {
        headline: game_match["headline"].trim().to_string(),
        game_number: game_number.to_string(),
        results,
        message: additional.trim().to_string(),
    }))
}

pub fn is_group_cf(headline: &str, messages: &[String]) -> bool {
    // Some bullshit heuristics here:
    let headline_is_group = headline
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| matches!(word, "group" | "joint" | "with"));

    // People don't announce joint in spoilers, so messages starting with "||" never match
    headline_is_group
        || messages.iter().take(2).any(|msg| {
            let msg = msg.to_lowercase();
            msg.starts_with("joint") || msg.starts_with("with")
        })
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
    fn parses_headline() {
        let parsed = parse_message(
            "catfishing.net (group effort)\n#896 - 9.5/10 🎉\n🐈🐈🐈🐈🐈\n🐈🐈🐈🥚🐈",
        )
        .unwrap()
        .unwrap();

        assert_eq!(parsed.headline, "(group effort)");
        assert_eq!(parsed.game_number, "896");
        assert_eq!(parsed.results[8], QuestionResult::Egg);
        assert_eq!(parsed.message, "");
        assert!(is_group_cf(&parsed.headline, &[parsed.message]));
    }

    #[test]
    fn group_cf_checks_first_two_messages() {
        let messages = |msgs: &[&str]| msgs.iter().map(|m| m.to_string()).collect::<Vec<_>>();

        assert!(is_group_cf("", &messages(&["Joint with bob"])));
        assert!(is_group_cf("", &messages(&["", "with bob"])));
        assert!(!is_group_cf("", &messages(&["", "nice", "with bob"])));
        assert!(!is_group_cf("", &messages(&["||joint||"])));
        assert!(!is_group_cf("(without hints)", &[]));
    }

    #[test]
    fn parses_novelty_emoji() {
        use QuestionResult::{Cat, Egg, Fish};

        let parsed = parse_message(
            "catfishing.net\n#915 - 3.5/10\n🎅🏻❄️❄️🎅🏻🎅🏻\n🥕❄️❄️❄️❄️",
        )
        .unwrap()
        .unwrap();

        assert_eq!(parsed.game_number, "915");
        assert_eq!(
            parsed.results,
            [Cat, Fish, Fish, Cat, Cat, Egg, Fish, Fish, Fish, Fish]
        );
        assert_eq!(parsed.message, "");
    }

    #[test]
    fn parses_halloween_emoji() {
        use QuestionResult::{Cat, Fish};

        let parsed = parse_message("catfishing.net\n#860 - 3/10\n👻👻⚰️⚰️⚰️\n⚰️⚰️👻⚰️⚰️")
            .unwrap()
            .unwrap();

        assert_eq!(parsed.game_number, "860");
        assert_eq!(
            parsed.results,
            [Cat, Cat, Fish, Fish, Fish, Fish, Fish, Cat, Fish, Fish]
        );
    }

    #[test]
    fn parses_halloween_half_point() {
        use QuestionResult::{Cat, Egg, Fish};

        let parsed = parse_message("catfishing.net\n#860 - 4.5/10\n👻👻⚰️⚰️⚰️\n🎃👻⚰️⚰️👻")
            .unwrap()
            .unwrap();

        assert_eq!(
            parsed.results,
            [Cat, Cat, Fish, Fish, Fish, Egg, Cat, Fish, Fish, Cat]
        );
    }

    #[test]
    fn parses_eurovision_emoji() {
        use QuestionResult::{Cat, Egg, Fish};

        let parsed = parse_message("catfishing.net\n#1 - 2.5/10\n💃0️⃣0️⃣🪩0️⃣\n0️⃣💃0️⃣0️⃣0️⃣")
            .unwrap()
            .unwrap();

        assert_eq!(
            parsed.results,
            [Cat, Fish, Fish, Egg, Fish, Fish, Cat, Fish, Fish, Fish]
        );
    }

    #[test]
    fn unknown_novelty_emoji_is_error() {
        assert!(parse_message("catfishing.net\n#1 - 3/10\n🍕🍕🍕🍕🍕\n🍕🍕🍕🍕🍕").is_err());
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
