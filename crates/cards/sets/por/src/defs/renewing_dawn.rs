use crate::helpers::*;
use crate::ids::RENEWING_DAWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Renewing Dawn: You gain 2 life for each Mountain target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RENEWING_DAWN, "Renewing Dawn", "{1}{W}").spell(
        vec![TargetSpec::opponent()],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(count(
                    ObjectFilter::permanent()
                        .subtype("Mountain")
                        .controlled_by_target(0),
                )),
                2,
            ),
        },
    )
}
