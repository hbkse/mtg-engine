use crate::ids::WHITE_LOTUS_REINFORCEMENTS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// White Lotus Reinforcements: Vigilance
// Other Allies you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHITE_LOTUS_REINFORCEMENTS,
        "White Lotus Reinforcements",
        "{1}{G}{W}",
        &["Human", "Soldier", "Ally"],
        2,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .subtype("Ally")
            .you_control()
            .other(),
        1,
        1,
    ))
}
