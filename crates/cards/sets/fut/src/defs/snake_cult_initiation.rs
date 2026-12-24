use crate::ids::SNAKE_CULT_INITIATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Snake Cult Initiation: Enchant creature
// Enchanted creature has poisonous 3. (Whenever it deals combat damage to a player, that player gets three poison counters. A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SNAKE_CULT_INITIATION,
        "Snake Cult Initiation",
        "{3}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::poisonous(3)),
    }))
}
