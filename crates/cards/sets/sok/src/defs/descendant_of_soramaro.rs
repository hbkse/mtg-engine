use crate::helpers::*;
use crate::ids::DESCENDANT_OF_SORAMARO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Descendant of Soramaro: {1}{U}: Look at the top X cards of your library, where X is the number of cards in your hand, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DESCENDANT_OF_SORAMARO, "Descendant of Soramaro", "{3}{U}", &["Human", "Wizard"], 2, 3)
.with_ability(Ability::activated(vec![mana("{1}{U}")], vec![], Effect::seq(vec![
    Effect::LookAt { what: Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(cards_in_your_hand()) }, player: PlayerRef::Controller },
    Effect::PutIntoLibrary { what: Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(cards_in_your_hand()) }, position: LibraryPosition::TopInAnyOrder },
])).with_text("{1}{U}: Look at the top X cards of your library, where X is the number of cards in your hand, then put them back in any order."))
}
