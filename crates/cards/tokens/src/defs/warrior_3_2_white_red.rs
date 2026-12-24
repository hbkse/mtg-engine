use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

/// A 3/2 red and white Warrior creature token with "Whenever this creature
/// and at least one other creature token attack, put a +1/+1 counter on
/// this creature." (Valor's Reach Tag Team's).
pub fn token() -> CardDefinition {
    creature("Warrior", &[Color::Red, Color::White], &["Warrior"], 3, 2).with_ability(
        Ability::triggered(
            // Rule 508.3a: declared attacking together with another
            // creature token.
            Trigger::On(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::ObjectsAtLeast {
                        filter: ObjectFilter::creature().token(true).other(),
                        n: 1,
                    }),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature and at least one other creature token attack, put a +1/+1 counter on this creature."),
    )
}
