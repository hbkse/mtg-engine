use crate::helpers::*;
use crate::ids::METASTATIC_EVANGEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Metastatic Evangel: Whenever another nontoken creature you control enters, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METASTATIC_EVANGEL,
        "Metastatic Evangel",
        "{1}{W}",
        &["Phyrexian", "Human", "Cleric"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().token(false).other()),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever another nontoken creature you control enters, proliferate."),
    )
}
