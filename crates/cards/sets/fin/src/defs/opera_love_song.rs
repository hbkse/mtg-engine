use crate::helpers::*;
use crate::ids::OPERA_LOVE_SONG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Opera Love Song: Choose one —
// • Exile the top two cards of your library. You may play those cards until your next end step.
// • One or two target creatures each get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OPERA_LOVE_SONG, "Opera Love Song", "{1}{R}").modal(vec![
        (vec![], may_play_top(2, None, PlayUntil::YourNextEndStep)),
        (
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ),
    ])
}
