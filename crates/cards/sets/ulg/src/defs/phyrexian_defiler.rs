use crate::ids::PHYREXIAN_DEFILER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phyrexian Defiler: {T}, Sacrifice this creature: Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_DEFILER,
        "Phyrexian Defiler",
        "{2}{B}{B}",
        &["Phyrexian", "Carrier"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), -3, -3),
        )
        .with_text("{T}, Sacrifice this creature: Target creature gets -3/-3 until end of turn."),
    )
}
