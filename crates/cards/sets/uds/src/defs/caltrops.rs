use crate::ids::CALTROPS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, That};
use mtg_engine_core::target::ObjectFilter;

// Caltrops: Whenever a creature attacks, this artifact deals 1 damage to it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CALTROPS, "Caltrops", "{3}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature()),
            vec![],
            Effect::damage(1, That::Triggering),
        )
        .with_text("Whenever a creature attacks, this artifact deals 1 damage to it."),
    )
}
