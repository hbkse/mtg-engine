use crate::helpers::*;
use crate::ids::GOBLIN_SPYMASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Goblin Spymaster: First strike
// At the beginning of each opponent's end step, that player creates a 1/1 red Goblin creature token with "Creatures you control attack each combat if able."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SPYMASTER,
        "Goblin Spymaster",
        "{2}{R}",
        &["Goblin", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Opponent),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Triggering,
                token(
                    "clb",
                    token_ids::GOBLIN_1_1_RED_CREATURES_YOU_CONTROL_ATTACK,
                ),
                Amount::Fixed(1),
            ),
        )
        .with_text(
            "At the beginning of each opponent's end step, that player creates a 1/1 red Goblin creature token with \"Creatures you control attack each combat if able.\"",
        ),
    )
}
