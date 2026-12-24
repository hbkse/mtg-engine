use crate::helpers::*;
use crate::ids::TAEKO_THE_PATIENT_AVALANCHE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Taeko, the Patient Avalanche: Taeko enters tapped.
// Whenever another creature you control leaves the battlefield, if it didn't die, scry 1 and put a +1/+1 counter on Taeko.
// Whenever Taeko attacks, you may pay {U/B}. When you do, target attacking creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAEKO_THE_PATIENT_AVALANCHE,
        "Taeko, the Patient Avalanche",
        "{3}{U}",
        &["Turtle", "Ninja"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::enters_tapped())
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield_without_dying(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![Effect::scry(1), plus_one_counter(Objects::This)]),
        )
        .with_text("Whenever another creature you control leaves the battlefield, if it didn't die, scry 1 and put a +1/+1 counter on Taeko."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{U/B}"),
                    life: 0,
                },
                then: Some(Box::new(
                    // Rule 603.12: a reflexive trigger, its targets chosen as it triggers.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                        effect: Box::new(Effect::restrict(
                            Objects::Target(0),
                            Restriction::CantBeBlocked,
                        )),
                    },
                )),
                otherwise: None,
            },
        )
        .with_text("Whenever Taeko attacks, you may pay {U/B}. When you do, target attacking creature can't be blocked this turn."),
    )
}
