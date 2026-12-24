use crate::helpers::*;
use crate::ids::DOUBLE_VISION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Double Vision: Whenever you cast your first instant or sorcery spell each turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DOUBLE_VISION, "Double Vision", "{3}{R}{R}").with_ability(
        // Rule 601.2i.
        Ability::triggered(
            Trigger::casts_nth(Who::You, instant_or_sorcery_spell(), 1),
            vec![],
            Effect::copy_spell(Objects::Triggering),
        )
        .with_text("Whenever you cast your first instant or sorcery spell each turn, copy that spell. You may choose new targets for the copy."),
    )
}
