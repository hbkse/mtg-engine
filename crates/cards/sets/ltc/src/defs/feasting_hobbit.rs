use crate::ids::FEASTING_HOBBIT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Feasting Hobbit: Devour Food 3 (As this creature enters, you may sacrifice any number of Foods. It enters with three times that many +1/+1 counters on it.)
// Creatures with power less than this creature's power can't block it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEASTING_HOBBIT,
        "Feasting Hobbit",
        "{1}{G}",
        &["Halfling", "Citizen"],
        2,
        2,
    )
    // Rule 702.82c: devour [quality].
    .with_ability(Ability::devour_quality(
        ObjectFilter::permanent().subtype("Food"),
        3,
    ))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(
            Amount::Minus(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                Box::new(Amount::Fixed(1)),
            ),
        )),
    }))
}
