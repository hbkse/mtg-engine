use crate::helpers::*;
use crate::ids::SYR_ALIN_THE_LIONS_CLAW;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Syr Alin, the Lion's Claw: First strike. Whenever Syr Alin attacks, other creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYR_ALIN_THE_LIONS_CLAW,
        "Syr Alin, the Lion's Claw",
        "{3}{W}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::Matching(creatures_you_control().other()),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        })
        .with_text(
            "Whenever Syr Alin attacks, other creatures you control get +1/+1 until end of turn.",
        ),
    )
}
