use crate::helpers::*;
use crate::ids::EMISSARY_OF_HOPE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Emissary of Hope: Flying
// Whenever this creature deals combat damage to a player, you gain 1 life for each artifact that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMISSARY_OF_HOPE, "Emissary of Hope", "{1}{W}{W}", &["Spirit"], 2, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::GainLife { player: PlayerRef::Controller, amount: count(artifact().triggering_player_controls()) }).with_text("Whenever this creature deals combat damage to a player, you gain 1 life for each artifact that player controls."))
}
