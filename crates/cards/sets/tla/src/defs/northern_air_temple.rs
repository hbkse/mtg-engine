use crate::helpers::*;
use crate::ids::NORTHERN_AIR_TEMPLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Northern Air Temple: When Northern Air Temple enters, each opponent loses X life and you gain X life, where X is the number of Shrines you control.
// Whenever another Shrine you control enters, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NORTHERN_AIR_TEMPLE, "Northern Air Temple", "{B}")
        .legendary()
        .with_subtypes(&["Shrine"])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: shrines_you_control(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: shrines_you_control(),
                },
            ]))
            .with_text("When Northern Air Temple enters, each opponent loses X life and you gain X life, where X is the number of Shrines you control."),
        )
        .with_ability(
            Ability::triggered(another_shrine_enters(), vec![], drain(1))
                .with_text("Whenever another Shrine you control enters, each opponent loses 1 life and you gain 1 life."),
        )
}
