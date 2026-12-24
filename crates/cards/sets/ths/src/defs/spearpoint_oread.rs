use crate::ids::SPEARPOINT_OREAD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Spearpoint Oread: Bestow {5}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// First strike
// Enchanted creature gets +2/+2 and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPEARPOINT_OREAD,
        "Spearpoint Oread",
        "{2}{R}",
        &["Nymph"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow("{5}{R}")
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
}
