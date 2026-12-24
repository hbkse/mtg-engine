use crate::ids::GHOSTS_OF_THE_INNOCENT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ghosts of the Innocent: If a source would deal damage to a permanent or player, it deals half that damage, rounded down, to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOSTS_OF_THE_INNOCENT,
        "Ghosts of the Innocent",
        "{5}{W}{W}",
        &["Spirit"],
        4,
        5,
    )
    // Rules 614.1a / 107.1a: a replacement, not prevention (ruling).
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_dealt(ObjectFilter::in_zone(FilterZone::Any), None, None),
        instead: Instead::Half { round_up: false },
    }))
}
