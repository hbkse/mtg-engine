use crate::ids::OBSERVANT_ALSEID;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Observant Alseid: Bestow {4}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Vigilance
// Enchanted creature gets +2/+2 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSERVANT_ALSEID,
        "Observant Alseid",
        "{2}{W}",
        &["Nymph"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow("{4}{W}")
    .with_keywords(&[Vigilance])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}
