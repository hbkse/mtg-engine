use crate::ids::CHOKING_VINES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Choking Vines: Cast this spell only during the declare blockers step.
// X target attacking creatures become blocked. Choking Vines deals 1 damage to each of those creatures. (This spell works on creatures that can't be blocked.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHOKING_VINES, "Choking Vines", "{X}{G}")
        .with_ability(Ability::CastOnly(Condition::DuringStep(
            Step::DeclareBlockers,
        )))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking()).exactly(Amount::X)],
            Effect::seq(vec![
                Effect::BecomeBlocked(Objects::EachTarget),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Fixed(1),
                },
            ]),
        )
}
