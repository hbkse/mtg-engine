use crate::ids::HAAZDA_EXONERATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Haazda Exonerator: {T}, Sacrifice this creature: Destroy target Aura.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAAZDA_EXONERATOR,
        "Haazda Exonerator",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Aura"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice this creature: Destroy target Aura."),
    )
}
