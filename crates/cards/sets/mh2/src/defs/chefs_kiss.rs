use crate::ids::CHEFS_KISS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Chef's Kiss: Gain control of target spell that targets only a single permanent or player. Copy it, then reselect the targets at random for the spell and the copy. The new targets can't be you or a permanent you control.
pub fn card() -> CardDefinition {
    // Rule 115.7: each instance of "target" on its own.
    let reselect = |what| {
        Effect::reselect_targets_at_random_but(
            what,
            ControllerFilter::You,
            ObjectFilter::permanent().you_control(),
        )
    };
    CardDefinition::instant(CHEFS_KISS, "Chef's Kiss", "{1}{R}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().single_target())],
        Effect::seq(vec![
            // Rule 108.4: control changes first, so the new targets are
            // judged for its new controller, whose copy it is (707.10).
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::copy_spell_same_targets(0).named("copy"),
            reselect(Objects::Target(0)),
            reselect(Objects::named("copy")),
        ]),
    )
}
