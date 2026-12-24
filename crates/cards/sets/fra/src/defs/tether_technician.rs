use crate::ids::TETHER_TECHNICIAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tether Technician: Reach. When this creature enters, you may discard a card. When you do, this creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TETHER_TECHNICIAN,
        "Tether Technician",
        "{4}{R}",
        &["Minotaur", "Artificer"],
        4,
        5,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: mtg_engine_core::effect::ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_target()],
                effect: Box::new(Effect::damage(2, 0)),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may discard a card. When you do, this creature deals 2 damage to any target."),
    )
}
