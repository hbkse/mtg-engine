use crate::ids::DEMONIC_TORMENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Demonic Torment: Enchant creature
// Enchanted creature can't attack.
// Prevent all combat damage that would be dealt by enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEMONIC_TORMENT,
        "Demonic Torment",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttack,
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
