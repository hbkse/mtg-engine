use crate::ids::RAMSES_OVERDARK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ramses Overdark: {T}: Destroy target enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMSES_OVERDARK,
        "Ramses Overdark",
        "{2}{U}{U}{B}{B}",
        &["Human", "Assassin"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().enchanted(true))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target enchanted creature."),
    )
}
