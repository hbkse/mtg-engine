use crate::ids::TOMIK_IZZET_SPARKMAGE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tomik, Izzet Sparkmage: Prowess. If a source you control would deal noncombat damage to an opponent or a permanent an opponent controls, it deals that much damage plus 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOMIK_IZZET_SPARKMAGE,
        "Tomik, Izzet Sparkmage",
        "{1}{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
            opponents_only: true,
            to_player: None,
            combat: Some(false),
        },
        instead: Instead::plus(1),
    }))
}
