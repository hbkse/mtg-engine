use crate::helpers::*;
use crate::ids::INSPIRED_SPHINX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Inspired Sphinx: Flying
// When this creature enters, draw cards equal to the number of opponents you have.
// {3}{U}: Create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRED_SPHINX,
        "Inspired Sphinx",
        "{5}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
        })
        .with_text(
            "When this creature enters, draw cards equal to the number of opponents you have.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::create_tokens(token("gnt", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("{3}{U}: Create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
