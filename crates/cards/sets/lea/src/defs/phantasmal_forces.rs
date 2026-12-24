use crate::helpers::*;
use crate::ids::PHANTASMAL_FORCES;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Phantasmal Forces: Flying
// At the beginning of your upkeep, sacrifice this creature unless you pay {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTASMAL_FORCES,
        "Phantasmal Forces",
        "{3}{U}",
        &["Illusion"],
        4,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 118.12: "unless you pay".
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{U}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {U}."),
    )
}
