use crate::ids::GLINT_SLEEVE_ARTISAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Glint-Sleeve Artisan: Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLINT_SLEEVE_ARTISAN,
        "Glint-Sleeve Artisan",
        "{2}{W}",
        &["Dwarf", "Artificer"],
        2,
        2,
    )
    .with_ability(Ability::fabricate(1))
}
