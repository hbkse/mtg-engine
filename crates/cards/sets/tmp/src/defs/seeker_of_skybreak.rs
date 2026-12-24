use crate::ids::SEEKER_OF_SKYBREAK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Seeker of Skybreak: {T}: Untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEKER_OF_SKYBREAK,
        "Seeker of Skybreak",
        "{1}{G}",
        &["Elf"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap target creature."),
    )
}
