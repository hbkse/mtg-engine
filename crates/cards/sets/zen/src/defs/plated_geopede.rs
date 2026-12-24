use crate::helpers::*;
use crate::ids::PLATED_GEOPEDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Plated Geopede: First strike
// Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLATED_GEOPEDE, "Plated Geopede", "{1}{R}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2))
                .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
        )
}
