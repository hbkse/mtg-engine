use crate::ids::TERRITORIAL_DISPUTE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Territorial Dispute: At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a land.
// Players can't play lands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TERRITORIAL_DISPUTE, "Territorial Dispute", "{4}{R}{R}")
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Sacrifice { filter: ObjectFilter::permanent().with_type(CardType::Land).you_control() },
        then: None,
        otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
    }).with_text("At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a land."))
    .with_ability(Ability::Static(StaticAbility::cant_play_lands(Who::Any)))
}
