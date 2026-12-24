use crate::ids::SHISATO_WHISPERING_HUNTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Shisato, Whispering Hunter: At the beginning of your upkeep, sacrifice a Snake.
// Whenever Shisato deals combat damage to a player, that player skips their next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHISATO_WHISPERING_HUNTER, "Shisato, Whispering Hunter", "{3}{G}", &["Snake", "Warrior"], 2, 2)
.legendary()
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PlayerSacrifices { player: PlayerRef::Controller, filter: ObjectFilter::permanent().subtype("Snake"), count: Amount::Fixed(1) }).with_text("At the beginning of your upkeep, sacrifice a Snake."))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::SkipNextStep { player: PlayerRef::Triggering, step: Step::Untap }).with_text("Whenever Shisato deals combat damage to a player, that player skips their next untap step."))
}
