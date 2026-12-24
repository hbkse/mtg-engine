use crate::helpers::*;
use crate::ids::DOVINS_VETO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dovin's Veto: This spell can't be countered.
// Counter target noncreature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOVINS_VETO, "Dovin's Veto", "{W}{U}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(noncreature_spell())],
            Effect::counter(0),
        )
}
