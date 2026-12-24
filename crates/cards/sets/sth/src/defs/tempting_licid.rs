use crate::helpers::*;
use crate::ids::TEMPTING_LICID;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tempting Licid: {G}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {G} to end this effect.
// All creatures able to block enchanted creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEMPTING_LICID, "Tempting Licid", "{2}{G}", &["Licid"], 2, 2)
        .with_ability(licid("{G}", "{G}"))
        // Rule 509.1c.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::AllAbleToBlockDoSo,
        }))
}
