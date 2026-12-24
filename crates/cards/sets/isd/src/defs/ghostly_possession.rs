use crate::ids::GHOSTLY_POSSESSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ghostly Possession: Enchant creature
// Enchanted creature has flying.
// Prevent all combat damage that would be dealt to and dealt by enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GHOSTLY_POSSESSION,
        "Ghostly Possession",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    // Rule 615.1: combat damage dealt to and dealt by it.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: Some(ObjectFilter::attached()),
        to_player: None,
        from: None,
        amount: Default::default(),
        then: None,
    }))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: None,
        to_player: None,
        from: Some(ObjectFilter::attached()),
        amount: Default::default(),
        then: None,
    }))
}
