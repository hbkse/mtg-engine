use crate::ids::SIREN_REAVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Siren Reaver: Raid — This spell costs {1} less to cast if you attacked this turn.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIREN_REAVER,
        "Siren Reaver",
        "{3}{U}",
        &["Siren", "Pirate"],
        3,
        2,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: None,
        condition: Some(Condition::you_attacked_this_turn()),
    })
    .with_keywords(&[Keyword::Flying])
}
