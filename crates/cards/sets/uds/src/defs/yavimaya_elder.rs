use crate::helpers::*;
use crate::ids::YAVIMAYA_ELDER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Yavimaya Elder: When this creature dies, you may search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.
// {2}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YAVIMAYA_ELDER, "Yavimaya Elder", "{1}{G}{G}", &["Human", "Druid"], 2, 1)
.with_ability(Ability::triggered(Trigger::this_dies(), vec![], Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Land).supertype(Supertype::Basic), 2, CardDestination::Hand)) }).with_text("When this creature dies, you may search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle."))
.with_ability(Ability::activated(vec![mana("{2}"), Cost::SacrificeThis], vec![], Effect::draw(1)).with_text("{2}, Sacrifice this creature: Draw a card."))
}
