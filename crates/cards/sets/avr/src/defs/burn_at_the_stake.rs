use crate::ids::BURN_AT_THE_STAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Burn at the Stake: As an additional cost to cast this spell, tap any number of untapped creatures you control.
// Burn at the Stake deals damage to any target equal to three times the number of creatures tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURN_AT_THE_STAKE, "Burn at the Stake", "{2}{R}{R}{R}")
        .with_ability(Ability::AdditionalCost(Cost::TapAnyNumber(
            ObjectFilter::creature().you_control().tapped(false),
        )))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Scaled(
                    Box::new(Amount::Aggregate {
                        over: Objects::PaidForCost,
                        what: Aggregate::Count,
                    }),
                    3,
                ),
            },
        )
}
