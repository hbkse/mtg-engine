use crate::ids::GOBLIN_KING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Goblin King: Other Goblins get +1/+1 and have mountainwalk.
// Every other Goblin, whoever controls it.
pub fn card() -> CardDefinition {
    let goblins = || ObjectFilter::permanent().subtype("Goblin").other();
    CardDefinition::creature(GOBLIN_KING, "Goblin King", "{1}{R}{R}", &["Goblin"], 2, 2)
        .with_ability(Ability::anthem(goblins(), 1, 1))
        .with_ability(Ability::grant(goblins(), Keyword::Mountainwalk))
}
