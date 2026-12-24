use crate::ids::HUSHBRINGER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hushbringer: Flying, lifelink
// Creatures entering or dying don't cause abilities to trigger.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUSHBRINGER, "Hushbringer", "{1}{W}", &["Faerie"], 1, 2)
        .with_keywords(&[Flying, Lifelink])
        .with_ability(Ability::Static(StaticAbility::entering_doesnt_trigger(
            ObjectFilter::creature(),
        )))
        .with_ability(Ability::Static(StaticAbility::dying_doesnt_trigger(
            ObjectFilter::creature(),
        )))
}
