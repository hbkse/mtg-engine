use crate::ids::ROYAL_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Royal Assassin: {T}: Destroy target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROYAL_ASSASSIN,
        "Royal Assassin",
        "{1}{B}{B}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target tapped creature."),
    )
}
