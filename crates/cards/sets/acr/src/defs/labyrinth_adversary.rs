use crate::helpers::*;
use crate::ids::LABYRINTH_ADVERSARY;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Labyrinth Adversary: Trample (This creature can deal excess combat damage to the player it's attacking.)
// Whenever you attack, you may pay {1}{R}. When you do, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LABYRINTH_ADVERSARY,
        "Labyrinth Adversary",
        "{3}{R}",
        &["Minotaur"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            // Rule 603.12: the target is chosen after paying.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(Effect::restrict(Objects::Target(0), Restriction::CantBlock)),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you attack, you may pay {1}{R}. When you do, target creature can't block this turn."),
    )
}
