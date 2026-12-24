//! Ascend and the city's blessing (rule 702.131). The city's blessing is a
//! player designation (`Player::citys_blessing`) with no rules meaning of
//! its own (702.131c); once a player has it, it's theirs for the rest of
//! the game, whatever happens to their permanents. How it's built:
//! - Ascend on a permanent (702.131b) is a static ability,
//!   `StaticAbility::Ascend` (`Ability::ascend()`): "any time" its
//!   controller controls ten or more permanents, they get the blessing. It
//!   doesn't use the stack and isn't a state-based action: it's granted
//!   through the `designations_before_triggers` extension point as each
//!   event happens (so a tenth permanent that the legend rule or a
//!   0-toughness check removes right away still gives it), and through
//!   `player_designations` whenever a player would receive priority.
//!   Rule 702.131d: continuous effects are reapplied before triggers are
//!   checked (the layer system reads the designation on every query), so
//!   a blessing the event gave already counts for what it triggers.
//! - Ascend on an instant or sorcery (702.131a) is a spell ability,
//!   `Effect::Ascend` (`Effect::ascend()`), the spell's first instruction:
//!   the blessing comes only as the spell resolves (players may respond),
//!   so the rest of the spell sees it.
//! - "As long as / if you have the city's blessing" is
//!   `Condition::YouHaveCitysBlessing` (`Condition::citys_blessing()`).

use crate::ability::{Ability, StaticAbility};
use crate::effect::{Condition, Effect};
use crate::i18n::msg;
use crate::ids::PlayerId;
use crate::state::GameState;

/// Rules 702.131a-b: "ten or more permanents".
const PERMANENTS: usize = 10;

impl Ability {
    /// Ascend on a permanent (rule 702.131b).
    pub fn ascend() -> Ability {
        Ability::Static(StaticAbility::Ascend)
    }
}

impl Effect {
    /// Ascend on an instant or sorcery (rule 702.131a): write it first in
    /// the spell's effects (`Effect::seq(vec![Effect::ascend(), ...])`).
    pub fn ascend() -> Effect {
        Effect::Ascend
    }
}

impl Condition {
    /// "If / as long as you have the city's blessing" (rule 702.131c).
    pub fn citys_blessing() -> Condition {
        Condition::YouHaveCitysBlessing
    }
}

/// The permanents `p` controls (rule 702.26b: phased-out ones are treated
/// as though they don't exist).
fn controlled(s: &GameState, p: PlayerId) -> impl Iterator<Item = &crate::object::GameObject> {
    s.permanents()
        .filter(move |o| o.controller == p && o.phased_out.is_none())
}

/// How many permanents `p` controls.
fn permanents_of(s: &GameState, p: PlayerId) -> usize {
    controlled(s, p).count()
}

/// Gives `p` the city's blessing (702.131c: for the rest of the game).
fn bless(s: &mut GameState, p: PlayerId) {
    s.player_mut(p).citys_blessing = true;
    s.log(msg!("log-citys-blessing", player = s.player_arg(p)));
}

/// Rule 702.131a: an ascend spell resolving for `p`.
pub(crate) fn spell_ascend(s: &mut GameState, p: PlayerId) {
    if !s.player(p).citys_blessing && permanents_of(s, p) >= PERMANENTS {
        bless(s, p);
    }
}

/// Rule 702.131b: gives the city's blessing to each player who controls a
/// permanent with ascend and ten or more permanents, and doesn't have it
/// yet.
pub(crate) fn grant_citys_blessings(s: &mut GameState) {
    if s.players.iter().all(|p| !p.in_game() || p.citys_blessing)
        || !s.could_have_static(|st| matches!(st, StaticAbility::Ascend))
    {
        return;
    }
    let gaining: Vec<PlayerId> = {
        let _layers = s.layer_session();
        s.players
            .iter()
            .filter(|p| p.in_game() && !p.citys_blessing)
            .map(|p| p.id)
            .filter(|p| {
                permanents_of(s, *p) >= PERMANENTS
                    && controlled(s, *p).any(|o| {
                        s.ability_list(o.id)
                            .iter()
                            .any(|a| matches!(a, Ability::Static(StaticAbility::Ascend)))
                    })
            })
            .collect()
    };
    for p in gaining {
        bless(s, p);
    }
}
