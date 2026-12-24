use crate::ids::INSPIRING_VETERAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Inspiring Veteran: Other Knights you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRING_VETERAN,
        "Inspiring Veteran",
        "{R}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Knight")
            .you_control()
            .other(),
        1,
        1,
    ))
}
