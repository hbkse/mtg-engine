use crate::helpers::*;
use crate::ids::FREEJAM_REGENT;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Freejam Regent: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Flying
// {1}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FREEJAM_REGENT,
        "Freejam Regent",
        "{4}{R}{R}",
        &["Cat", "Dragon"],
        4,
        4,
    )
    .with_ability(Ability::improvise())
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
    )
}
