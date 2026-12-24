use crate::ids::NYXBORN_WOLF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nyxborn Wolf: Bestow {4}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Enchanted creature gets +3/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NYXBORN_WOLF, "Nyxborn Wolf", "{2}{G}", &["Wolf"], 3, 1)
        .also_type(CardType::Enchantment)
        .bestow("{4}{G}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
}
