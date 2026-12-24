use crate::helpers::*;
use crate::ids::HEDRON_SCRABBLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hedron Scrabbler: Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEDRON_SCRABBLER, "Hedron Scrabbler", "{2}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::pump_self(1, 1))
                .with_text("Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn."),
        )
}
