use crate::ids::EXPLOSIVE_SINGULARITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Explosive Singularity: As an additional cost to cast this spell, you may tap any number of untapped creatures you control. This spell costs {1} less to cast for each creature tapped this way.
// Explosive Singularity deals 10 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLOSIVE_SINGULARITY, "Explosive Singularity", "{8}{R}{R}")
        // Rules 601.2b / 601.2f: the creatures tapped reduce the total cost
        // (never the {R}{R}).
        .with_ability(Ability::AdditionalCost(Cost::TapAnyNumber(
            ObjectFilter::creature().you_control().tapped(false),
        )))
        .with_ability(Ability::CostsLessBy(Amount::Aggregate {
            over: Objects::PaidForCost,
            what: Aggregate::Count,
        }))
        .spell(vec![TargetSpec::any_target()], Effect::damage(10, 0))
}
