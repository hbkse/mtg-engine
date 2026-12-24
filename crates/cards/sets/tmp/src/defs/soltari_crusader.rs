use crate::helpers::*;
use crate::ids::SOLTARI_CRUSADER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Soltari Crusader: Shadow (This creature can block or be blocked by only creatures with shadow.)
// {1}{W}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_CRUSADER,
        "Soltari Crusader",
        "{2}{W}",
        &["Soltari", "Knight"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::activated(vec![mana("{1}{W}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{W}: This creature gets +1/+0 until end of turn."),
    )
}
