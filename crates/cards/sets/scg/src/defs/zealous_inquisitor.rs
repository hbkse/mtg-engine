use crate::helpers::*;
use crate::ids::ZEALOUS_INQUISITOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zealous Inquisitor: {1}{W}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEALOUS_INQUISITOR,
        "Zealous Inquisitor",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next(Amount::Fixed(1))
                .redirect_to(DamageTo::Target(0))
                .effect(),
        )
        .with_text("{1}{W}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature instead."),
    )
}
