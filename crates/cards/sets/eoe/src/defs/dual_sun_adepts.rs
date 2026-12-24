use crate::helpers::*;
use crate::ids::DUAL_SUN_ADEPTS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Dual-Sun Adepts: Double strike
// {5}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUAL_SUN_ADEPTS,
        "Dual-Sun Adepts",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(
        Ability::activated(vec![mana("{5}")], vec![], pump_team(1, 1))
            .with_text("{5}: Creatures you control get +1/+1 until end of turn."),
    )
}
