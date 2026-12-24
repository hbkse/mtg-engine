use crate::ids::HELLKITE_HATCHLING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Hellkite Hatchling: Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)
// This creature has flying and trample if it devoured a creature.
pub fn card() -> CardDefinition {
    let devoured = || Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Devoured(ObjectFilter::creature()),
        },
        n: 1,
    };
    let grant = |k: Keyword| {
        Ability::as_long_as(
            devoured(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(k)),
            },
        )
    };
    CardDefinition::creature(
        HELLKITE_HATCHLING,
        "Hellkite Hatchling",
        "{2}{R}{G}",
        &["Dragon"],
        2,
        2,
    )
    .with_ability(Ability::devour(1))
    .with_ability(grant(Keyword::Flying))
    .with_ability(grant(Keyword::Trample))
}
