use crate::ids::INESCAPABLE_BLAZE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inescapable Blaze: This spell can't be countered.
// Inescapable Blaze deals 6 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INESCAPABLE_BLAZE, "Inescapable Blaze", "{4}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(vec![TargetSpec::any_target()], Effect::damage(6, 0))
}
