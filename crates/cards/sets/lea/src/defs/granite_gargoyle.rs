use crate::helpers::*;
use crate::ids::GRANITE_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Granite Gargoyle: Flying
// {R}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRANITE_GARGOYLE,
        "Granite Gargoyle",
        "{2}{R}",
        &["Gargoyle"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(0, 1))
            .with_text("{R}: This creature gets +0/+1 until end of turn."),
    )
}
