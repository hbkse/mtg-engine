use crate::helpers::{lessons, self_static};
use crate::ids::FIRST_TIME_FLYER;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// First-Time Flyer: Flying
// This creature gets +1/+1 as long as there's a Lesson card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRST_TIME_FLYER,
        "First-Time Flyer",
        "{1}{U}",
        &["Human", "Pilot", "Ally"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        lessons(1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
