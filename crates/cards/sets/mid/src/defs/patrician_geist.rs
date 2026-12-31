use crate::helpers::*;
use crate::ids::PATRICIAN_GEIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Patrician Geist: Flying
// Other Spirits you control get +1/+1.
// Spells you cast from your graveyard cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRICIAN_GEIST,
        "Patrician Geist",
        "{2}{U}",
        &["Spirit", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::permanent()
            .you_control()
            .subtype("Spirit")
            .other(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .cast_from(FilterZone::Graveyard)
            .you_own(),
        amount: 1,
        per: None,
    }))
}
