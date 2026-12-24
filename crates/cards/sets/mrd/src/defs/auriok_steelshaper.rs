use crate::helpers::*;
use crate::ids::AURIOK_STEELSHAPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Auriok Steelshaper: Equip costs you pay cost {1} less.
// As long as this creature is equipped, each creature you control that's a Soldier or a Knight gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURIOK_STEELSHAPER,
        "Auriok Steelshaper",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
        targeting: None,
        equipment: None,
        amount: 1,
    }))
    .with_ability(while_equipped(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().any_of(vec![
            ObjectFilter::creature().subtype("Soldier"),
            ObjectFilter::creature().subtype("Knight"),
        ]),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
}
