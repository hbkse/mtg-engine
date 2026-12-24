use crate::helpers::*;
use crate::ids::ABRUPT_DECAY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abrupt Decay: This spell can't be countered.
// Destroy target nonland permanent with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABRUPT_DECAY, "Abrupt Decay", "{B}{G}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(nonland_permanent().max_mana_value(3))],
            Effect::Destroy(Objects::Target(0)),
        )
}
