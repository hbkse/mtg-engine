use crate::ids::VISIONARY_AUGMENTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Visionary Augmenter: Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless Servo artifact creature tokens.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VISIONARY_AUGMENTER,
        "Visionary Augmenter",
        "{2}{W}{W}",
        &["Dwarf", "Artificer"],
        2,
        1,
    )
    .with_ability(Ability::fabricate(2))
}
