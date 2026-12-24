use crate::ids::DREAM_CHISEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dream Chisel: Face-down creature spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DREAM_CHISEL, "Dream Chisel", "{2}").with_ability(Ability::Static(
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .face_down(true),
            amount: 1,
            per: None,
        },
    ))
}
