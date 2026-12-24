use crate::helpers::*;
use crate::ids::CURIOUS_FORAGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Curious Forager: When this creature enters, you may forage. When you do, return target permanent card from your graveyard to your hand. (To forage, exile three cards from your graveyard or sacrifice a Food.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURIOUS_FORAGER,
        "Curious Forager",
        "{2}{G}",
        &["Squirrel", "Druid"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Forage,
                // Rule 603.12: the reflexive trigger chooses its target
                // after the forage was paid.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        permanent_card(FilterZone::Graveyard).you_own(),
                    )],
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may forage. When you do, return target permanent card from your graveyard to your hand."),
    )
}
