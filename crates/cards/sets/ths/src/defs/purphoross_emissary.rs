use crate::ids::PURPHOROSS_EMISSARY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Purphoros's Emissary: Bestow {6}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Menace (This creature can't be blocked except by two or more creatures.)
// Enchanted creature gets +3/+3 and has menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURPHOROSS_EMISSARY,
        "Purphoros's Emissary",
        "{3}{R}",
        &["Ox"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .bestow("{6}{R}")
    .with_keywords(&[Menace])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
}
