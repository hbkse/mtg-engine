use crate::ids::BOOT_NIPPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Boot Nipper: This creature enters with your choice of a deathtouch counter or a lifelink counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOOT_NIPPER, "Boot Nipper", "{1}{B}", &["Beast"], 2, 1)
        // Rules 614.1c / 614.12 / 122.1b: chosen as it enters.
        .with_ability(Ability::enters_with_counter_choice(
            vec![
                CounterKind::Named("deathtouch".into()),
                CounterKind::Named("lifelink".into()),
            ],
            1,
        ))
}
