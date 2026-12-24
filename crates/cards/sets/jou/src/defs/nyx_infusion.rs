use crate::ids::NYX_INFUSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nyx Infusion: Enchant creature
// Enchanted creature gets +2/+2 as long as it's an enchantment. Otherwise, it gets -2/-2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NYX_INFUSION,
        "Nyx Infusion",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    // Rule 613 (continuously checked): judged each time it applies.
    .with_ability(Ability::anthem(
        ObjectFilter::attached().with_type(CardType::Enchantment),
        2,
        2,
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::attached().not_type(CardType::Enchantment),
        -2,
        -2,
    ))
}
