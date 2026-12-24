use crate::helpers::*;
use crate::ids::MAZEMIND_TOME;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Mazemind Tome: {T}, Put a page counter on this artifact: Scry 1. {2}, {T}, Put a page counter on this artifact: Draw a card. When there are four or more page counters on this artifact, exile it. If you do, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MAZEMIND_TOME, "Mazemind Tome", "{2}")
        .with_subtypes(&["Book"])
        .with_ability(Ability::activated(
            vec![
                Cost::Tap,
                Cost::PutCounter {
                    counter: named("page"),
                    count: 1,
                },
            ],
            vec![],
            Effect::scry(1),
        ).with_text("{T}, Put a page counter on this artifact: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)"))
        .with_ability(Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::PutCounter {
                    counter: named("page"),
                    count: 1,
                },
            ],
            vec![],
            Effect::draw(1),
        ).with_text("{2}, {T}, Put a page counter on this artifact: Draw a card."))
        .with_ability(Ability::triggered_if(
            Trigger::counters_put(ObjectFilter::attached_self(), named("page"), Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("page")),
                },
                n: 4,
            },
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    Effect::gain_life(4),
                ),
            ]),
        ).with_text("When there are four or more page counters on this artifact, exile it. If you do, you gain 4 life."))
}
