use crate::helpers::*;
use crate::ids::SPELLBOOK_VENDOR;
use crate::token_ids::SORCERER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Spellbook Vendor: Vigilance
// At the beginning of combat on your turn, you may pay {1}. When you do, create a Sorcerer Role token attached to target creature you control. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1 and has "Whenever this creature attacks, scry 1.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLBOOK_VENDOR,
        "Spellbook Vendor",
        "{1}{W}",
        &["Human", "Peasant"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            // Rule 603.12: a reflexive trigger, its target chosen as it's
            // put on the stack.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                    effect: Box::new(create_role(SORCERER, Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {1}. When you do, create a Sorcerer Role token attached to target creature you control."),
    )
}
