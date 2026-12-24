use crate::ids::PHYREXIAN_DENOUNCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phyrexian Denouncer: {T}, Sacrifice this creature: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_DENOUNCER,
        "Phyrexian Denouncer",
        "{1}{B}",
        &["Phyrexian", "Carrier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), -1, -1),
        )
        .with_text("{T}, Sacrifice this creature: Target creature gets -1/-1 until end of turn."),
    )
}
