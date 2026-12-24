use crate::ids::VOICE_OF_REASON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Voice of Reason: Flying, protection from blue
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOICE_OF_REASON,
        "Voice of Reason",
        "{3}{W}",
        &["Angel"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
}
