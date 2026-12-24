use crate::helpers::*;
use crate::ids::TROI_WINGING_IT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Troi, Winging It: Whenever an opponent draws a card during your turn, create a 1/1 blue Faerie creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROI_WINGING_IT,
        "Troi, Winging It",
        "{3}{W}",
        &["Betazoid", "Human", "Advisor"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::draws(Who::Opponent, None)),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::create_tokens(token("trc", token_ids::FAERIE_1_1_BLUE_FLYING), 1),
        )
        .with_text("Whenever an opponent draws a card during your turn, create a 1/1 blue Faerie creature token with flying."),
    )
}
