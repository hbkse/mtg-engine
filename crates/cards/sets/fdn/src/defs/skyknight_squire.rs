use crate::helpers::*;
use crate::ids::SKYKNIGHT_SQUIRE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Skyknight Squire: Whenever another creature you control enters, put a +1/+1 counter on this creature. As long as this creature has three or more +1/+1 counters on it, it has flying and is a Knight in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYKNIGHT_SQUIRE,
        "Skyknight Squire",
        "{1}{W}",
        &["Cat", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever another creature you control enters, put a +1/+1 counter on this creature.",
        ),
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
            n: 3,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
            n: 3,
        },
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_subtypes: strings(&["Knight"]),
                ..Default::default()
            },
        },
    ))
}
