use crate::helpers::*;
use crate::ids::RIVERWHEEL_SWEEP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::{Amount, Objects, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Riverwheel Sweep: Tap target creature. Put three stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIVERWHEEL_SWEEP, "Riverwheel Sweep", "{2/U}{2/R}{2/W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            tap_and_stun_counters(Objects::Target(0), Amount::Fixed(3)),
            may_play_top(2, Some(1), PlayUntil::EndOfYourNextTurn),
        ]),
    )
}
