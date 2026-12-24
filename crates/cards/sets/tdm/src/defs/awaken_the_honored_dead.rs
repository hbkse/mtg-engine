use crate::helpers::*;
use crate::ids::AWAKEN_THE_HONORED_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::{Creature, Land};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Awaken the Honored Dead: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy target nonland permanent.
// II — Mill three cards.
// III — You may discard a card. When you do, return target creature or land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::saga(AWAKEN_THE_HONORED_DEAD, "Awaken the Honored Dead", "{B}{G}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(nonland_permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I — Destroy target nonland permanent."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
            )
            .with_text("II — Mill three cards."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .any_type(&[Creature, Land]),
                        )],
                        effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                    })),
                    otherwise: None,
                },
            )
            .with_text("III — You may discard a card. When you do, return target creature or land card from your graveyard to your hand."),
        )
}
