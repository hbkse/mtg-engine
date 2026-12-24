use crate::ids::REDEEM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Redeem: Prevent all damage that would be dealt this turn to up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REDEEM, "Redeem", "{1}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        // Rule 615.11: each target gets its own shield.
        DamageShield::to(DamageTo::EachTarget).effect(),
    )
}
