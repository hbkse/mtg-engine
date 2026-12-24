use crate::helpers::*;
use crate::ids::ENRAGING_LICID;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Enraging Licid: {R}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {R} to end this effect.
// Enchanted creature has haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENRAGING_LICID, "Enraging Licid", "{1}{R}", &["Licid"], 1, 1)
        .with_ability(licid("{R}", "{R}"))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
