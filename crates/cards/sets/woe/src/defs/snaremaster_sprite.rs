use crate::helpers::*;
use crate::ids::SNAREMASTER_SPRITE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Snaremaster Sprite: Flying
// When this creature enters, you may pay {2}. When you do, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNAREMASTER_SPRITE,
        "Snaremaster Sprite",
        "{U}",
        &["Faerie", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Rule 603.12: a reflexive trigger, its target chosen as it's
            // put on the stack.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                    effect: Box::new(tap_and_stun(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may pay {2}. When you do, tap target creature an opponent controls and put a stun counter on it."),
    )
}
