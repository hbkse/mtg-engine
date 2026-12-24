use crate::helpers::*;
use crate::ids::REVERED_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Revered Dead: {W}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REVERED_DEAD,
        "Revered Dead",
        "{1}{W}",
        &["Spirit", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{W}: Regenerate this creature."),
    )
}
