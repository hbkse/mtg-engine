use crate::ids::BRIAR_PATCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Briar Patch: Whenever a creature attacks you, it gets -1/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRIAR_PATCH, "Briar Patch", "{1}{G}{G}").with_ability(
        Ability::triggered(
            // You, not a planeswalker you control.
            Trigger::attacks(ObjectFilter::creature().attacking_player(ControllerFilter::You)),
            vec![],
            Effect::pump(Objects::Triggering, -1, 0),
        )
        .with_text("Whenever a creature attacks you, it gets -1/-0 until end of turn."),
    )
}
