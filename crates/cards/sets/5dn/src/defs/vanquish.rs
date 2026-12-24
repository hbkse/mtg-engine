use crate::ids::VANQUISH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Vanquish: Destroy target blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VANQUISH, "Vanquish", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
        Effect::Destroy(Objects::Target(0)),
    )
}
