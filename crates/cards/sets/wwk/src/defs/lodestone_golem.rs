use crate::ids::LODESTONE_GOLEM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Lodestone Golem: Nonartifact spells cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LODESTONE_GOLEM, "Lodestone Golem", "{4}", &["Golem"], 5, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().not_type(CardType::Artifact),
            amount: 1,
        }))
}
