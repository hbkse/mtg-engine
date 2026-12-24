use crate::ids::YELLOW_SCARVES_TROOPS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Yellow Scarves Troops: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YELLOW_SCARVES_TROOPS,
        "Yellow Scarves Troops",
        "{1}{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
