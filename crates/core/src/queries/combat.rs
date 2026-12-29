//! Combat: what each creature may attack, for a client building a
//! `GameAction::DeclareAttackers` (rules 508.1a-c), and block, for a
//! `GameAction::DeclareBlockers` (509.1a-b); and which creatures
//! each may enlist (702.154a, an optional cost to attack, 508.1g); and
//! which of the chosen attackers can be declared a band (702.22c).

use crate::i18n::tr;
use crate::ids::{ObjectId, PlayerId};
use crate::object::AttackTarget;
use crate::state::GameState;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One creature that may attack, with what it may attack (rule 508.1b): a
/// defending player, a planeswalker they control, or a battle they protect
/// (310.5, 310.9b: a Siege by its own controller). A target that costs
/// something to attack (508.1h) is listed too; the declaration pays it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AttackOption {
    pub attacker: ObjectId,
    pub targets: Vec<AttackTarget>,
    /// Rule 702.154d: its instances of enlist; it may enlist one creature
    /// for each (`DeclareAttackersBuilder::enlist`, the action's `enlist`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub enlist_instances: u32,
    /// Rule 702.154a: the creatures it could enlist (untapped, controlled
    /// by the player, not itself, with haste or controlled since the turn
    /// began). A creature the declaration also chooses to attack, or that
    /// another attacker enlists, can't be: the client leaves those out.
    /// Empty without enlist.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enlist: Vec<ObjectId>,
    /// The words for enlisting (rule 702.154a), with enlist: a short
    /// button label ("Enlist") and the prompt for choosing the creature,
    /// saying what enlisting does. `None` without enlist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enlist_labels: Option<EnlistLabels>,
    /// Rule 701.43d: it may be exerted as it attacks (an optional cost to
    /// attack, `DeclareAttackersBuilder::exert`, the action's `exert`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub can_exert: bool,
    /// The words for exerting it as it attacks (rule 701.43d), with
    /// `can_exert`: a short button label ("Exert") and what exerting does.
    /// `None` when it can't be exerted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exert_labels: Option<ExertLabels>,
}

/// One creature that may block, with the attackers it could (rules 509.1a-b).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BlockOption {
    pub blocker: ObjectId,
    pub attackers: Vec<ObjectId>,
    /// How many of them it can block at once: one, unless an effect lets it
    /// block more.
    pub most: usize,
}

/// An attacker's "you may exert this creature as it attacks" in words (rule
/// 701.43d).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExertLabels {
    /// A short label: "Exert".
    pub label: String,
    /// What exerting does: "Exert Glorybringer as it attacks: it won't
    /// untap during your next untap step."
    pub detail: String,
}

/// An attacker's enlist in words (rule 702.154a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EnlistLabels {
    /// A short label: "Enlist".
    pub label: String,
    /// The prompt for choosing the creature to enlist: "Choose a creature
    /// for Coalition Skyknight to enlist", ...
    pub prompt: String,
    /// What enlisting does: "Tap it as Coalition Skyknight attacks;
    /// Coalition Skyknight gets +X/+0 until end of turn, where X is its
    /// power."
    pub detail: String,
}

/// A band being put together from the attackers a declaration names (rules
/// 508.1e, 702.22c), and the words for doing it (`band_options`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BandOptions {
    /// The attackers that can still join the creatures chosen for it: with
    /// it, and maybe more of these, they're a band the declaration may
    /// announce. In no other band, attacking the same thing (702.22d).
    pub may_add: Vec<ObjectId>,
    /// The chosen creatures are a band as they are, of two or more.
    pub complete: bool,
    /// The prompt for choosing them: "Choose creatures to attack as a band".
    pub prompt: String,
    /// What a band does: "A creature that blocks one of them blocks them
    /// all."
    pub detail: String,
    /// The label for forming the chosen band: "Attack as a band".
    pub confirm: String,
    /// The label for forming no band, or no other: "No band".
    pub decline: String,
}

/// Rules 508.1e / 702.22c-d: which of `action`'s attackers (a
/// `DeclareAttackers` being put together) can attack in a band with
/// `chosen`, apart from the bands it already announces. A client offers one
/// band at a time: while `may_add` isn't empty with nothing chosen, a band
/// can still be formed. `None` for any other action.
pub fn band_options(
    state: &GameState,
    action: &crate::action::GameAction,
    chosen: &[ObjectId],
) -> Option<BandOptions> {
    let crate::action::GameAction::DeclareAttackers {
        attackers, bands, ..
    } = action
    else {
        return None;
    };
    let _layers = state.layer_session();
    let free: Vec<_> = attackers
        .iter()
        .filter(|d| !bands.iter().any(|b| b.contains(&d.attacker)))
        .cloned()
        .collect();
    let may_add = free
        .iter()
        .filter(|d| !chosen.contains(&d.attacker))
        .filter(|d| {
            let with_it: Vec<ObjectId> = chosen.iter().copied().chain([d.attacker]).collect();
            crate::mechanics::banding::could_band(state, &free, &with_it)
        })
        .map(|d| d.attacker)
        .collect();
    let complete = chosen.len() >= 2
        && crate::mechanics::banding::check(state, &free, &[chosen.to_vec()]).is_ok();
    Some(BandOptions {
        may_add,
        complete,
        prompt: tr!("band-prompt"),
        detail: tr!("band-detail"),
        confirm: tr!("band-confirm"),
        decline: tr!("band-decline", bands = bands.len()),
    })
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Rules 508.1h / 509.1d: the choices the costs other than mana to declare
/// these attackers or blockers ask for (`action`: a `DeclareAttackers` or
/// `DeclareBlockers`; "can't attack unless you sacrifice two Islands", "tap
/// an untapped creature you control not declared as an attacking or
/// blocking creature"), answered in the declaration's payment. They depend
/// on what's declared; the mana is `auto_payment`'s. Empty when there are
/// none.
pub fn declaration_costs(
    state: &GameState,
    action: &crate::action::GameAction,
) -> Vec<super::CostChoice> {
    let player = action.player();
    crate::engine::combat::declaration_other_costs(state, action)
        .into_iter()
        .flat_map(|(creature, costs)| super::cost_choices(state, player, creature, &costs))
        .collect()
}

/// Rules 509.1a-b: the creatures `player` controls that could block now, each
/// with the attackers it could: whatever else blocks, no declaration has it
/// block another. What depends on the declaration as a whole (menace,
/// 702.111b; requirements, 509.1c; costs, 509.1d) is checked by `apply`.
pub fn block_options(state: &GameState, player: PlayerId) -> Vec<BlockOption> {
    let _layers = state.layer_session();
    let attackers = crate::engine::combat::attackers_of(state, player);
    let could_be_blocked = |blocker: ObjectId| -> Vec<ObjectId> {
        let could =
            |a: &ObjectId| crate::engine::combat::check_block(state, player, blocker, *a).is_ok();
        attackers.iter().copied().filter(could).collect()
    };
    state
        .creatures_controlled_by(player)
        .into_iter()
        .map(|blocker| {
            let attackers = could_be_blocked(blocker);
            BlockOption {
                blocker,
                most: state.max_blocks(blocker).min(attackers.len()),
                attackers,
            }
        })
        .filter(|option| !option.attackers.is_empty())
        .collect()
}

/// Rules 508.1a-c: the creatures `player` controls that could be declared
/// as attackers now, each with what it could attack (restrictions on a
/// single attack applied; restrictions and requirements on the declaration
/// as a whole, 508.1c-d, are checked by `apply`). Empty for a creature with
/// nothing it may attack.
pub fn attack_options(state: &GameState, player: PlayerId) -> Vec<AttackOption> {
    let _layers = state.layer_session();
    let targets = crate::engine::combat::attack_targets(state, player);
    state
        .creatures_controlled_by(player)
        .into_iter()
        .filter(|id| crate::engine::combat::cant_attack_reason(state, *id).is_none())
        // Those another player chose, when one did.
        .filter(|id| {
            let chosen = &state.turn.attackers_chosen;
            chosen.as_ref().is_none_or(|c| c.contains(id))
        })
        .filter_map(|attacker| {
            let targets: Vec<AttackTarget> = targets
                .iter()
                .copied()
                .filter(|t| crate::engine::combat::attack_target_allowed(state, attacker, *t))
                .collect();
            let enlist_instances = crate::mechanics::enlist::instances(state, attacker) as u32;
            let enlist = if enlist_instances == 0 {
                vec![]
            } else {
                state
                    .creatures_controlled_by(player)
                    .into_iter()
                    .filter(|c| crate::mechanics::enlist::can_enlist(state, player, attacker, *c))
                    .collect()
            };
            let enlist_labels = (enlist_instances > 0).then(|| {
                let name = super::object_name(state, attacker);
                EnlistLabels {
                    label: tr!("enlist-label"),
                    prompt: tr!(
                        "enlist-prompt",
                        count = enlist_instances,
                        name = name.clone()
                    ),
                    detail: tr!("enlist-detail", name = name),
                }
            });
            let can_exert = crate::mechanics::exert::may_exert_as_it_attacks(state, attacker);
            let exert_labels = can_exert.then(|| ExertLabels {
                label: tr!("exert-label"),
                detail: tr!("exert-detail", name = super::object_name(state, attacker)),
            });
            (!targets.is_empty()).then_some(AttackOption {
                attacker,
                targets,
                enlist_instances,
                enlist,
                enlist_labels,
                can_exert,
                exert_labels,
            })
        })
        .collect()
}
