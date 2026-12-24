use crate::helpers::*;
use crate::ids::SKYCLAVE_GEOPEDE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Skyclave Geopede: Trample
// Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYCLAVE_GEOPEDE, "Skyclave Geopede", "{2}{R}", &["Insect"], 3, 1)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2))
                .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
        )
}
