use crate::helpers::*;
use crate::ids::DRUIDS_CALL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Druid's Call: Enchant creature
// Whenever enchanted creature is dealt damage, its controller creates that many 1/1 green Squirrel creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DRUIDS_CALL, "Druid's Call", "{1}{G}", ObjectFilter::creature())
    .with_ability(Ability::triggered(Trigger::dealt_damage(ObjectFilter::attached()), vec![], Effect::create_tokens_for(PlayerRef::ControllerOf(That::Triggering), token("pcy", token_ids::SQUIRREL), Amount::EventAmount)).with_text("Whenever enchanted creature is dealt damage, its controller creates that many 1/1 green Squirrel creature tokens."))
}
