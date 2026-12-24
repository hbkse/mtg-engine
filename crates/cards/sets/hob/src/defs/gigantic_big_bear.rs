use crate::ids::GIGANTIC_BIG_BEAR;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gigantic Big Bear: This spell can't be countered.
// Hexproof, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIGANTIC_BIG_BEAR,
        "Gigantic Big Bear",
        "{5}{G}{G}",
        &["Bear"],
        10,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Hexproof, Haste])
}
