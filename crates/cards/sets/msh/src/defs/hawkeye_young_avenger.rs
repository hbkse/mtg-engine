use crate::ids::HAWKEYE_YOUNG_AVENGER;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hawkeye, Young Avenger: Reach
// If a source you control would deal noncombat damage to an opponent or a permanent an opponent controls, instead it deals that much damage plus X, where X is Hawkeye's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAWKEYE_YOUNG_AVENGER,
        "Hawkeye, Young Avenger",
        "{3}{R}",
        &["Human", "Archer", "Hero"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Reach])
    // Rule 614.1a: a replacement effect; X is computed as it applies.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
            opponents_only: true,
            to_player: None,
            combat: Some(false),
        },
        instead: Instead::Plus(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }),
    }))
}
