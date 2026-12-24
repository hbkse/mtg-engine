use crate::ids::BALEFUL_EIDOLON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Baleful Eidolon: Bestow {4}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Enchanted creature gets +1/+1 and has deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALEFUL_EIDOLON,
        "Baleful Eidolon",
        "{1}{B}",
        &["Spirit"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{4}{B}")
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Deathtouch))
}
