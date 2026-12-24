use crate::ids::WEAPONCRAFT_ENTHUSIAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Weaponcraft Enthusiast: Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless Servo artifact creature tokens.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEAPONCRAFT_ENTHUSIAST,
        "Weaponcraft Enthusiast",
        "{2}{B}",
        &["Aetherborn", "Artificer"],
        0,
        1,
    )
    .with_ability(Ability::fabricate(2))
}
