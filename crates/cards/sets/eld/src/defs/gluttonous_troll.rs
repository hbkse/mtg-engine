use crate::helpers::*;
use crate::ids::GLUTTONOUS_TROLL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Gluttonous Troll: Trample
// When this creature enters, create a number of Food tokens equal to the number of opponents you have. (Food tokens are artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {1}{G}, Sacrifice another nonland permanent: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLUTTONOUS_TROLL,
        "Gluttonous Troll",
        "{2}{B}{G}",
        &["Troll"],
        3,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("eld", token_ids::FOOD),
            Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
        ))
        .with_text("When this creature enters, create a number of Food tokens equal to the number of opponents you have. (Food tokens are artifacts with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{G}"),
                Cost::SacrificeMatching(nonland_permanent().you_control().other()),
            ],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("{1}{G}, Sacrifice another nonland permanent: This creature gets +2/+2 until end of turn."),
    )
}
