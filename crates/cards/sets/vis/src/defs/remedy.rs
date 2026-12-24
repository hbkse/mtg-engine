use crate::ids::REMEDY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Remedy: Prevent the next 5 damage that would be dealt this turn to any number of targets, divided as you choose.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REMEDY, "Remedy", "{1}{W}").spell(
        vec![TargetSpec::any_target().divided(5)],
        // Rules 601.2d / 615.7: a shield for each target with its share.
        DamageShield::to(DamageTo::EachTarget)
            .next(Amount::Listings)
            .effect(),
    )
}
