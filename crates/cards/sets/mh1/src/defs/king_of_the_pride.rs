use crate::ids::KING_OF_THE_PRIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// King of the Pride: Other Cats you control get +2/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KING_OF_THE_PRIDE,
        "King of the Pride",
        "{2}{W}",
        &["Cat"],
        2,
        1,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Cat")
            .you_control()
            .other(),
        2,
        1,
    ))
}
