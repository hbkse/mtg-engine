use crate::helpers::*;
use crate::ids::FETID_HORROR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fetid Horror: {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FETID_HORROR,
        "Fetid Horror",
        "{3}{B}",
        &["Shade", "Horror"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
