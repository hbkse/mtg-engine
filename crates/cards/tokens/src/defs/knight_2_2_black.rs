use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

/// A 2/2 black Knight creature token with flanking, protection from white,
/// and haste.
pub fn token() -> CardDefinition {
    creature("Knight", &[Color::Black], &["Knight"], 2, 2)
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
        ))
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::flanking())
}
