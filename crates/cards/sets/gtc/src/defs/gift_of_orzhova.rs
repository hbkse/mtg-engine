use crate::ids::GIFT_OF_ORZHOVA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Gift of Orzhova: Enchant creature
// Enchanted creature gets +1/+1 and has flying and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIFT_OF_ORZHOVA,
        "Gift of Orzhova",
        "{1}{W/B}{W/B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
}
