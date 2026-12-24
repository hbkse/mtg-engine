use crate::ids::WELL_OF_LOST_DREAMS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;

// Well of Lost Dreams: Whenever you gain life, you may pay {X}, where X is less than or equal to the amount of life you gained. If you do, draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WELL_OF_LOST_DREAMS, "Well of Lost Dreams", "{4}")
.with_ability(Ability::triggered(Trigger::gains_life(Who::You, false), vec![], Effect::seq(vec![
    Effect::ChooseNumber { min: 0, max: Some(Amount::EventAmount) },
    Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::ManaAmount { amount: Amount::ChosenNumber }, then: Some(Box::new(Effect::DrawCards { player: PlayerRef::Controller, count: Amount::ChosenNumber })), otherwise: None },
])).with_text("Whenever you gain life, you may pay {X}, where X is less than or equal to the amount of life you gained. If you do, draw X cards."))
}
