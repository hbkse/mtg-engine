use crate::ids::GRIMDANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Grimdancer: This creature enters with your choice of two different counters on it from among menace, deathtouch, and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIMDANCER, "Grimdancer", "{1}{B}{B}", &["Nightmare"], 3, 3)
        // Rules 614.1c / 614.12 / 122.1b: chosen as it enters.
        .with_ability(Ability::enters_with_counter_choice(
            vec![
                CounterKind::Named("menace".into()),
                CounterKind::Named("deathtouch".into()),
                CounterKind::Named("lifelink".into()),
            ],
            2,
        ))
}
