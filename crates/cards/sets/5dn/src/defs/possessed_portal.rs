use crate::ids::POSSESSED_PORTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Possessed Portal: If a player would draw a card, that player skips that draw instead.
// At the beginning of each end step, each player sacrifices a permanent of their choice unless they discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POSSESSED_PORTAL, "Possessed Portal", "{8}")
// Rules 614.10, 121.6: skipping the draw is doing nothing instead.
.with_ability(Ability::Static(StaticAbility::Replace { event: ProposedEvent::Draw { who: Who::Any, condition: None, already_drawn: 0 }, instead: Instead::Effect(Box::new(Effect::seq(vec![]))) }))
.with_ability(Ability::triggered(Trigger::step_begins(Step::End, Who::Any), vec![], Effect::ForEachPlayer { players: PlayerRef::EachPlayer, effect: Box::new(Effect::PayOrElse { payer: PlayerRef::ThatPlayer, cost: ResolutionCost::Discard { count: 1 }, then: None, otherwise: Some(Box::new(Effect::PlayerSacrifices { player: PlayerRef::ThatPlayer, filter: ObjectFilter::permanent(), count: Amount::Fixed(1) })) }) }).with_text("At the beginning of each end step, each player sacrifices a permanent of their choice unless they discard a card."))
}
