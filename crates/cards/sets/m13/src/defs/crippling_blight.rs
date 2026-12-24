use crate::ids::CRIPPLING_BLIGHT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Crippling Blight: Enchant creature
// Enchanted creature gets -1/-1 and can't block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CRIPPLING_BLIGHT,
        "Crippling Blight",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -1, -1))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBlock,
    }))
}
