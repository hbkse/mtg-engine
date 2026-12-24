use crate::helpers::*;
use crate::ids::WOJEK_APOTHECARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wojek Apothecary: Radiance — {T}: Prevent the next 1 damage that would be dealt to target creature and each other creature that shares a color with it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOJEK_APOTHECARY,
        "Wojek Apothecary",
        "{2}{W}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            // One shield for each creature, judged as the ability resolves.
            DamageShield::to(DamageTo::Each(radiance(ObjectFilter::creature())))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to target creature and each other creature that shares a color with it this turn."),
    )
}
