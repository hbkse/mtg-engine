use crate::helpers::*;
use crate::ids::HELLRAISER_GOBLIN;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Hellraiser Goblin: Creatures you control have haste and attack each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLRAISER_GOBLIN,
        "Hellraiser Goblin",
        "{2}{R}",
        &["Goblin", "Berserker"],
        2,
        2,
    )
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
