use crate::helpers::*;
use crate::ids::JAZAL_GOLDMANE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jazal Goldmane: First strike. {3}{W}{W}: Attacking creatures you control get +X/+X until end of turn, where X is the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JAZAL_GOLDMANE,
        "Jazal Goldmane",
        "{2}{W}{W}",
        &["Cat", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::activated(
        vec![mana("{3}{W}{W}")],
        vec![],
        Effect::Pump {
            what: Objects::Matching(creatures_you_control().attacking()),
            power: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().attacking()),
                what: Aggregate::Count,
            },
            toughness: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().attacking()),
                what: Aggregate::Count,
            },
        },
    ).with_text("{3}{W}{W}: Attacking creatures you control get +X/+X until end of turn, where X is the number of attacking creatures."))
}
