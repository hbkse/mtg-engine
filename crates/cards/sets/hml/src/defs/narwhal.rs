use crate::ids::NARWHAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Narwhal: First strike, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(NARWHAL, "Narwhal", "{2}{U}{U}", &["Whale"], 2, 2)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
        ))
}
