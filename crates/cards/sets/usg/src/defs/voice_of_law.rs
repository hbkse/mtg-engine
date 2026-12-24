use crate::ids::VOICE_OF_LAW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Voice of Law: Flying, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOICE_OF_LAW, "Voice of Law", "{3}{W}", &["Angel"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
        ))
}
