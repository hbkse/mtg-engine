use crate::ids::FATAL_MUTATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Fatal Mutation: Enchant creature
// When enchanted creature is turned face up, destroy it. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FATAL_MUTATION,
        "Fatal Mutation",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(ObjectFilter::attached())),
            vec![],
            Effect::destroy_no_regeneration(Objects::Triggering),
        )
        .with_text(
            "When enchanted creature is turned face up, destroy it. It can't be regenerated.",
        ),
    )
}
