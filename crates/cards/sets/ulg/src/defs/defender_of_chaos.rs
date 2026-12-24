use crate::ids::DEFENDER_OF_CHAOS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Defender of Chaos: Flash
// Protection from white
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFENDER_OF_CHAOS,
        "Defender of Chaos",
        "{2}{R}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
}
