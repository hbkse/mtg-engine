use crate::helpers::*;
use crate::ids::CELESTIAL_MESSENGER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Celestial Messenger: Flash (You may cast this card any time you could cast an instant.)
// Flying
// This creature gets +1/+1 as long as you control a Yanling planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTIAL_MESSENGER,
        "Celestial Messenger",
        "{2}{U}{U}",
        &["Bird", "Spirit"],
        3,
        2,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(Ability::as_long_as(
        control_at_least(planeswalker().subtype("Yanling"), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
