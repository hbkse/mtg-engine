use crate::helpers::*;
use crate::ids::BLOOD_BAIRN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blood Bairn: Sacrifice another creature: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOOD_BAIRN, "Blood Bairn", "{2}{B}", &["Vampire"], 2, 2).with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Sacrifice another creature: This creature gets +2/+2 until end of turn."),
    )
}
