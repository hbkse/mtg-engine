use crate::helpers::*;
use crate::ids::HUNGRY_MIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Hungry Mist: At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNGRY_MIST,
        "Hungry Mist",
        "{2}{G}{G}",
        &["Elemental"],
        6,
        2,
    )
    .with_ability(
        // Rule 118.12: "unless you pay".
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}{G}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.",
        ),
    )
}
