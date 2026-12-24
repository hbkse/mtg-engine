use crate::ids::WINGFOLD_PTERON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Wingfold Pteron: This creature enters with your choice of a flying counter or a hexproof counter on it. (A creature with hexproof can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINGFOLD_PTERON,
        "Wingfold Pteron",
        "{5}{U}",
        &["Dinosaur"],
        3,
        6,
    )
    // Rules 614.1c / 614.12 / 122.1b: chosen as it enters.
    .with_ability(Ability::enters_with_counter_choice(
        vec![
            CounterKind::Named("flying".into()),
            CounterKind::Named("hexproof".into()),
        ],
        1,
    ))
}
