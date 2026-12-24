use crate::ids::ACCOMPLISHED_AUTOMATON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Accomplished Automaton: Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACCOMPLISHED_AUTOMATON,
        "Accomplished Automaton",
        "{7}",
        &["Construct"],
        5,
        7,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::fabricate(1))
}
