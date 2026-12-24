use crate::helpers::*;
use crate::ids::BLOOD_RECKONING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Blood Reckoning: Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOOD_RECKONING, "Blood Reckoning", "{3}{B}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
            vec![],
            lose(1, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life."),
    )
}
