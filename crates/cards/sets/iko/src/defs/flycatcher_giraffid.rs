use crate::ids::FLYCATCHER_GIRAFFID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Flycatcher Giraffid: This creature enters with your choice of a reach counter or a vigilance counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLYCATCHER_GIRAFFID,
        "Flycatcher Giraffid",
        "{4}{G}",
        &["Antelope", "Lizard"],
        3,
        5,
    )
    // Rules 614.1c / 614.12 / 122.1b: chosen as it enters.
    .with_ability(Ability::enters_with_counter_choice(
        vec![
            CounterKind::Named("reach".into()),
            CounterKind::Named("vigilance".into()),
        ],
        1,
    ))
}
