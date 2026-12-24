use crate::ids::GOBLIN_BRIGAND;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Goblin Brigand: This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BRIGAND,
        "Goblin Brigand",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
