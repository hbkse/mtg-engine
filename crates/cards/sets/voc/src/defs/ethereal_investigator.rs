use crate::helpers::*;
use crate::ids::ETHEREAL_INVESTIGATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Ethereal Investigator: Flying
// When this creature enters, investigate X times, where X is the number of opponents you have. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you draw your second card each turn, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHEREAL_INVESTIGATOR,
        "Ethereal Investigator",
        "{3}{U}",
        &["Spirit"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::investigate_by(
            PlayerRef::Controller,
            Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
        ))
        .with_text("When this creature enters, investigate X times, where X is the number of opponents you have. (To investigate, create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("voc", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("Whenever you draw your second card each turn, create a 1/1 white Spirit creature token with flying."),
    )
}
