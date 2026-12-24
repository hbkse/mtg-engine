use crate::helpers::*;
use crate::ids::SENSEIS_DIVINING_TOP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Sensei's Divining Top: {1}: Look at the top three cards of your library, then put them back in any order.
// {T}: Draw a card, then put this artifact on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SENSEIS_DIVINING_TOP, "Sensei's Divining Top", "{1}")
.with_ability(Ability::activated(vec![mana("{1}")], vec![], Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(3)),
                },
                position: LibraryPosition::TopInAnyOrder,
            }).with_text("{1}: Look at the top three cards of your library, then put them back in any order."))
.with_ability(Ability::activated(vec![Cost::Tap], vec![], Effect::seq(vec![Effect::draw(1), Effect::PutIntoLibrary { what: Objects::This, position: LibraryPosition::Top }])).with_text("{T}: Draw a card, then put this artifact on top of its owner's library."))
}
