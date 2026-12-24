use crate::helpers::*;
use crate::ids::PATTERN_OF_REBIRTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Pattern of Rebirth: Enchant creature
// When enchanted creature dies, that creature's controller may search their library for a creature card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::aura(PATTERN_OF_REBIRTH, "Pattern of Rebirth", "{3}{G}", ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::attached()), vec![], Effect::ForEachPlayer { players: PlayerRef::ControllerOf(That::Triggering), effect: Box::new(may(Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Creature), 1, CardDestination::Battlefield))) }).with_text("When enchanted creature dies, that creature's controller may search their library for a creature card, put that card onto the battlefield, then shuffle."))
}
