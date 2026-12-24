use crate::ids::AGENT_13_SHARON_CARTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Agent 13, Sharon Carter: Whenever a creature you control attacks alone, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_13_SHARON_CARTER,
        "Agent 13, Sharon Carter",
        "{2}{W}",
        &["Human", "Spy", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::creature().you_control()),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever a creature you control attacks alone, investigate."),
    )
}
