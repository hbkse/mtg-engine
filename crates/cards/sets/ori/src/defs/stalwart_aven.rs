use crate::ids::STALWART_AVEN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Stalwart Aven: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALWART_AVEN,
        "Stalwart Aven",
        "{2}{W}",
        &["Bird", "Soldier"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::renown(1))
}
