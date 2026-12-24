use crate::helpers::*;
use crate::ids::CALMING_LICID;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Calming Licid: {W}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {W} to end this effect.
// Enchanted creature can't attack.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CALMING_LICID, "Calming Licid", "{2}{W}", &["Licid"], 2, 2)
        .with_ability(licid("{W}", "{W}"))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttack,
        }))
}
