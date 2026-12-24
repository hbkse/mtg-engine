use crate::ids::CORRUPTED_RESOLVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Corrupted Resolve: Counter target spell if its controller is poisoned.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CORRUPTED_RESOLVE, "Corrupted Resolve", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::poison_counters(PlayerRef::ControllerOfTarget(0)),
                n: 1,
            },
            Effect::counter(0),
        ),
    )
}
