use crate::ids::MARTYRS_TOMB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Martyrs' Tomb: Pay 2 life: Prevent the next 1 damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MARTYRS_TOMB, "Martyrs' Tomb", "{2}{W}{B}").with_ability(
        Ability::activated(
            vec![Cost::PayLife(2)],
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Target(0))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text(
            "Pay 2 life: Prevent the next 1 damage that would be dealt to target creature this turn.",
        ),
    )
}
