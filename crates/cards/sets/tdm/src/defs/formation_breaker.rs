use crate::helpers::*;
use crate::ids::FORMATION_BREAKER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::{Amount, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Formation Breaker: Creatures with power less than this creature's power can't block it.
// As long as you control a creature with a counter on it, this creature gets +1/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORMATION_BREAKER,
        "Formation Breaker",
        "{1}{G}",
        &["Beast"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Rule 509.1b: power below this creature's power, as it is now.
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(
            Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                -1,
            ),
        )),
    }))
    .with_ability(self_static(
        you_control_one(creatures_you_control().with_any_counter()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(2),
        },
    ))
}
