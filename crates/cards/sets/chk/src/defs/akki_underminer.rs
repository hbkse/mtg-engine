use crate::ids::AKKI_UNDERMINER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Akki Underminer: Whenever this creature deals combat damage to a player, that player sacrifices a permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKKI_UNDERMINER, "Akki Underminer", "{3}{R}", &["Goblin", "Rogue", "Shaman"], 1, 1)
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::PlayerSacrifices { player: PlayerRef::Triggering, filter: ObjectFilter::permanent(), count: Amount::Fixed(1) }).with_text("Whenever this creature deals combat damage to a player, that player sacrifices a permanent of their choice."))
}
