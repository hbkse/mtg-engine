use crate::helpers::*;
use crate::ids::THE_SKULLSPORE_NEXUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Skullspore Nexus: This spell costs {X} less to cast, where X is the greatest power among creatures you control.
// Whenever one or more nontoken creatures you control die, create a green Fungus Dinosaur creature token with base power and toughness each equal to the total power of those creatures.
// {2}, {T}: Double target creature's power until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_SKULLSPORE_NEXUS, "The Skullspore Nexus", "{6}{G}{G}")
        .legendary()
        .with_ability(Ability::CostsLessBy(Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::creature().you_control()),
            what: Aggregate::GreatestPower,
        }))
        .with_ability(
            // Rule 603.2c: once for the creatures that died together; their
            // power as they last existed (608.2h).
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::dies(
                    ObjectFilter::creature().you_control().token(false),
                )),
                vec![],
                Effect::sized_tokens(
                    token("lci", token_ids::FUNGUS_DINOSAUR),
                    Amount::Fixed(1),
                    Amount::Aggregate {
                        over: Objects::named("them"),
                        what: Aggregate::TotalPowerAsLastExisted,
                    },
                ),
            )
            .with_text("Whenever one or more nontoken creatures you control die, create a green Fungus Dinosaur creature token with base power and toughness each equal to the total power of those creatures."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::double_power(Objects::Target(0)),
            )
            .with_text("{2}, {T}: Double target creature's power until end of turn."),
        )
}
