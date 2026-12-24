use crate::helpers::*;
use crate::ids::UNDERCITY_SHADE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Undercity Shade: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERCITY_SHADE,
        "Undercity Shade",
        "{4}{B}",
        &["Shade"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
