use crate::helpers::*;
use crate::ids::LONG_FORGOTTEN_GOHEI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Long-Forgotten Gohei: Arcane spells you cast cost {1} less to cast.
// Spirit creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LONG_FORGOTTEN_GOHEI, "Long-Forgotten Gohei", "{3}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .subtype("Arcane")
                .cast_by(ControllerFilter::You),
            amount: 1,
            per: None,
        }))
        .with_ability(Ability::anthem(
            creatures_you_control().subtype("Spirit"),
            1,
            1,
        ))
}
