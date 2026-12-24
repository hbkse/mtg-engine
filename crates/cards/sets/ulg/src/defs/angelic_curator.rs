use crate::ids::ANGELIC_CURATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Angelic Curator: Flying, protection from artifacts
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELIC_CURATOR,
        "Angelic Curator",
        "{1}{W}",
        &["Angel", "Spirit"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
    ))
}
