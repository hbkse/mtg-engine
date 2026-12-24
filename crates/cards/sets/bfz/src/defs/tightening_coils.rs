use crate::helpers::*;
use crate::ids::TIGHTENING_COILS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges};
use mtg_engine_core::target::ObjectFilter;

// Tightening Coils: Enchant creature
// Enchanted creature gets -6/-0 and loses flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TIGHTENING_COILS,
        "Tightening Coils",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(-6),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(becomes(CharacteristicChanges {
        lose_keywords: vec![Keyword::Flying],
        ..Default::default()
    }))
}
