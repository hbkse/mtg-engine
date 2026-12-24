use crate::ids::SPIDERSILK_NET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

use mtg_engine_core::target::*;

// Spidersilk Net: Equipped creature gets +0/+2 and has reach. (It can block creatures with flying.)
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SPIDERSILK_NET, "Spidersilk Net", "{0}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
}
