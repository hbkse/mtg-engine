use crate::helpers::*;
use crate::ids::RAVEN_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Raven Familiar: Flying
// Echo {2}{U} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAVEN_FAMILIAR, "Raven Familiar", "{2}{U}", &["Bird"], 1, 2)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::echo("{2}{U}"))
.with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::seq(vec![Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::TopOfLibrary(3), filter: ObjectFilter::card_in_library(), min: 1, max: 1, destination: CardDestination::Hand, rest: RestDestination::Stay, together: vec![] }, Effect::PutIntoLibrary { what: Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(2)) }, position: LibraryPosition::BottomInAnyOrder }])).with_text("When this creature enters, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."))
}
