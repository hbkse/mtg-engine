use crate::helpers::*;
use crate::ids::NANTUKO_SHADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nantuko Shade: {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NANTUKO_SHADE,
        "Nantuko Shade",
        "{B}{B}",
        &["Insect", "Shade"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
