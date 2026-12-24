use crate::helpers::*;
use crate::ids::EDGARS_AWAKENING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Edgar's Awakening: Return target creature card from your graveyard to the battlefield.
// When you discard this card, you may pay {B}. When you do, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EDGARS_AWAKENING, "Edgar's Awakening", "{3}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::DiscardThis,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                        effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                    })),
                    otherwise: None,
                },
            )
            .with_text("When you discard this card, you may pay {B}. When you do, return target creature card from your graveyard to your hand."),
        )
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
}
