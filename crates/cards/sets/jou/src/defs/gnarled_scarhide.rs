use crate::ids::GNARLED_SCARHIDE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Gnarled Scarhide: Bestow {3}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// This creature can't block.
// Enchanted creature gets +2/+1 and can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNARLED_SCARHIDE,
        "Gnarled Scarhide",
        "{B}",
        &["Minotaur"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{3}{B}")
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
