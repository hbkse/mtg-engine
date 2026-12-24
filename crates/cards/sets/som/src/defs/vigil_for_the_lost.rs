use crate::helpers::*;
use crate::ids::VIGIL_FOR_THE_LOST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Vigil for the Lost: Whenever a creature you control dies, you may pay {X}. If you do, you gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VIGIL_FOR_THE_LOST, "Vigil for the Lost", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAnyNumberOfTimes(cost("{1}")),
                then: Some(Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                })),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever a creature you control dies, you may pay {X}. If you do, you gain X life.",
        ),
    )
}
