use crate::ids::FEROCIOUS_TIGORILLA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Ferocious Tigorilla: This creature enters with your choice of a trample counter or a menace counter on it. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEROCIOUS_TIGORILLA,
        "Ferocious Tigorilla",
        "{3}{R}",
        &["Cat", "Ape"],
        4,
        3,
    )
    // Rules 614.1c / 614.12 / 122.1b: chosen as it enters.
    .with_ability(Ability::enters_with_counter_choice(
        vec![
            CounterKind::Named("trample".into()),
            CounterKind::Named("menace".into()),
        ],
        1,
    ))
}
