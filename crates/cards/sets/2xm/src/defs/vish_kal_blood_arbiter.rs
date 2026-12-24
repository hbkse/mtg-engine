use crate::helpers::*;
use crate::ids::VISH_KAL_BLOOD_ARBITER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Vish Kal, Blood Arbiter: Flying, lifelink
// Sacrifice a creature: Put X +1/+1 counters on Vish Kal, where X is the sacrificed creature's power.
// Remove all +1/+1 counters from Vish Kal: Target creature gets -1/-1 until end of turn for each +1/+1 counter removed this way.
pub fn card() -> CardDefinition {
    let minus_x = || Amount::Scaled(Box::new(Amount::X), -1);
    CardDefinition::creature(VISH_KAL_BLOOD_ARBITER, "Vish Kal, Blood Arbiter", "{4}{W}{B}{B}", &["Vampire"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(creatures_you_control())],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    // Rule 608.2h: its power as it last existed.
                    count: Amount::Quantity {
                        of: Objects::PermanentsPaidForCost,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("Sacrifice a creature: Put X +1/+1 counters on Vish Kal, where X is the sacrificed creature's power."),
        )
        .with_ability(
            // Rule 122.1: X is every one of its counters as it's activated.
            Ability::activated(
                vec![Cost::RemoveXCounters(CounterKind::PlusOnePlusOne)],
                vec![TargetSpec::creature()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: minus_x(),
                    toughness: minus_x(),
                },
            )
            .with_x_is(counters_on_this(CounterKind::PlusOnePlusOne))
            .with_text("Remove all +1/+1 counters from Vish Kal: Target creature gets -1/-1 until end of turn for each +1/+1 counter removed this way."),
        )
}
