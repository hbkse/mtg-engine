use crate::helpers::*;
use crate::ids::CATHARS_CRUSADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Cathars' Crusade: Whenever a creature you control enters, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CATHARS_CRUSADE, "Cathars' Crusade", "{3}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control())),
        )
        .with_text("Whenever a creature you control enters, put a +1/+1 counter on each creature you control."),
    )
}
