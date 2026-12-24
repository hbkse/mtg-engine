use crate::helpers::*;
use crate::ids::BOUNDING_FELIDAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bounding Felidar: Whenever this creature attacks while saddled, put a +1/+1 counter on each other creature you control. You gain 1 life for each of those creatures.
// Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOUNDING_FELIDAR,
        "Bounding Felidar",
        "{5}{W}",
        &["Cat", "Beast", "Mount"],
        4,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Matching(creatures_you_control().other())),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control().other()),
                        what: mtg_engine_core::effect::Aggregate::Count,
                    },
                },
            ]),
        )
        .with_text("Whenever this creature attacks while saddled, put a +1/+1 counter on each other creature you control. You gain 1 life for each of those creatures."),
    )
    .with_ability(Ability::saddle(2))
}
