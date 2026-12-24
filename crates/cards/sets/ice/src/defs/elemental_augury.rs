use crate::helpers::*;
use crate::ids::ELEMENTAL_AUGURY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Elemental Augury: {3}: Look at the top three cards of target player's library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELEMENTAL_AUGURY,"Elemental Augury","{U}{B}{R}")
.with_ability(Ability::activated(vec![mana("{3}")], vec![TargetSpec::player()], Effect::PutIntoLibrary { what: Objects::TopOfLibrary { of: PlayerRef::Target(0), count: Box::new(Amount::Fixed(3)) }, position: LibraryPosition::TopInAnyOrder }).with_text("{3}: Look at the top three cards of target player's library, then put them back in any order."))
}
