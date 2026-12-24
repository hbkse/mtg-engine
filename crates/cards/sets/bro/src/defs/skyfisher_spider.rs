use crate::helpers::*;
use crate::ids::SKYFISHER_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Skyfisher Spider: Reach
// When this creature enters, you may sacrifice another creature. When you do, destroy target nonland permanent.
// When this creature dies, you may gain 1 life for each creature card in your graveyard. If you do, exile this card from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYFISHER_SPIDER,
        "Skyfisher Spider",
        "{2}{B}{G}",
        &["Spider"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(nonland_permanent())],
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice another creature. When you do, destroy target nonland permanent."),
    )
    .with_ability(
        Ability::when_dies(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(creature_card_in_your_graveyard()),
                },
                Effect::exile(Objects::This),
            ])),
        })
        .with_text("When this creature dies, you may gain 1 life for each creature card in your graveyard. If you do, exile this card from your graveyard."),
    )
}
