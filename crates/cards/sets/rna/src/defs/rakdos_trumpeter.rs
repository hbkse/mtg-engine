use crate::helpers::*;
use crate::ids::RAKDOS_TRUMPETER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rakdos Trumpeter: Menace (This creature can't be blocked except by two or more creatures.)
// {3}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_TRUMPETER,
        "Rakdos Trumpeter",
        "{1}{B}",
        &["Human", "Shaman"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(vec![mana("{3}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{3}{R}: This creature gets +2/+0 until end of turn."),
    )
}
