use crate::ids::GEIST_FUELED_SCARECROW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Geist-Fueled Scarecrow: Creature spells you cast cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEIST_FUELED_SCARECROW,
        "Geist-Fueled Scarecrow",
        "{4}",
        &["Scarecrow"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell()
            .with_type(CardType::Creature)
            .you_control(),
        amount: 1,
    }))
}
