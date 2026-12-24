use crate::helpers::*;
use crate::ids::VALLEY_ROTCALLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Valley Rotcaller: Menace
// Whenever this creature attacks, each opponent loses X life and you gain X life, where X is the number of other Squirrels, Bats, Lizards, and Rats you control.
pub fn card() -> CardDefinition {
    let x = || {
        count(
            ObjectFilter::permanent()
                .subtype("Squirrel")
                .subtype("Bat")
                .subtype("Lizard")
                .subtype("Rat")
                .you_control()
                .other(),
        )
    };
    CardDefinition::creature(
        VALLEY_ROTCALLER,
        "Valley Rotcaller",
        "{1}{B}",
        &["Squirrel", "Warlock"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: x(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: x(),
                },
            ]),
        )
        .with_text("Whenever this creature attacks, each opponent loses X life and you gain X life, where X is the number of other Squirrels, Bats, Lizards, and Rats you control."),
    )
}
