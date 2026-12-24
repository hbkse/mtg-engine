use crate::ids::SEA_SPRITE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sea Sprite: Flying, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEA_SPRITE, "Sea Sprite", "{1}{U}", &["Faerie"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
        ))
}
