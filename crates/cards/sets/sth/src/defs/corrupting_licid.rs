use crate::helpers::*;
use crate::ids::CORRUPTING_LICID;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Corrupting Licid: {B}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {B} to end this effect.
// Enchanted creature has fear. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORRUPTING_LICID,
        "Corrupting Licid",
        "{2}{B}",
        &["Licid"],
        2,
        2,
    )
    .with_ability(licid("{B}", "{B}"))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Fear))
}
