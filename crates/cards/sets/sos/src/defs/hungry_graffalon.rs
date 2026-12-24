use crate::ids::HUNGRY_GRAFFALON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Hungry Graffalon: Reach
// Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNGRY_GRAFFALON,
        "Hungry Graffalon",
        "{3}{G}",
        &["Giraffe"],
        3,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::increment())
}
