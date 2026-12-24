use crate::helpers::*;
use crate::ids::IMPOSSIBLE_INFERNO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Impossible Inferno: Impossible Inferno deals 6 damage to target creature.
// Delirium — If there are four or more card types among cards in your graveyard, exile the top card of your library. You may play it until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IMPOSSIBLE_INFERNO, "Impossible Inferno", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(6, 0),
            Effect::when(
                delirium(),
                may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
            ),
        ]),
    )
}
