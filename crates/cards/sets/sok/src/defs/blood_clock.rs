use crate::ids::BLOOD_CLOCK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Blood Clock: At the beginning of each player's upkeep, that player returns a permanent they control to its owner's hand unless they pay 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLOOD_CLOCK, "Blood Clock", "{4}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::ForEachPlayer { players: PlayerRef::Triggering, effect: Box::new(Effect::PayOrElse { payer: PlayerRef::ThatPlayer, cost: ResolutionCost::Life { amount: Amount::Fixed(2) }, then: None, otherwise: Some(Box::new(Effect::seq(vec![
    Effect::choose_objects(PlayerRef::ThatPlayer, ObjectFilter::permanent().controlled_by_that_player(), 1).named("chosen"),
    Effect::ReturnToHand(Objects::named("chosen")),
]))) }) }).with_text("At the beginning of each player's upkeep, that player returns a permanent they control to its owner's hand unless they pay 2 life."))
}
