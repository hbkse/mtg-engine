use crate::helpers::*;
use crate::ids::HYDRA_INFILTRATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// HYDRA Infiltration: When this enchantment enters, target opponent discards two cards.
// Whenever a creature you control attacks alone, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HYDRA_INFILTRATION, "HYDRA Infiltration", "{3}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                discard_for(2, PlayerRef::Target(0)),
            )
            .with_text("When this enchantment enters, target opponent discards two cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(creatures_you_control()),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
            )
            .with_text("Whenever a creature you control attacks alone, target opponent loses 1 life and you gain 1 life."),
        )
}
