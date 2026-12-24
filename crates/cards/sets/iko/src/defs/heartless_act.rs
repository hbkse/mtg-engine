use crate::ids::HEARTLESS_ACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heartless Act: Choose one —
// • Destroy target creature with no counters on it.
// • Remove up to three counters from target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEARTLESS_ACT, "Heartless Act", "{1}{B}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().except(ObjectFilter::permanent().with_any_counter()),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::remove_up_to_counters(Objects::Target(0), 3),
        ),
    ])
}
