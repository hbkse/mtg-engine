use crate::helpers::*;
use crate::ids::TRAPJAW_TYRANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trapjaw Tyrant: Enrage — Whenever this creature is dealt damage, exile target creature an opponent controls until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAPJAW_TYRANT,
        "Trapjaw Tyrant",
        "{3}{W}{W}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("Enrage — Whenever this creature is dealt damage, exile target creature an opponent controls until this creature leaves the battlefield."),
    )
}
