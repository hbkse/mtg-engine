use crate::helpers::*;
use crate::ids::EYES_OF_THE_WATCHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;

// Eyes of the Watcher: Whenever you cast an instant or sorcery spell, you may pay {1}. If you do, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EYES_OF_THE_WATCHER, "Eyes of the Watcher", "{2}{U}")
.with_ability(Ability::triggered(you_cast_instant_or_sorcery(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Mana { mana: cost("{1}"), life: 0 }, then: Some(Box::new(Effect::scry(2))), otherwise: None }).with_text("Whenever you cast an instant or sorcery spell, you may pay {1}. If you do, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)"))
}
