use crate::helpers::*;
use crate::ids::HEDRON_ROVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hedron Rover: Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEDRON_ROVER, "Hedron Rover", "{4}", &["Construct"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2))
                .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
        )
}
