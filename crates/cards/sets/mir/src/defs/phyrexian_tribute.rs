use crate::helpers::*;
use crate::ids::PHYREXIAN_TRIBUTE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Tribute: As an additional cost to cast this spell, sacrifice two creatures.
// Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PHYREXIAN_TRIBUTE, "Phyrexian Tribute", "{2}{B}")
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_permanents(
            creatures_you_control(),
            2,
            vec![],
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
