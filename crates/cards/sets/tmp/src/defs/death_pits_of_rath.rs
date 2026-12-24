use crate::ids::DEATH_PITS_OF_RATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Death Pits of Rath: Whenever a creature is dealt damage, destroy it. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEATH_PITS_OF_RATH, "Death Pits of Rath", "{3}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::creature()),
            vec![],
            Effect::destroy_no_regeneration(Objects::Triggering),
        )
        .with_text("Whenever a creature is dealt damage, destroy it. It can't be regenerated."),
    )
}
