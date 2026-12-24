use crate::ids::GENERAL_TRAAG_HEART_OF_STONE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// General Traag, Heart of Stone: Trample
// When General Traag enters, you may sacrifice another artifact. When you do, General Traag deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENERAL_TRAAG_HEART_OF_STONE,
        "General Traag, Heart of Stone",
        "{3}{R}{R}",
        &["Elemental", "Soldier"],
        4,
        3,
    )
    .also_type(Artifact)
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent()
                    .with_type(Artifact)
                    .you_control()
                    .other(),
            },
            // Rule 603.12: a reflexive trigger.
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature()],
                effect: Box::new(Effect::damage(4, 0)),
            })),
            otherwise: None,
        })
        .with_text("When General Traag enters, you may sacrifice another artifact. When you do, General Traag deals 4 damage to target creature."),
    )
}
