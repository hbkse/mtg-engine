use crate::ids::NIMBUS_NAIAD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nimbus Naiad: Bestow {4}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Flying
// Enchanted creature gets +2/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIMBUS_NAIAD, "Nimbus Naiad", "{2}{U}", &["Nymph"], 2, 2)
        .also_type(CardType::Enchantment)
        .bestow("{4}{U}")
        .with_keywords(&[Flying])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
