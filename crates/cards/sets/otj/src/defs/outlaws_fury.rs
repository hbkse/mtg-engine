use crate::helpers::*;
use crate::ids::OUTLAWS_FURY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};

// Outlaws' Fury: Creatures you control get +2/+0 until end of turn. If you control an outlaw, exile the top card of your library. Until the end of your next turn, you may play that card. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUTLAWS_FURY, "Outlaws' Fury", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 0),
            Effect::when(
                you_control_one(outlaws_you_control()),
                may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
            ),
        ]),
    )
}
