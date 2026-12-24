use crate::helpers::*;
use crate::ids::LIVING_HIVE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Living Hive: Trample
// Whenever this creature deals combat damage to a player, create that many 1/1 green Insect creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIVING_HIVE, "Living Hive", "{6}{G}{G}", &["Elemental", "Insect"], 6, 6)
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::create_tokens_for(PlayerRef::Controller, token("mrd", token_ids::INSECT_1_1_GREEN), Amount::EventAmount)).with_text("Whenever this creature deals combat damage to a player, create that many 1/1 green Insect creature tokens."))
}
