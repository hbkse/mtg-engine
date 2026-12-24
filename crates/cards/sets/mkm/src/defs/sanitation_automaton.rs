use crate::ids::SANITATION_AUTOMATON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;

// Sanitation Automaton: When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANITATION_AUTOMATON,
        "Sanitation Automaton",
        "{2}",
        &["Construct"],
        2,
        1,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"),
    )
}
