use crate::ids::CEMETERY_GATE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cemetery Gate: Defender (This creature can't attack.)
// Protection from black
pub fn card() -> CardDefinition {
    CardDefinition::creature(CEMETERY_GATE, "Cemetery Gate", "{2}{B}", &["Wall"], 0, 5)
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
        ))
}
