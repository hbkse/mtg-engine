use crate::helpers::*;
use crate::ids::GLIDING_LICID;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gliding Licid: {U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {U} to end this effect.
// Enchanted creature has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLIDING_LICID, "Gliding Licid", "{2}{U}", &["Licid"], 2, 2)
        .with_ability(licid("{U}", "{U}"))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
