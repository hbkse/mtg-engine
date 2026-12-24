use crate::ids::GUARDIAN_AUTOMATON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;

// Guardian Automaton: When this creature dies, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_AUTOMATON,
        "Guardian Automaton",
        "{4}",
        &["Construct"],
        3,
        3,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::when_dies(Effect::gain_life(3))
            .with_text("When this creature dies, you gain 3 life."),
    )
}
