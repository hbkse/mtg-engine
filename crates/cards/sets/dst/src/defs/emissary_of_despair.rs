use crate::helpers::*;
use crate::ids::EMISSARY_OF_DESPAIR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Emissary of Despair: Flying
// Whenever this creature deals combat damage to a player, that player loses 1 life for each artifact they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMISSARY_OF_DESPAIR, "Emissary of Despair", "{1}{B}{B}", &["Spirit"], 2, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::LoseLife { player: PlayerRef::Triggering, amount: count(artifact().triggering_player_controls()) }).with_text("Whenever this creature deals combat damage to a player, that player loses 1 life for each artifact they control."))
}
