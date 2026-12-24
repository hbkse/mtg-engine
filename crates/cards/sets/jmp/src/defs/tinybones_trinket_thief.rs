use crate::helpers::*;
use crate::ids::TINYBONES_TRINKET_THIEF;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Tinybones, Trinket Thief: At the beginning of each end step, if an opponent discarded a card this turn, you draw a card and you lose 1 life.
// {4}{B}{B}: Each opponent with no cards in hand loses 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TINYBONES_TRINKET_THIEF, "Tinybones, Trinket Thief", "{1}{B}", &["Skeleton", "Rogue"], 1, 2)
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::happened_this_turn(EventFilter::discarded(Who::Opponent)),
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text("At the beginning of each end step, if an opponent discarded a card this turn, you draw a card and you lose 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}{B}{B}")],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(
                        Condition::AmountEquals {
                            amount: count(
                                ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                            ),
                            n: 0,
                        },
                        lose(10, PlayerRef::ThatPlayer),
                    )),
                },
            )
            .with_text("{4}{B}{B}: Each opponent with no cards in hand loses 10 life."),
        )
}
