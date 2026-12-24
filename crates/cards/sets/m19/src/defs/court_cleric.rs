use crate::helpers::*;
use crate::ids::COURT_CLERIC;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Court Cleric: Lifelink
// This creature gets +1/+1 as long as you control an Ajani planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COURT_CLERIC,
        "Court Cleric",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(Ability::as_long_as(
        control_at_least(planeswalker().subtype("Ajani"), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
