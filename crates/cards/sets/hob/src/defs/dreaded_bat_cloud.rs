use crate::ids::DREADED_BAT_CLOUD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Dreaded Bat-Cloud: This spell costs {3} less to cast if a creature died this turn.
// Flying, deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREADED_BAT_CLOUD,
        "Dreaded Bat-Cloud",
        "{4}{B}",
        &["Bat"],
        4,
        2,
    )
    .with_ability(Ability::CostsLess {
        amount: 3,
        per: None,
        condition: Some(Condition::creature_died_this_turn()),
    })
    .with_keywords(&[Flying, Deathtouch])
}
