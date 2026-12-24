use crate::helpers::*;
use crate::ids::PALLID_MYCODERM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pallid Mycoderm: At the beginning of your upkeep, put a spore counter on this creature.
// Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
// Sacrifice a Saproling: Each creature you control that's a Fungus or a Saproling gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALLID_MYCODERM,
        "Pallid Mycoderm",
        "{3}{W}",
        &["Fungus"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            put_counters(Objects::This, named("spore"), 1),
        )
        .with_text("At the beginning of your upkeep, put a spore counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("spore"),
                count: 3,
            }],
            vec![],
            Effect::create_tokens(token("plc", token_ids::SAPROLING), 1),
        )
        .with_text("Remove three spore counters from this creature: Create a 1/1 green Saproling creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Saproling").you_control(),
            )],
            vec![],
            // Rule 611.2c: the creatures as it resolves.
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().any_of(vec![
                    ObjectFilter::creature().subtype("Fungus"),
                    ObjectFilter::creature().subtype("Saproling"),
                ])),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Sacrifice a Saproling: Each creature you control that's a Fungus or a Saproling gets +1/+1 until end of turn."),
    )
}
