use crate::ids::WAKE_OF_DESTRUCTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Wake of Destruction: Destroy target land and all other lands with the same name as that land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAKE_OF_DESTRUCTION, "Wake of Destruction", "{3}{R}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .with(Predicate::SameNameAs(Objects::Target(0))),
            ]))),
    )
}
