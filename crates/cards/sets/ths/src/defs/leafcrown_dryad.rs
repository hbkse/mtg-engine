use crate::ids::LEAFCROWN_DRYAD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Leafcrown Dryad: Bestow {3}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Reach
// Enchanted creature gets +2/+2 and has reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEAFCROWN_DRYAD,
        "Leafcrown Dryad",
        "{1}{G}",
        &["Nymph", "Dryad"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow("{3}{G}")
    .with_keywords(&[Reach])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
}
