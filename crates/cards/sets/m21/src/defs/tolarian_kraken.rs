use crate::helpers::*;
use crate::ids::TOLARIAN_KRAKEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Tolarian Kraken: Whenever you draw a card, you may pay {1}. When you do, you may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLARIAN_KRAKEN,
        "Tolarian Kraken",
        "{4}{U}{U}",
        &["Kraken"],
        4,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rule 603.12: a reflexive trigger, its target chosen as it
                // goes on the stack.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::ChoiceOf(vec![
                            Effect::Tap(Objects::Target(0)),
                            Effect::Untap(Objects::Target(0)),
                        ])),
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you draw a card, you may pay {1}. When you do, you may tap or untap target creature."),
    )
}
