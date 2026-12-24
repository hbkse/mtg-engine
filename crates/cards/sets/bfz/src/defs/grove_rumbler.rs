use crate::helpers::*;
use crate::ids::GROVE_RUMBLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Grove Rumbler: Trample
// Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GROVE_RUMBLER, "Grove Rumbler", "{2}{R}{G}", &["Elemental"], 3, 3)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2))
                .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
        )
}
