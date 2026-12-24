use crate::ids::INVIOLABILITY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Inviolability: Enchant creature
// Prevent all damage that would be dealt to enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INVIOLABILITY,
        "Inviolability",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        // Rule 615.1a: a prevention effect.
        Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: None,
            to: Some(ObjectFilter::attached()),
            from: None,
            to_player: None,
            amount: Default::default(),
        }),
    )
}
