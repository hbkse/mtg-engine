use crate::helpers::*;
use crate::ids::VEILED_APPARITION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Veiled Apparition: When an opponent casts a spell, if this permanent is an enchantment, it becomes a 3/3 Illusion creature with flying and "At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VEILED_APPARITION, "Veiled Apparition", "{1}{U}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell()), becomes_creature(3, 3, &["Illusion"], vec![Ability::Keyword(Keyword::Flying), Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Mana { mana: cost("{1}{U}"), life: 0 }, then: None, otherwise: Some(Box::new(Effect::sacrifice(Objects::This))) }).with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.")]), "When an opponent casts a spell, if this permanent is an enchantment, it becomes a 3/3 Illusion creature with flying and \"At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.\""))
}
