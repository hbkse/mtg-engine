use crate::ids::ALABORN_ZEALOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Alaborn Zealot: When this creature blocks a creature, destroy both creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABORN_ZEALOT,
        "Alaborn Zealot",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().among(Objects::Triggering),
                ObjectFilter::creature().among(Objects::TriggeringOther),
            ]))),
        )
        .with_text("When this creature blocks a creature, destroy both creatures."),
    )
}
