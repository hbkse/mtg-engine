use crate::ids::PHYREXIAN_DEBASER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phyrexian Debaser: Flying
// {T}, Sacrifice this creature: Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_DEBASER,
        "Phyrexian Debaser",
        "{3}{B}",
        &["Phyrexian", "Carrier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), -2, -2),
        )
        .with_text("{T}, Sacrifice this creature: Target creature gets -2/-2 until end of turn."),
    )
}
