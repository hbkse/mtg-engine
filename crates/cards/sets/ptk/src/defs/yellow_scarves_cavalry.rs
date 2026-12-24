use crate::ids::YELLOW_SCARVES_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Yellow Scarves Cavalry: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YELLOW_SCARVES_CAVALRY,
        "Yellow Scarves Cavalry",
        "{1}{R}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
