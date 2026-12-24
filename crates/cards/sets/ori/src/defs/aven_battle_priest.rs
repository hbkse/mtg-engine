use crate::ids::AVEN_BATTLE_PRIEST;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aven Battle Priest: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_BATTLE_PRIEST,
        "Aven Battle Priest",
        "{5}{W}",
        &["Bird", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
