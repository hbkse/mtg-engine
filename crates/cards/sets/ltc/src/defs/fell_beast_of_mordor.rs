use crate::ids::FELL_BEAST_OF_MORDOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Fell Beast of Mordor: Flying
// Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)
// Whenever this creature enters or attacks, target opponent loses X life and you gain X life, where X is the number of +1/+1 counters on it.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(
        FELL_BEAST_OF_MORDOR,
        "Fell Beast of Mordor",
        "{2}{B}{B}",
        &["Drake", "Beast"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::devour(1))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: x(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: x(),
                },
            ]),
        )
        .with_text("Whenever this creature enters or attacks, target opponent loses X life and you gain X life, where X is the number of +1/+1 counters on it."),
    )
}
