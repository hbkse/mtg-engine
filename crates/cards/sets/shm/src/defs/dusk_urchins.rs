use crate::ids::DUSK_URCHINS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dusk Urchins: Whenever this creature attacks or blocks, put a -1/-1 counter on it.
// When this creature dies, draw a card for each -1/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUSK_URCHINS, "Dusk Urchins", "{2}{B}", &["Ouphe"], 4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever this creature attacks or blocks, put a -1/-1 counter on it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::MinusOneMinusOne),
                    },
                },
            )
            .with_text("When this creature dies, draw a card for each -1/-1 counter on it."),
        )
}
