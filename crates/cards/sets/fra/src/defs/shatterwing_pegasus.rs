use crate::helpers::*;
use crate::ids::SHATTERWING_PEGASUS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Shatterwing Pegasus: Flying
// {4}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHATTERWING_PEGASUS,
        "Shatterwing Pegasus",
        "{2}{W}",
        &["Pegasus"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}")],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{4}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
