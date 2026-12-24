use crate::helpers::*;
use crate::ids::DIMIR_STRANDCATCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Dimir Strandcatcher: Flying
// Whenever you attack, surveil X, where X is the number of opponents being attacked.
// At the beginning of each end step, if three or more cards were put into your graveyard from anywhere other than the battlefield this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIMIR_STRANDCATCHER, "Dimir Strandcatcher", "{2}{U/B}{U/B}", &["Faerie", "Rogue"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::Surveil(Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::creature().attacking_player(ControllerFilter::ThatPlayer),
                        ),
                        n: 1,
                    }),
                }),
            )
            .with_text("Whenever you attack, surveil X, where X is the number of opponents being attacked."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::AmountAtLeast {
                    amount: Amount::count_this_turn(
                        EventFilter::new(EventKind::ZoneChange)
                            .to(FilterZone::Graveyard)
                            .without(EventPredicate::From(FilterZone::Battlefield))
                            .object(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .represented_by_card()
                                    .you_own(),
                            ),
                    ),
                    n: 3,
                },
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of each end step, if three or more cards were put into your graveyard from anywhere other than the battlefield this turn, draw a card."),
        )
}
