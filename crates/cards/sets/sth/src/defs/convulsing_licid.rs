use crate::helpers::*;
use crate::ids::CONVULSING_LICID;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Convulsing Licid: {R}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {R} to end this effect.
// Enchanted creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONVULSING_LICID,
        "Convulsing Licid",
        "{2}{R}",
        &["Licid"],
        2,
        2,
    )
    .with_ability(licid("{R}", "{R}"))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBlock,
    }))
}
