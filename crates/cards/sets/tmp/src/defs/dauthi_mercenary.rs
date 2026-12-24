use crate::helpers::*;
use crate::ids::DAUTHI_MERCENARY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dauthi Mercenary: Shadow (This creature can block or be blocked by only creatures with shadow.)
// {1}{B}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_MERCENARY,
        "Dauthi Mercenary",
        "{2}{B}",
        &["Dauthi", "Knight", "Mercenary"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::activated(vec![mana("{1}{B}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{B}: This creature gets +1/+0 until end of turn."),
    )
}
