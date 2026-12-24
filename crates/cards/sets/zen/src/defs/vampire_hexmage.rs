use crate::ids::VAMPIRE_HEXMAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vampire Hexmage: First strike
// Sacrifice this creature: Remove all counters from target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_HEXMAGE,
        "Vampire Hexmage",
        "{B}{B}",
        &["Vampire", "Shaman"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::RemoveAllCounters(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Remove all counters from target permanent."),
    )
}
