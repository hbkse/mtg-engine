use crate::ids::ANGRATHS_MARAUDERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Angrath's Marauders: If a source you control would deal damage to a permanent or player, it deals double that damage to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGRATHS_MARAUDERS,
        "Angrath's Marauders",
        "{5}{R}{R}",
        &["Human", "Pirate"],
        4,
        4,
    )
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
            opponents_only: false,
            to_player: None,
            combat: None,
            to: None,
        },
        instead: Instead::Double,
    }))
}
