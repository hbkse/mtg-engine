use crate::ids::DISPLACED_DINOSAURS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Displaced Dinosaurs: As a historic permanent you control enters, it becomes a 7/7 Dinosaur creature in addition to its other types. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISPLACED_DINOSAURS,
        "Displaced Dinosaurs",
        "{5}{G}{G}",
        &["Dinosaur"],
        7,
        7,
    )
    // Rules 614.1c / 614.12: it enters as a 7/7 Dinosaur creature, and stays
    // one.
    .with_ability(Ability::Static(StaticAbility::EntersAs {
        filter: ObjectFilter::permanent().you_control().historic(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            add_subtypes: vec!["Dinosaur".into()],
            set_base_pt: Some((7, 7)),
            ..Default::default()
        },
    }))
}
