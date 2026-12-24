use crate::helpers::*;
use crate::ids::WEAPONS_VENDOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Weapons Vendor: When this creature enters, draw a card.
// At the beginning of combat on your turn, if you control an Equipment, you may pay {1}. When you do, attach target Equipment you control to target creature you control.
pub fn card() -> CardDefinition {
    let equipment = || ObjectFilter::permanent().subtype("Equipment").you_control();
    CardDefinition::creature(
        WEAPONS_VENDOR,
        "Weapons Vendor",
        "{3}{W}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1))
            .with_text("When this creature enters, draw a card."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            control_at_least(equipment(), 1),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rule 603.12: a reflexive trigger, its targets chosen as it
                // goes on the stack.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![
                        TargetSpec::object(equipment()),
                        TargetSpec::creature().you_control().separate_word(),
                    ],
                    effect: Box::new(Effect::Attach {
                        what: Objects::Target(0),
                        to: Objects::Target(1),
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, if you control an Equipment, you may pay {1}. When you do, attach target Equipment you control to target creature you control."),
    )
}
