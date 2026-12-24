use crate::helpers::*;
use crate::ids::FLEDGLING_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fledgling Dragon: Flying
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +3/+3 and has "{R}: This creature gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEDGLING_DRAGON,
        "Fledgling Dragon",
        "{2}{R}{R}",
        &["Dragon"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(threshold_pump(3, 3))
    .with_ability(threshold_has(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    ))
}
