use crate::ids::CHARGING_TUSKODON;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Charging Tuskodon: Trample
// If this creature would deal combat damage to a player, it deals double that damage to that player instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARGING_TUSKODON,
        "Charging Tuskodon",
        "{3}{R}{R}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::attached_self(),
            opponents_only: false,
            combat: Some(true),
            to: None,
            to_player: Some(Who::Any),
        },
        instead: Instead::Double,
    }))
}
