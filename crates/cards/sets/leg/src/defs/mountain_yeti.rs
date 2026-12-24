use crate::ids::MOUNTAIN_YETI;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mountain Yeti: Mountainwalk
// Protection from white
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOUNTAIN_YETI, "Mountain Yeti", "{2}{R}{R}", &["Yeti"], 3, 3)
        .with_keywords(&[Keyword::Mountainwalk])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
        ))
}
