use crate::ids::EVERDAWN_CHAMPION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Everdawn Champion: Prevent all combat damage that would be dealt to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVERDAWN_CHAMPION,
        "Everdawn Champion",
        "{1}{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    // Rule 615.1a: a static prevention effect.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: Default::default(),
        then: None,
    }))
}
