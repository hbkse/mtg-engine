use crate::helpers::*;
use crate::ids::TALLYMAN_OF_NURGLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Tallyman of Nurgle: Lifelink
// The Seven-fold Chant — At the beginning of your end step, if a creature died this turn, you draw a card and you lose 1 life. If seven or more creatures died this turn, instead you draw seven cards and you lose 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALLYMAN_OF_NURGLE,
        "Tallyman of Nurgle",
        "{2}{B}",
        &["Astartes", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability({
        let draw_and_lose =
            |n: i32| Effect::seq(vec![Effect::draw(n), lose(n, PlayerRef::Controller)]);
        // Rule 603.4: an intervening "if"; the second is judged as it resolves.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::creatures_died_this_turn(),
                    n: 7,
                },
                draw_and_lose(7),
                draw_and_lose(1),
            ),
        )
        .with_text("The Seven-fold Chant — At the beginning of your end step, if a creature died this turn, you draw a card and you lose 1 life. If seven or more creatures died this turn, instead you draw seven cards and you lose 7 life.")
    })
}
