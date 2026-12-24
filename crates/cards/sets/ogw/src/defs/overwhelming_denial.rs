use crate::ids::OVERWHELMING_DENIAL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Overwhelming Denial: Surge {U}{U} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// This spell can't be countered.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVERWHELMING_DENIAL, "Overwhelming Denial", "{2}{U}{U}")
        .with_ability(Ability::surge("{U}{U}"))
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
