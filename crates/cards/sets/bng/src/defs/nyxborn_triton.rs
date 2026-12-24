use crate::ids::NYXBORN_TRITON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nyxborn Triton: Bestow {4}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Enchanted creature gets +2/+3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_TRITON,
        "Nyxborn Triton",
        "{2}{U}",
        &["Merfolk"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .bestow("{4}{U}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 3))
}
