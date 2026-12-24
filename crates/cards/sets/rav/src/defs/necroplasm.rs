use crate::helpers::*;
use crate::ids::NECROPLASM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Necroplasm: At the beginning of your upkeep, put a +1/+1 counter on this creature.
// At the beginning of your end step, destroy each creature with mana value equal to the number of +1/+1 counters on this creature.
// Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NECROPLASM, "Necroplasm", "{1}{B}{B}", &["Ooze"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
            )
            .with_text("At the beginning of your upkeep, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().mana_value_amount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    }),
                )),
            )
            .with_text("At the beginning of your end step, destroy each creature with mana value equal to the number of +1/+1 counters on this creature."),
        )
        .with_ability(Ability::dredge(2))
}
