use crate::helpers::*;
use crate::ids::MARDU_DEVOTEE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;

// Mardu Devotee: When this creature enters, scry 2.
// {1}: Add {R}, {W}, or {B}. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_DEVOTEE,
        "Mardu Devotee",
        "{W}",
        &["Human", "Scout"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
            .with_text("When this creature enters, scry 2."),
    )
    .with_ability(devotee_mana([Red, White, Black]))
}
