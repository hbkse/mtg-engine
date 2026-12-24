use crate::ids::GOLDNIGHT_CASTIGATOR;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Goldnight Castigator: Flying, haste
// If a source would deal damage to you, it deals double that damage to you instead.
// If a source would deal damage to this creature, it deals double that damage to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDNIGHT_CASTIGATOR,
        "Goldnight Castigator",
        "{2}{R}{R}",
        &["Angel"],
        4,
        9,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_dealt(
            ObjectFilter::in_zone(FilterZone::Any),
            None,
            Some(Who::You),
        ),
        instead: Instead::Double,
    }))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_dealt(
            ObjectFilter::in_zone(FilterZone::Any),
            Some(ObjectFilter::attached_self()),
            None,
        ),
        instead: Instead::Double,
    }))
}
