use crate::ids::CELESTIAL_ARCHON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Celestial Archon: Bestow {5}{W}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Flying, first strike
// Enchanted creature gets +4/+4 and has flying and first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTIAL_ARCHON,
        "Celestial Archon",
        "{3}{W}{W}",
        &["Archon"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .bestow("{5}{W}{W}")
    .with_keywords(&[Flying, FirstStrike])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
}
