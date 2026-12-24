use crate::helpers::*;
use crate::ids::VOLCANIC_SALVO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Volcanic Salvo: This spell costs {X} less to cast, where X is the total power of creatures you control.
// Volcanic Salvo deals 6 damage to each of up to two target creatures and/or planeswalkers.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLCANIC_SALVO, "Volcanic Salvo", "{10}{R}{R}")
        // Rule 601.2f: a cost reduction.
        .with_ability(Ability::CostsLessBy(Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::TotalPower,
        }))
        .spell(
            vec![TargetSpec::creature_or_planeswalker().up_to(Amount::Fixed(2))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(6),
            },
        )
}
