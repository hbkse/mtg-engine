use crate::ids::CAVERN_LAMPAD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Cavern Lampad: Bestow {5}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Enchanted creature gets +2/+2 and has intimidate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAVERN_LAMPAD, "Cavern Lampad", "{3}{B}", &["Nymph"], 2, 2)
        .also_type(CardType::Enchantment)
        .bestow("{5}{B}")
        .with_keywords(&[Intimidate])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Intimidate))
}
