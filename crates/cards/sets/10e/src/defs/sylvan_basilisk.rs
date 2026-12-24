use crate::ids::SYLVAN_BASILISK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sylvan Basilisk: Whenever this creature becomes blocked by a creature, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVAN_BASILISK,
        "Sylvan Basilisk",
        "{3}{G}{G}",
        &["Basilisk"],
        2,
        4,
    )
    .with_ability(
        // Rule 509.3d.
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever this creature becomes blocked by a creature, destroy that creature."),
    )
}
