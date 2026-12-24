use crate::ids::HEXDRINKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hexdrinker: Level up {1} ({1}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 3-7
// 4/4
// Protection from instants
// LEVEL 8+
// 6/6
// Protection from everything
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEXDRINKER, "Hexdrinker", "{G}", &["Snake"], 2, 1)
        .with_ability(Ability::level_up("{1}"))
        .level_band(
            3,
            Some(7),
            4,
            4,
            vec![Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Instant),
            )],
        )
        // Rule 702.16j.
        .level_band(
            8,
            None,
            6,
            6,
            vec![Ability::ProtectionFrom(ObjectFilter::in_zone(
                FilterZone::Any,
            ))],
        )
}
