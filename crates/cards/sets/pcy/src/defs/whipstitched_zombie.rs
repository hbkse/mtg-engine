use crate::helpers::*;
use crate::ids::WHIPSTITCHED_ZOMBIE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Whipstitched Zombie: At the beginning of your upkeep, sacrifice this creature unless you pay {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIPSTITCHED_ZOMBIE,
        "Whipstitched Zombie",
        "{1}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{B}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {B}."),
    )
}
