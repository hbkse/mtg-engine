use crate::ids::AMBITIOUS_AETHERBORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ambitious Aetherborn: Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBITIOUS_AETHERBORN,
        "Ambitious Aetherborn",
        "{4}{B}",
        &["Aetherborn", "Artificer"],
        4,
        3,
    )
    .with_ability(Ability::fabricate(1))
}
