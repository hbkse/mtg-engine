use crate::ids::HULKING_GOBLIN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hulking Goblin: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULKING_GOBLIN,
        "Hulking Goblin",
        "{1}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
