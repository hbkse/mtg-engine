use crate::helpers::*;
use crate::ids::SYMMETRY_MATRIX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Symmetry Matrix: Whenever a creature you control with power equal to its toughness enters, you may pay {1}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SYMMETRY_MATRIX, "Symmetry Matrix", "{4}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().power_equals_toughness(true)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature you control with power equal to its toughness enters, you may pay {1}. If you do, draw a card."),
    )
}
