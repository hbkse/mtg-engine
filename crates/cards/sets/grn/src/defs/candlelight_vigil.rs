use crate::ids::CANDLELIGHT_VIGIL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Candlelight Vigil: Enchant creature
// Enchanted creature gets +3/+2 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CANDLELIGHT_VIGIL,
        "Candlelight Vigil",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}
