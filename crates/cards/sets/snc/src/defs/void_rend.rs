use crate::helpers::*;
use crate::ids::VOID_REND;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Void Rend: This spell can't be countered.
// Destroy target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOID_REND, "Void Rend", "{W}{U}{B}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::Destroy(Objects::Target(0)),
        )
}
