use crate::ids::SHRAPNEL_BLAST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shrapnel Blast: As an additional cost to cast this spell, sacrifice an artifact.
// Shrapnel Blast deals 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHRAPNEL_BLAST, "Shrapnel Blast", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )))
        .spell(vec![TargetSpec::any_target()], Effect::damage(5, 0))
}
