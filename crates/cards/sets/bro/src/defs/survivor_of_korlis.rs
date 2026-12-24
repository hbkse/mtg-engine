use crate::helpers::*;
use crate::ids::SURVIVOR_OF_KORLIS;
use mtg_engine_core::ability::{Cost, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Survivor of Korlis: First strike
// {1}{W}, Exile this card from your graveyard: Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURVIVOR_OF_KORLIS,
        "Survivor of Korlis",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(graveyard_ability(
        vec![mana("{1}{W}"), Cost::ExileThis],
        Effect::scry(2),
        None,
        "{1}{W}, Exile this card from your graveyard: Scry 2.",
    ))
}
