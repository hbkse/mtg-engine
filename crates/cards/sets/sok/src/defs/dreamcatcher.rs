use crate::helpers::*;
use crate::ids::DREAMCATCHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Dreamcatcher: Whenever you cast a Spirit or Arcane spell, you may sacrifice this creature. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAMCATCHER, "Dreamcatcher", "{U}", &["Spirit"], 1, 1)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Sacrifice { filter: ObjectFilter::attached_self() }, then: Some(Box::new(Effect::draw(1))), otherwise: None }).with_text("Whenever you cast a Spirit or Arcane spell, you may sacrifice this creature. If you do, draw a card."))
}
