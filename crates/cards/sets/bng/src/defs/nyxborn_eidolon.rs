use crate::ids::NYXBORN_EIDOLON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nyxborn Eidolon: Bestow {4}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Enchanted creature gets +2/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_EIDOLON,
        "Nyxborn Eidolon",
        "{1}{B}",
        &["Spirit"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{4}{B}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
