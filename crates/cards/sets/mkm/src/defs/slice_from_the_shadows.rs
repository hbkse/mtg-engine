use crate::ids::SLICE_FROM_THE_SHADOWS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slice from the Shadows: This spell can't be countered. (This includes by the ward ability.)
// Target creature gets -X/-X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLICE_FROM_THE_SHADOWS, "Slice from the Shadows", "{X}{B}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(Amount::X), -1),
                toughness: Amount::Scaled(Box::new(Amount::X), -1),
            },
        )
}
