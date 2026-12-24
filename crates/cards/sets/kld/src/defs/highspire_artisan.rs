use crate::ids::HIGHSPIRE_ARTISAN;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;

// Highspire Artisan: Reach (This creature can block creatures with flying.)
// Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGHSPIRE_ARTISAN,
        "Highspire Artisan",
        "{2}{G}",
        &["Elf", "Artificer"],
        0,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::fabricate(1))
}
