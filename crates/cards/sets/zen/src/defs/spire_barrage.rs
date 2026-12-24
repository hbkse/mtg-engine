use crate::helpers::*;
use crate::ids::SPIRE_BARRAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spire Barrage: Spire Barrage deals damage to any target equal to the number of Mountains you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPIRE_BARRAGE, "Spire Barrage", "{4}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(ObjectFilter::permanent().subtype("Mountain").you_control()),
        },
    )
}
