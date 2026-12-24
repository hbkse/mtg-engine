use crate::ids::HELICA_GLIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Helica Glider: This creature enters with your choice of a flying counter or a first strike counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELICA_GLIDER,
        "Helica Glider",
        "{2}{W}",
        &["Nightmare", "Squirrel"],
        2,
        2,
    )
    // Rules 614.1c / 614.12 / 122.1b: chosen as it enters.
    .with_ability(Ability::enters_with_counter_choice(
        vec![
            CounterKind::Named("flying".into()),
            CounterKind::Named("first strike".into()),
        ],
        1,
    ))
}
