use crate::ids::APPLIED_BIOMANCY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Applied Biomancy: Choose one or both —
// • Target creature gets +1/+1 until end of turn.
// • Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(APPLIED_BIOMANCY, "Applied Biomancy", "{G}{U}")
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::creature()], Effect::pump(0, 1, 1)),
                (
                    vec![TargetSpec::creature()],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
