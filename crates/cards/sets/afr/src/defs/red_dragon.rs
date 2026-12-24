use crate::helpers::damage_each_opponent;
use crate::ids::RED_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Red Dragon: Flying
// Fire Breath — When this creature enters, it deals 4 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RED_DRAGON, "Red Dragon", "{4}{R}{R}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::when_enters(damage_each_opponent(4)).with_text(
            "Fire Breath — When this creature enters, it deals 4 damage to each opponent.",
        ))
}
