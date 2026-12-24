use crate::helpers::*;
use crate::ids::ENSIGN_HARRY_KIM_OPERATIONS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Ensign Harry Kim, Operations: Whenever another creature you control enters, if it has greater power than Ensign Kim, put a +1/+1 counter on Ensign Kim.
// {2}, Remove two +1/+1 counters from among creatures you control: Draw a card.
pub fn card() -> CardDefinition {
    let power = |of: Objects| {
        Box::new(Amount::Quantity {
            of,
            what: Quantity::Power,
        })
    };
    CardDefinition::creature(
        ENSIGN_HARRY_KIM_OPERATIONS,
        "Ensign Harry Kim, Operations",
        "{1}{W}",
        &["Human", "Officer"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        // Rule 603.4: an intervening "if" clause; the difference is at
        // least 1.
        Ability::triggered_if(
            another_creature_enters(),
            Condition::AmountAtLeast {
                amount: Amount::Minus(power(Objects::Triggering), power(Objects::This)),
                n: 1,
            },
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another creature you control enters, if it has greater power than Ensign Kim, put a +1/+1 counter on Ensign Kim."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, 2),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Remove two +1/+1 counters from among creatures you control: Draw a card."),
    )
}
