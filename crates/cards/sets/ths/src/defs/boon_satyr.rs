use crate::ids::BOON_SATYR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Boon Satyr: Flash
// Bestow {3}{G}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Enchanted creature gets +4/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOON_SATYR, "Boon Satyr", "{1}{G}{G}", &["Satyr"], 4, 2)
        .also_type(CardType::Enchantment)
        .bestow("{3}{G}{G}")
        .with_keywords(&[Flash])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 2))
}
