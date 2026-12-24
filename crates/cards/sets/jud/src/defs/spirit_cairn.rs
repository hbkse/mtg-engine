use crate::helpers::*;
use crate::ids::SPIRIT_CAIRN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Spirit Cairn: Whenever a player discards a card, you may pay {W}. If you do, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPIRIT_CAIRN, "Spirit Cairn", "{2}{W}")
    .with_ability(Ability::triggered(Trigger::discards(Who::Any), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: mana_to_pay("{W}"), then: Some(Box::new(Effect::create_tokens(token("dka", token_ids::SPIRIT_1_1_WHITE_FLYING), 1))), otherwise: None }).with_text("Whenever a player discards a card, you may pay {W}. If you do, create a 1/1 white Spirit creature token with flying."))
}
