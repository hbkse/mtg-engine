use crate::helpers::*;
use crate::ids::SPIRE_OWL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};

// Spire Owl: Flying
// When this creature enters, look at the top four cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRE_OWL, "Spire Owl", "{1}{U}", &["Bird"], 1, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::PutIntoLibrary { what: Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(4)) }, position: LibraryPosition::TopInAnyOrder }).with_text("When this creature enters, look at the top four cards of your library, then put them back in any order."))
}
