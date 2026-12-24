use crate::helpers::*;
use crate::ids::MOLTING_HARPY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Molting Harpy: Flying
// At the beginning of your upkeep, sacrifice this creature unless you pay {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLTING_HARPY,
        "Molting Harpy",
        "{B}",
        &["Harpy", "Mercenary"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 118.12: "unless you pay".
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {2}."),
    )
}
