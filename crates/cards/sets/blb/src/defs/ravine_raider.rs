use crate::helpers::*;
use crate::ids::RAVINE_RAIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ravine Raider: Menace (This creature can't be blocked except by two or more creatures.)
// {1}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVINE_RAIDER,
        "Ravine Raider",
        "{B}",
        &["Lizard", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(vec![mana("{1}{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{1}{B}: This creature gets +1/+1 until end of turn."),
    )
}
