use crate::helpers::*;
use crate::ids::URGENT_NECROPSY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{
    CardDefinition,
    CardType::{Artifact, Enchantment},
};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urgent Necropsy: As an additional cost to cast this spell, collect evidence X, where X is the total mana value of the permanents this spell targets.
// Destroy up to one target artifact, up to one target creature, up to one target enchantment, and up to one target planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(URGENT_NECROPSY, "Urgent Necropsy", "{2}{B}{G}")
        // Rules 601.2f / 701.59a: X is determined with the chosen targets
        // (each permanent once, whatever it's targeted as).
        .with_ability(Ability::AdditionalCost(Cost::CollectEvidence(
            Amount::Aggregate {
                over: Objects::EachTarget,
                what: Aggregate::TotalManaValue,
            },
        )))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(Artifact)).optional(),
                TargetSpec::creature().optional().separate_word(),
                TargetSpec::object(ObjectFilter::permanent().with_type(Enchantment))
                    .optional()
                    .separate_word(),
                TargetSpec::object(planeswalker())
                    .optional()
                    .separate_word(),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
}
