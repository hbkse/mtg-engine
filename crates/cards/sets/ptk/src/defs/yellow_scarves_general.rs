use crate::ids::YELLOW_SCARVES_GENERAL;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Yellow Scarves General: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YELLOW_SCARVES_GENERAL,
        "Yellow Scarves General",
        "{3}{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
