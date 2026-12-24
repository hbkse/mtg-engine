use crate::ids::KINJALLIS_SUNWING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Kinjalli's Sunwing: Flying
// Creatures your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINJALLIS_SUNWING,
        "Kinjalli's Sunwing",
        "{2}{W}",
        &["Dinosaur"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::creature().opponent_controls(),
    }))
}
