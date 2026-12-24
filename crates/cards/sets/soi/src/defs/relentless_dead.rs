use crate::helpers::*;
use crate::ids::RELENTLESS_DEAD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Relentless Dead: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature dies, you may pay {B}. If you do, return it to its owner's hand.
// When this creature dies, you may pay {X}. If you do, return another target Zombie creature card with mana value X from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RELENTLESS_DEAD, "Relentless Dead", "{B}{B}", &["Zombie"], 2, 2)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("When this creature dies, you may pay {B}. If you do, return it to its owner's hand."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature)
                        .subtype("Zombie")
                        .other(),
                )],
                // Rule 118.12: X is the target's mana value.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::ManaAmount {
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::ManaValue,
                        },
                    },
                    then: Some(Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    })),
                    otherwise: None,
                },
            )
            .with_text("When this creature dies, you may pay {X}. If you do, return another target Zombie creature card with mana value X from your graveyard to the battlefield."),
        )
}
