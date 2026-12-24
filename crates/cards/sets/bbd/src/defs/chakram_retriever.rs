use crate::ids::CHAKRAM_RETRIEVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chakram Retriever: Partner with Chakram Slinger (When this creature enters, target player may put Chakram Slinger into their hand from their library, then shuffle.)
// Whenever you cast a spell during your turn, untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAKRAM_RETRIEVER,
        "Chakram Retriever",
        "{4}{U}",
        &["Elemental", "Dog"],
        2,
        4,
    )
    // Rule 702.124j.
    .partner_with("Chakram Slinger")
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::you_cast(ObjectFilter::spell())),
                condition: Condition::YourTurn,
            },
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever you cast a spell during your turn, untap target creature."),
    )
}
