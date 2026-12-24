use crate::ids::AETHERSNATCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Aethersnatch: Gain control of target spell. You may choose new targets for it. (If that spell becomes a permanent, it enters under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(AETHERSNATCH, "Aethersnatch", "{4}{U}{U}").spell(
        vec![TargetSpec::spell()],
        // Rules 108.4 / 110.2b: control changes first, so the new targets
        // are chosen as its new controller.
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::ChangeAnyTargetsOfTarget {
                target: Objects::Target(0),
            },
        ]),
    )
}
