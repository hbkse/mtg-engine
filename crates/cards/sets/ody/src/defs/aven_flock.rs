use crate::helpers::*;
use crate::ids::AVEN_FLOCK;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aven Flock: Flying (This creature can't be blocked except by creatures with flying or reach.)
// {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_FLOCK,
        "Aven Flock",
        "{4}{W}",
        &["Bird", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
            .with_text("{W}: This creature gets +0/+1 until end of turn."),
    )
}
