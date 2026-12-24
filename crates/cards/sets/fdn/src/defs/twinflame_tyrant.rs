use crate::ids::TWINFLAME_TYRANT;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Twinflame Tyrant: Flying. If a source you control would deal damage to an opponent or a permanent an opponent controls, it deals double that damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINFLAME_TYRANT,
        "Twinflame Tyrant",
        "{3}{R}{R}",
        &["Dragon"],
        3,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).you_control(),
            opponents_only: true,
            to_player: None,
            combat: None,
        },
        instead: Instead::Double,
    }))
}
