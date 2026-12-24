use crate::ids::BANEFIRE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Banefire: Banefire deals X damage to any target.
// If X is 5 or more, this spell can't be countered and the damage can't be prevented.
pub fn card() -> CardDefinition {
    let big = Condition::AmountAtLeast {
        amount: Amount::X,
        n: 5,
    };
    CardDefinition::sorcery(BANEFIRE, "Banefire", "{X}{R}")
        .with_ability(Ability::as_long_as(
            big.clone(),
            StaticAbility::cant_be_countered(ObjectFilter::spell().this()),
        ))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                // Rule 615.12.
                Effect::when(big, Effect::damage_by_cant_be_prevented(Objects::This)),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
            ]),
        )
}
