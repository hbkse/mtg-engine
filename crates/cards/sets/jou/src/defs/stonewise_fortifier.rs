use crate::helpers::*;
use crate::ids::STONEWISE_FORTIFIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stonewise Fortifier: {4}{W}: Prevent all damage that would be dealt to this creature by target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEWISE_FORTIFIER,
        "Stonewise Fortifier",
        "{1}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}")],
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .from(Objects::Target(0))
                .effect(),
        )
        .with_text("{4}{W}: Prevent all damage that would be dealt to this creature by target creature this turn."),
    )
}
