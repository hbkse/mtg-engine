use crate::helpers::*;
use crate::ids::BLISTERING_DIEFLYN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blistering Dieflyn: Flying
// {B/R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLISTERING_DIEFLYN,
        "Blistering Dieflyn",
        "{3}{R}",
        &["Imp"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{B/R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{B/R}: This creature gets +1/+0 until end of turn."),
    )
}
