use crate::helpers::*;
use crate::ids::STRONG_BACK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Strong Back: Enchant creature
// Equip abilities you activate that target enchanted creature cost {3} less to activate.
// Aura spells you cast that target enchanted creature cost {3} less to cast.
// Enchanted creature gets +2/+2 for each Aura and Equipment attached to it.
pub fn card() -> CardDefinition {
    let attached = Amount::Scaled(
        Box::new(count(
            ObjectFilter::permanent()
                .subtype("Aura")
                .subtype("Equipment")
                .attached_to_same_object(),
        )),
        2,
    );
    CardDefinition::aura(
        STRONG_BACK,
        "Strong Back",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
        targeting: Some(ObjectFilter::attached()),
        equipment: None,
        amount: 3,
    }))
    // Rules 601.2c / 601.2f: judged with the spell's chosen targets.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .subtype("Aura")
            .targeting(ObjectFilter::attached()),
        amount: 3,
        per: None,
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: attached.clone(),
        toughness: attached,
    }))
}
