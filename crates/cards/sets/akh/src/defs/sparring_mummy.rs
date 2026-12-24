use crate::ids::SPARRING_MUMMY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sparring Mummy: When this creature enters, untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARRING_MUMMY,
        "Sparring Mummy",
        "{3}{W}",
        &["Zombie"],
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
