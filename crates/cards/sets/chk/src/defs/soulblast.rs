use crate::ids::SOULBLAST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soulblast: As an additional cost to cast this spell, sacrifice all
// creatures you control. Soulblast deals damage to any target equal to the
// total power of the sacrificed creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOULBLAST, "Soulblast", "{3}{R}{R}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeAll(
            ObjectFilter::creature().you_control(),
        )))
        .spell(
            vec![TargetSpec::any_target()],
            // Rule 608.2h: their power as they last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            },
        )
}
