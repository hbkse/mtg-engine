use crate::helpers::*;
use crate::ids::RUNE_OF_PROTECTION_ARTIFACTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Rune of Protection: Artifacts: {W}: The next time an artifact source of your choice would deal damage to you this turn, prevent that damage.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RUNE_OF_PROTECTION_ARTIFACTS, "Rune of Protection: Artifacts", "{1}{W}")
.with_ability(rune_of_protection(ObjectFilter::permanent().with_type(CardType::Artifact), "{W}: The next time an artifact source of your choice would deal damage to you this turn, prevent that damage."))
.with_ability(Ability::cycling("{2}"))
}
