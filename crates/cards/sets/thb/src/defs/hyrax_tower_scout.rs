use crate::ids::HYRAX_TOWER_SCOUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hyrax Tower Scout: When this creature enters, untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYRAX_TOWER_SCOUT,
        "Hyrax Tower Scout",
        "{2}{G}",
        &["Human", "Scout"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("When this creature enters, untap target creature."),
    )
}
