use crate::ids::CAST_INTO_DARKNESS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cast into Darkness: Enchant creature
// Enchanted creature gets -2/-0 and can't block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAST_INTO_DARKNESS,
        "Cast into Darkness",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -2, 0))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBlock,
    }))
}
