use crate::ids::BLOATED_PROCESSOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Bloated Processor: Sacrifice another Phyrexian: Put a +1/+1 counter on this creature.
// When this creature dies, incubate X, where X is its power. (Create an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOATED_PROCESSOR,
        "Bloated Processor",
        "{2}{B}",
        &["Phyrexian"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .subtype("Phyrexian")
                    .you_control()
                    .other(),
            )],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Sacrifice another Phyrexian: Put a +1/+1 counter on this creature."),
    )
    // Rule 608.2h: its power as it last existed.
    .with_ability(
        Ability::when_dies(Effect::incubate(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }))
        .with_text("When this creature dies, incubate X, where X is its power."),
    )
}
