use crate::helpers::*;
use crate::ids::OBSESSIVE_PURSUIT;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Obsessive Pursuit: When this enchantment enters and at the beginning of your upkeep, you lose 1 life and create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you attack, put X +1/+1 counters on target attacking creature, where X is the number of permanents you've sacrificed this turn. If X is three or more, that creature gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    let sacrificed_this_turn = || Amount::CountEvents {
        event: EventFilter::new(EventKind::Sacrificed).by(Who::You),
        window: Window::ThisTurn,
    };
    CardDefinition::enchantment(OBSESSIVE_PURSUIT, "Obsessive Pursuit", "{1}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
                vec![],
                Effect::seq(vec![lose(1, PlayerRef::Controller), create_clue()]),
            )
            .with_text("When this enchantment enters and at the beginning of your upkeep, you lose 1 life and create a Clue token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: sacrificed_this_turn(),
                    },
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: sacrificed_this_turn(),
                            n: 3,
                        },
                        Effect::gain_keyword(Objects::Target(0), Lifelink),
                    ),
                ]),
            )
            .with_text("Whenever you attack, put X +1/+1 counters on target attacking creature, where X is the number of permanents you've sacrificed this turn. If X is three or more, that creature gains lifelink until end of turn."),
        )
}
