use crate::helpers::*;
use crate::ids::VERDANT_SUCCESSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, That};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Verdant Succession: Whenever a green nontoken creature dies, that creature's controller may search their library for a card with the same name as that creature, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let that_player = PlayerRef::ControllerOf(That::Triggering);
    CardDefinition::enchantment(VERDANT_SUCCESSION, "Verdant Succession", "{4}{G}")
    .with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature().color(Color::Green).token(false)), vec![], Effect::ForEachPlayer { players: that_player, effect: Box::new(may(Effect::search_library(ObjectFilter::card_in_library().any_type(&CardType::PERMANENT_TYPES).same_name_as(Objects::Triggering), 1, CardDestination::Battlefield))) }).with_text("Whenever a green nontoken creature dies, that creature's controller may search their library for a card with the same name as that creature, put it onto the battlefield, then shuffle."))
}
