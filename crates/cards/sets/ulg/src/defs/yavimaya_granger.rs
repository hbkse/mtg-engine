use crate::ids::YAVIMAYA_GRANGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Yavimaya Granger: Echo {2}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YAVIMAYA_GRANGER, "Yavimaya Granger", "{2}{G}", &["Elf"], 2, 2)
.with_ability(Ability::echo("{2}{G}"))
.with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Land).supertype(Supertype::Basic), 1, CardDestination::BattlefieldTapped)) }).with_text("When this creature enters, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."))
}
