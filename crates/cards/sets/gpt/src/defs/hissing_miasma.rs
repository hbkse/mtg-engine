use crate::helpers::*;
use crate::ids::HISSING_MIASMA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{PlayerRef, That};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Hissing Miasma: Whenever a creature attacks you, its controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HISSING_MIASMA, "Hissing Miasma", "{1}{B}{B}").with_ability(
        Ability::triggered(
            // You, not a planeswalker you control.
            Trigger::attacks(ObjectFilter::creature().attacking_player(ControllerFilter::You)),
            vec![],
            lose(1, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever a creature attacks you, its controller loses 1 life."),
    )
}
