use crate::ids::ANIMATE_WALL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Animate Wall: Enchant Wall
// Enchanted Wall can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ANIMATE_WALL,
        "Animate Wall",
        "{W}",
        ObjectFilter::permanent().subtype("Wall"),
    )
    .with_ability(Ability::Static(StaticAbility::AttackAsThoughNoDefender {
        filter: ObjectFilter::attached(),
    }))
}
