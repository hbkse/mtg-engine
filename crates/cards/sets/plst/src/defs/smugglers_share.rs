use crate::helpers::*;
use crate::ids::SMUGGLERS_SHARE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Smuggler's Share: At the beginning of each end step, draw a card for each opponent who drew two or more cards this turn, then create a Treasure token for each opponent who had two or more lands enter the battlefield under their control this turn.
pub fn card() -> CardDefinition {
    let twice_this_turn = |event: EventFilter| Condition::AmountAtLeast {
        amount: Amount::count_this_turn(event),
        n: 2,
    };
    CardDefinition::enchantment(SMUGGLERS_SHARE, "Smuggler's Share", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::when(
                    twice_this_turn(EventFilter::drew(Who::Opponent)),
                    Effect::draw(1),
                ),
                Effect::when(
                    twice_this_turn(EventFilter::enters(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .opponent_controls(),
                    )),
                    Effect::create_tokens(token("ncc", token_ids::TREASURE), 1),
                ),
            ]),
        )
        .with_text("At the beginning of each end step, draw a card for each opponent who drew two or more cards this turn, then create a Treasure token for each opponent who had two or more lands enter the battlefield under their control this turn."),
    )
}
