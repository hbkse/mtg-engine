use crate::helpers::*;
use crate::ids::CHAR_RUMBLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Char-Rumbler: Double strike
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAR_RUMBLER,
        "Char-Rumbler",
        "{2}{R}{R}",
        &["Elemental"],
        -1,
        3,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
