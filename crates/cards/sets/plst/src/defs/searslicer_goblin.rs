use crate::helpers::*;
use crate::ids::SEARSLICER_GOBLIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Searslicer Goblin: Raid — At the beginning of your end step, if you attacked this turn, create a 1/1 red Goblin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEARSLICER_GOBLIN,
        "Searslicer Goblin",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::triggered_if(
        Trigger::your_end_step(),
        Condition::you_attacked_this_turn(),
        vec![],
        Effect::create_tokens(
            token("fdn", token_ids::GOBLIN_1_1_RED),
            1,
        ),
    ).with_text("Raid — At the beginning of your end step, if you attacked this turn, create a 1/1 red Goblin creature token."))
}
