use crate::helpers::*;
use crate::ids::SCHOOL_OF_PIRANHA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// School of Piranha: At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCHOOL_OF_PIRANHA,
        "School of Piranha",
        "{1}{U}",
        &["Fish"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{U}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.",
        ),
    )
}
