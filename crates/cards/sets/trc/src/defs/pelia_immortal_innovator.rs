use crate::ids::PELIA_IMMORTAL_INNOVATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pelia, Immortal Innovator: When Pelia enters, return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PELIA_IMMORTAL_INNOVATOR,
        "Pelia, Immortal Innovator",
        "{3}{U}",
        &["Lanthanite", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When Pelia enters, return target creature an opponent controls to its owner's hand.",
        ),
    )
}
