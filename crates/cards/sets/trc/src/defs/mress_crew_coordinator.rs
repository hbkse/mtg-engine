use crate::helpers::*;
use crate::ids::MRESS_CREW_COORDINATOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// M'Ress, Crew Coordinator: Landfall — Whenever a land you control enters, create two 1/1 red Officer creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MRESS_CREW_COORDINATOR,
        "M'Ress, Crew Coordinator",
        "{4}{W}",
        &["Caitian", "Officer"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("trc", token_ids::OFFICER), 2),
        )
        .with_text("Landfall — Whenever a land you control enters, create two 1/1 red Officer creature tokens."),
    )
}
