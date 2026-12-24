use crate::helpers::*;
use crate::ids::RUTHLESS_LAWBRINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ruthless Lawbringer: When this creature enters, you may sacrifice another creature. When you do, destroy target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUTHLESS_LAWBRINGER,
        "Ruthless Lawbringer",
        "{1}{W}{B}",
        &["Vampire", "Assassin"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::creature().other(),
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(nonland_permanent())],
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice another creature. When you do, destroy target nonland permanent."),
    )
}
