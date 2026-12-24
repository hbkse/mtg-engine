use crate::ids::GOBLIN_GLORY_CHASER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Goblin Glory Chaser: Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
// As long as this creature is renowned, it has menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_GLORY_CHASER,
        "Goblin Glory Chaser",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::renown(1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self().renowned(true),
        ability: Box::new(Ability::Keyword(Keyword::Menace)),
    }))
}
