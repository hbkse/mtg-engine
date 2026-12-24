use crate::ids::GASEOUS_FORM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gaseous Form: Enchant creature
// Prevent all combat damage that would be dealt to and dealt by enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GASEOUS_FORM,
        "Gaseous Form",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: Some(true),
        to: Some(ObjectFilter::attached()),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: Some(true),
        to: None,
        from: Some(ObjectFilter::attached()),
        to_player: None,
        amount: Default::default(),
    }))
}
