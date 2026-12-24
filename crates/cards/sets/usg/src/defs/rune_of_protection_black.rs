use crate::helpers::*;
use crate::ids::RUNE_OF_PROTECTION_BLACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Rune of Protection: Black: {W}: The next time a black source of your choice would deal damage to you this turn, prevent that damage.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RUNE_OF_PROTECTION_BLACK, "Rune of Protection: Black", "{1}{W}")
.with_ability(rune_of_protection(ObjectFilter::permanent().color(Color::Black), "{W}: The next time a black source of your choice would deal damage to you this turn, prevent that damage."))
.with_ability(Ability::cycling("{2}"))
}
