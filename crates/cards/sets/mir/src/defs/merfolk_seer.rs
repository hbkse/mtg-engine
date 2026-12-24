use crate::helpers::*;
use crate::ids::MERFOLK_SEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Merfolk Seer: When this creature dies, you may pay {1}{U}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_SEER,
        "Merfolk Seer",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{1}{U}"),
                life: 0,
            },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text("When this creature dies, you may pay {1}{U}. If you do, draw a card."),
    )
}
