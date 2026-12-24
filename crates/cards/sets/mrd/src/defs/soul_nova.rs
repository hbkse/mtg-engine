use crate::helpers::*;
use crate::ids::SOUL_NOVA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Soul Nova: Exile target attacking creature and all Equipment attached to it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOUL_NOVA, "Soul Nova", "{3}{W}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::exile(Objects::Matching(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with(Predicate::IsTarget(0)),
            equipment().attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
        ]))),
    )
}
