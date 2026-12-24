use crate::helpers::*;
use crate::ids::SERENE_STEWARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Serene Steward: Whenever you gain life, you may pay {W}. If you do, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERENE_STEWARD,
        "Serene Steward",
        "{1}{W}",
        &["Human", "Cleric", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{W}"),
                    life: 0,
                },
                then: Some(Box::new(plus_counter(0))),
                otherwise: None,
            },
        )
        .with_text("Whenever you gain life, you may pay {W}. If you do, put a +1/+1 counter on target creature."),
    )
}
