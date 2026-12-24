use crate::helpers::*;
use crate::ids::DUB;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Dub: Enchant creature
// Enchanted creature gets +2/+2, has first strike, and is a Knight in addition to its other types. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(DUB, "Dub", "{2}{W}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Knight"]),
            ..Default::default()
        }))
}
