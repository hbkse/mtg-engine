use crate::helpers::*;
use crate::ids::RUNE_OF_PROTECTION_GREEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Rune of Protection: Green: {W}: The next time a green source of your choice would deal damage to you this turn, prevent that damage.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RUNE_OF_PROTECTION_GREEN, "Rune of Protection: Green", "{1}{W}")
.with_ability(rune_of_protection(ObjectFilter::permanent().color(Color::Green), "{W}: The next time a green source of your choice would deal damage to you this turn, prevent that damage."))
.with_ability(Ability::cycling("{2}"))
}
