use crate::helpers::*;
use crate::ids::FLOWSTONE_WYVERN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flowstone Wyvern: Flying
// {R}: This creature gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_WYVERN,
        "Flowstone Wyvern",
        "{3}{R}{R}",
        &["Drake"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(2, -2))
            .with_text("{R}: This creature gets +2/-2 until end of turn."),
    )
}
