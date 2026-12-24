use crate::helpers::*;
use crate::ids::FIREBORN_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fireborn Knight: Double strike
// {R/W}{R/W}{R/W}{R/W}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREBORN_KNIGHT,
        "Fireborn Knight",
        "{R/W}{R/W}{R/W}{R/W}",
        &["Human", "Knight"],
        2,
        3,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(
        Ability::activated(
            vec![mana("{R/W}{R/W}{R/W}{R/W}")],
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("{R/W}{R/W}{R/W}{R/W}: This creature gets +1/+1 until end of turn."),
    )
}
