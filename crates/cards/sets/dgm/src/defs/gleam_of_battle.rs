use crate::helpers::*;
use crate::ids::GLEAM_OF_BATTLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Gleam of Battle: Whenever a creature you control attacks, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLEAM_OF_BATTLE, "Gleam of Battle", "{4}{R}{W}").with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control()),
            vec![],
            plus_one_counter(Objects::Triggering),
        )
        .with_text("Whenever a creature you control attacks, put a +1/+1 counter on it."),
    )
}
