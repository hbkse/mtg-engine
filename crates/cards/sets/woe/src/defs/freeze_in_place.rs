use crate::helpers::*;
use crate::ids::FREEZE_IN_PLACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Freeze in Place: Tap target creature an opponent controls and put three stun counters on it. Scry 2. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FREEZE_IN_PLACE, "Freeze in Place", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().opponent_controls(),
        )],
        Effect::seq(vec![
            tap_and_stun_counters(Objects::Target(0), Amount::Fixed(3)),
            Effect::scry(2),
        ]),
    )
}
