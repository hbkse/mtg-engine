use crate::helpers::*;
use crate::ids::HERALD_OF_HOOFBEATS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Herald of Hoofbeats: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// Other Knights you control have horsemanship.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_HOOFBEATS,
        "Herald of Hoofbeats",
        "{3}{U}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Knight")
            .you_control()
            .other(),
        Keyword::Horsemanship,
    ))
}
