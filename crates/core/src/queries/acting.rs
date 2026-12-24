//! Who acts now and who may answer for whom: what a client or a server that
//! seats people at a game asks before it lets one of them act.

use crate::action::GameAction;
use crate::ids::PlayerId;
use crate::state::GameState;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The player the game waits for ([`acting`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Acting {
    /// Whose decision or priority it is: every action names this player.
    pub player: PlayerId,
    /// Who chooses for them: themselves, or the player controlling them
    /// (rule 724.5).
    pub decided_by: PlayerId,
}

/// The player the game waits for: the one asked for the pending decision,
/// or else the one with priority (rule 117.1); `None` once it's over.
pub fn acting(state: &GameState) -> Option<Acting> {
    if state.is_finished() {
        return None;
    }
    let asked = state.pending.as_ref().map(|d| d.player());
    let player = asked.or(state.priority)?;
    Some(Acting {
        player,
        decided_by: state.decides_for(player),
    })
}

/// Whether `action` is `sender`'s to send: the actions of the players they
/// decide for (themselves, unless another player controls them, 724.5), and
/// their own concession (724.6: nobody concedes for another player).
/// Whether it's legal now is `apply`'s to say, which can't know who sent it:
/// a server checks this first.
pub fn may_send(state: &GameState, sender: PlayerId, action: &GameAction) -> bool {
    let mut taken = action;
    while let GameAction::WithReplacementOrder { action, .. } = taken {
        taken = action;
    }
    match taken {
        GameAction::Concede { player } => *player == sender,
        action => state.decides_for(action.player()) == sender,
    }
}
