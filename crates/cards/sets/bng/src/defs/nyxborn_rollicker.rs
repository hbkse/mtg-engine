use crate::ids::NYXBORN_ROLLICKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nyxborn Rollicker: Bestow {1}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_ROLLICKER,
        "Nyxborn Rollicker",
        "{R}",
        &["Satyr"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{1}{R}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
