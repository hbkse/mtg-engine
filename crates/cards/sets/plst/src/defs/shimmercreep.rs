use crate::helpers::*;
use crate::ids::SHIMMERCREEP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Shimmercreep: Menace (This creature can't be blocked except by two or more creatures.)
// Vivid — When this creature enters, each opponent loses X life and you gain X life, where X is the number of colors among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIMMERCREEP,
        "Shimmercreep",
        "{4}{B}",
        &["Elemental"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: vivid(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: vivid(),
            },
        ]))
        .with_text("Vivid — When this creature enters, each opponent loses X life and you gain X life, where X is the number of colors among permanents you control."),
    )
}
