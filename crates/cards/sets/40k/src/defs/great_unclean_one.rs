use crate::helpers::*;
use crate::ids::GREAT_UNCLEAN_ONE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Great Unclean One: Reverberating Summons — At the beginning of your end step, each opponent loses 2 life. Then for each opponent who has less life than you, create a 1/3 black Demon creature token named Plaguebearer of Nurgle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREAT_UNCLEAN_ONE,
        "Great Unclean One",
        "{4}{B}",
        &["Demon"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                lose(2, PlayerRef::EachOpponent),
                Effect::when(
                    Condition::ForAnyPlayer {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                                Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                            ),
                            n: 1,
                        }),
                    },
                    Effect::create_tokens(token("40k", token_ids::PLAGUEBEARER_OF_NURGLE), 1),
                ),
            ]),
        )
        .with_text("Reverberating Summons — At the beginning of your end step, each opponent loses 2 life. Then for each opponent who has less life than you, create a 1/3 black Demon creature token named Plaguebearer of Nurgle."),
    )
}
