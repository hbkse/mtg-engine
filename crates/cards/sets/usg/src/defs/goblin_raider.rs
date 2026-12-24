use crate::ids::GOBLIN_RAIDER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Goblin Raider: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_RAIDER,
        "Goblin Raider",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
