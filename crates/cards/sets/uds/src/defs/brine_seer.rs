use crate::helpers::*;
use crate::ids::BRINE_SEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Brine Seer: {2}{U}, {T}: Reveal any number of blue cards in your hand. Counter target spell unless its controller pays {1} for each card revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRINE_SEER, "Brine Seer", "{3}{U}", &["Human", "Wizard"], 1, 1)
.with_ability(Ability::activated(vec![mana("{2}{U}"), Cost::Tap], vec![TargetSpec::spell()], Effect::seq(vec![reveal_any_number(cards_of(Color::Blue)), Effect::PayOrElse { payer: PlayerRef::ControllerOfTarget(0), cost: ResolutionCost::ManaAmount { amount: cards_revealed() }, then: None, otherwise: Some(Box::new(Effect::counter(0))) }])).with_text("{2}{U}, {T}: Reveal any number of blue cards in your hand. Counter target spell unless its controller pays {1} for each card revealed this way."))
}
