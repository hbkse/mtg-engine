use crate::ids::GREATER_HARVESTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Greater Harvester: At the beginning of your upkeep, sacrifice a permanent.
// Whenever this creature deals combat damage to a player, that player sacrifices two permanents of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GREATER_HARVESTER, "Greater Harvester", "{2}{B}{B}{B}", &["Horror"], 5, 6)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PlayerSacrifices { player: PlayerRef::Controller, filter: ObjectFilter::permanent(), count: Amount::Fixed(1) }).with_text("At the beginning of your upkeep, sacrifice a permanent."))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::PlayerSacrifices { player: PlayerRef::Triggering, filter: ObjectFilter::permanent(), count: Amount::Fixed(2) }).with_text("Whenever this creature deals combat damage to a player, that player sacrifices two permanents of their choice."))
}
