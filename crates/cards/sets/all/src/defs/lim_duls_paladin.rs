use crate::helpers::*;
use crate::ids::LIM_DULS_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Lim-Dûl's Paladin: Trample
// At the beginning of your upkeep, you may discard a card. If you don't, sacrifice this creature and draw a card.
// Whenever this creature becomes blocked, it gets +6/+3 until end of turn.
// Whenever this creature attacks and isn't blocked, it assigns no combat damage this turn and defending player loses 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIM_DULS_PALADIN,"Lim-Dûl's Paladin","{2}{B}{R}",&["Human","Knight"],0,3)
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Discard { count: 1 }, then: None, otherwise: Some(Box::new(Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::draw(1)]))) }).with_text("At the beginning of your upkeep, you may discard a card. If you don't, sacrifice this creature and draw a card."))
.with_ability(Ability::triggered(Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: false, by: None }, vec![], Effect::pump_self(6, 3)).with_text("Whenever this creature becomes blocked, it gets +6/+3 until end of turn."))
.with_ability(Ability::triggered(Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()), vec![], Effect::seq(vec![Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage), lose(4, PlayerRef::DefendingPlayer)])).with_text("Whenever this creature attacks and isn't blocked, it assigns no combat damage this turn and defending player loses 4 life."))
}
