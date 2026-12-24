use crate::helpers::*;
use crate::ids::GLORIFIER_OF_SUFFERING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Glorifier of Suffering: When this creature enters, you may sacrifice another creature or artifact. When you do, put a +1/+1 counter on each of up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORIFIER_OF_SUFFERING,
        "Glorifier of Suffering",
        "{2}{W}",
        &["Vampire", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: artifact_or_creature().other(),
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                effect: Box::new(plus_one_counter_on(Objects::EachTarget)),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice another creature or artifact. When you do, put a +1/+1 counter on each of up to two target creatures."),
    )
}
