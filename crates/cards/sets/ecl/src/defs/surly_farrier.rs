use crate::helpers::*;
use crate::ids::SURLY_FARRIER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Surly Farrier: {T}: Target creature you control gets +1/+1 and gains vigilance until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURLY_FARRIER,
        "Surly Farrier",
        "{1}{G}",
        &["Kithkin", "Citizen"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::object(creatures_you_control())],
            pump_and_grant(0, 1, 1, Keyword::Vigilance),
        )
        .with_text("{T}: Target creature you control gets +1/+1 and gains vigilance until end of turn. Activate only as a sorcery."),
    )
}
