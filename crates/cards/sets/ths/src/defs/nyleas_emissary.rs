use crate::ids::NYLEAS_EMISSARY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nylea's Emissary: Bestow {5}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Trample
// Enchanted creature gets +3/+3 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYLEAS_EMISSARY,
        "Nylea's Emissary",
        "{3}{G}",
        &["Cat"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .bestow("{5}{G}")
    .with_keywords(&[Trample])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
}
