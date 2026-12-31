use crate::helpers::*;
use crate::ids::LYRA_DAWNBRINGER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lyra Dawnbringer: Flying, first strike, lifelink. Other Angels you control get +1/+1 and have lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYRA_DAWNBRINGER,
        "Lyra Dawnbringer",
        "{3}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying, FirstStrike, Lifelink])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Angel")
            .other(),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Angel")
            .other(),
        Lifelink,
    ))
}
