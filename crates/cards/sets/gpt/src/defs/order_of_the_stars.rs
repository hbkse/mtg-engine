use crate::ids::ORDER_OF_THE_STARS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Order of the Stars: Defender (This creature can't attack.)
// As this creature enters, choose a color.
// This creature has protection from the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_THE_STARS,
        "Order of the Stars",
        "{W}",
        &["Human", "Cleric"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
    ))
}
