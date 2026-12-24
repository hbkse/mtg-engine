use crate::helpers::*;
use crate::ids::HEROES_BANE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Heroes' Bane: This creature enters with four +1/+1 counters on it. {2}{G}{G}: Put X +1/+1 counters on this creature, where X is its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEROES_BANE, "Heroes' Bane", "{3}{G}{G}", &["Hydra"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(4),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}{G}")],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{2}{G}{G}: Put X +1/+1 counters on this creature, where X is its power."),
        )
}
