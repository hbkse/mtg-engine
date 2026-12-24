use crate::ids::NYXBORN_SHIELDMATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nyxborn Shieldmate: Bestow {2}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Enchanted creature gets +1/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYXBORN_SHIELDMATE,
        "Nyxborn Shieldmate",
        "{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow("{2}{W}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
}
