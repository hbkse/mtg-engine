use crate::ids::HUSHWING_GRYFF;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hushwing Gryff: Flash
// Flying
// Creatures entering don't cause abilities to trigger.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUSHWING_GRYFF,
        "Hushwing Gryff",
        "{2}{W}",
        &["Hippogriff"],
        2,
        1,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(Ability::Static(StaticAbility::entering_doesnt_trigger(
        ObjectFilter::creature(),
    )))
}
