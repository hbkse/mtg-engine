use crate::ids::WALL_OF_LIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wall of Light: Defender
// Protection from black
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_LIGHT, "Wall of Light", "{2}{W}", &["Wall"], 1, 5)
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
        ))
}
