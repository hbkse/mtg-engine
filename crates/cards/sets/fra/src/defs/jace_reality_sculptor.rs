use crate::helpers::*;
use crate::ids::JACE_REALITY_SCULPTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Jace, Reality Sculptor: +1: Empower Jace X, where X is the number of Islands you control. −3: Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets -5/-0 until end of turn. 0: Exile all but the bottom card of each opponent's library. Activate only if there are twenty-five or more loyalty counters among Jaces you control.
pub fn card() -> CardDefinition {
    {
        let jaces = ObjectFilter::permanent()
            .with_type(CardType::Planeswalker)
            .subtype("Jace")
            .you_control();
        let mut exile_all_but_bottom = Ability::loyalty(
            0,
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::ThatPlayer,
                    count: Box::new(Amount::Plus(
                        Box::new(count(
                            ObjectFilter::card_in_library().controlled_by_that_player(),
                        )),
                        -1,
                    )),
                })),
            },
        )
        .with_text("0: Exile all but the bottom card of each opponent's library. Activate only if there are twenty-five or more loyalty counters among Jaces you control.");
        if let Ability::Activated(a) = &mut exile_all_but_bottom {
            a.condition = Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(jaces),
                    what: Aggregate::TotalCounters(CounterKind::Loyalty),
                },
                n: 25,
            });
        }
        CardDefinition::planeswalker(
            JACE_REALITY_SCULPTOR,
            "Jace, Reality Sculptor",
            "{3}{U}{U}",
            "Jace",
            5,
        )
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::empower_jace_by(count(
                    ObjectFilter::permanent().subtype("Island").you_control(),
                )),
            )
            .with_text("+1: Empower Jace X, where X is the number of Islands you control."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                // Rule 603.7b: a delayed trigger lasting until your next
                // turn.
                Effect::Delayed {
                    at: DelayedAt::WheneverUntilYourNextTurn(Box::new(Trigger::attacks(
                        ObjectFilter::creature().attacking_you_or_your_planeswalker(),
                    ))),
                    effect: Box::new(Effect::pump(Objects::Triggering, -5, 0)), targets: vec![], this_turn: false,
                },
            )
            .with_text("−3: Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets -5/-0 until end of turn."),
        )
        .with_ability(exile_all_but_bottom)
    }
}
