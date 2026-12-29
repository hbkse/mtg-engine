//! Special actions (rule 116.2): the ones effects let a player take
//! (116.2c), unlocking a Room's door (116.2m) and turning a face-down
//! permanent face up (116.2b), each with whether the mana available pays
//! for it (found by [`auto_payment`](super::auto_payment)'s search).

use super::costs::{Attempt, first_payment};
use super::describe::short;
use super::mana::{AUTO_PAY_BUDGET, find_payment};
use crate::ability::Cost;
use crate::action::{AdditionalCost, AlternativeCost, GameAction, Payment};
use crate::card::SplitHalf;
use crate::i18n::{Arg, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A special action a player may take now (rule 116.2c).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SpecialActionInfo {
    /// Index into `GameState::all_special_actions`, for `TakeSpecialAction`.
    pub index: usize,
    pub source: ObjectId,
    pub source_name: String,
    /// Its cost, as "{1}".
    pub cost: String,
    pub description: String,
    /// Costs besides mana ("sacrifice a permanent"): the choices they ask
    /// for, answered with entries in `TakeSpecialAction.payment.additional`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub costs: Vec<super::costs::CostChoice>,
    /// The action in words, for a button: "Source: pay {1}".
    #[serde(default)]
    pub label: String,
    /// Whether it can be paid: there's mana for it, and enough for `costs`.
    #[serde(default)]
    pub payable: bool,
}

/// The special actions effects let `player` take (rule 116.2c) or static
/// abilities offer them (116.2d), any time they have priority; the engine
/// checks timing and payment when one is taken with `TakeSpecialAction`.
pub fn special_actions(state: &GameState, player: PlayerId) -> Vec<SpecialActionInfo> {
    state
        .all_special_actions()
        .iter()
        .enumerate()
        .filter(|(_, g)| g.controller == player && g.live(state))
        .map(|(index, g)| {
            let costs = super::costs::cost_choices(state, player, g.source, &g.costs);
            let payable = can_pay(state, player, &costs, |additional| {
                GameAction::TakeSpecialAction {
                    player,
                    index,
                    payment: Payment {
                        additional,
                        ..Payment::default()
                    },
                }
            });
            (index, g, costs, payable)
        })
        .map(|(index, g, costs, payable)| SpecialActionInfo {
            index,
            source: g.source,
            source_name: g.source_name.clone(),
            cost: grant_cost(g),
            description: if g.stops.is_some() {
                tr!("special-stop-delayed-trigger")
            } else if g.ends.is_some() {
                tr!("special-end-effect")
            } else if matches!(&g.effect, crate::effect::Effect::GrantPlayerAbilities { abilities, .. }
                if matches!(abilities.as_slice(), [crate::ability::Ability::Static(crate::ability::StaticAbility::IgnoresEffectOf { .. })]))
            {
                // Rule 116.2d.
                tr!("special-ignore-effect")
            } else {
                short(&g.effect)
            },
            costs,
            payable,
            label: if g.costs.is_empty() {
                tr!(
                    "special-action",
                    source = Arg::name(&g.source_name),
                    cost = grant_cost(g)
                )
            } else {
                tr!(
                    "special-action-costs",
                    source = Arg::name(&g.source_name),
                    cost = grant_cost(g)
                )
            },
        })
        .collect()
}

/// A special action's whole cost in words: "{1}", "Sacrifice a permanent".
pub(crate) fn grant_cost(g: &crate::state::SpecialActionGrant) -> String {
    if g.costs.is_empty() {
        g.cost.to_string()
    } else {
        super::describe::costs_list(&g.costs)
    }
}

/// Putting `player`'s companion into their hand (rules 116.2g, 702.139a:
/// `GameAction::companion`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CompanionOption {
    /// The companion's name.
    pub name: String,
    /// Its cost, "{3}".
    pub cost: String,
    /// Whether the mana available pays it (`auto_payment` finds the
    /// sources).
    pub payable: bool,
    /// The action in words, for a button: "Put Name into your hand {3}".
    #[serde(default)]
    pub label: String,
}

/// `player`'s companion, if they may put it into their hand now: they
/// revealed one that's still outside the game, and they have priority
/// with an empty stack in a main phase of their turn (rule 116.2g).
pub fn companion_option(state: &GameState, player: PlayerId) -> Option<CompanionOption> {
    let timing = state.pending.is_none()
        && state.priority == Some(player)
        && state.turn.active_player == player
        && state.turn.step.is_main()
        && state.stack.is_empty();
    if !timing {
        return None;
    }
    let index = crate::mechanics::companion::companion_index(state, player)?;
    let card = &state.player(player).sideboard[index];
    let cost = crate::mechanics::companion::cost().to_string();
    let action = GameAction::companion(player, Payment::default());
    Some(CompanionOption {
        name: crate::i18n::card_name(&card.name),
        label: tr!(
            "special-companion",
            card = Arg::name(&card.name),
            cost = cost.clone()
        ),
        cost,
        payable: find_payment(state, &action, AUTO_PAY_BUDGET).is_ok(),
    })
}

/// A card in `player`'s hand they may suspend now (rule 702.62a: the
/// `Suspend` special action, 116.2f).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SuspendOption {
    pub card: ObjectId,
    /// The card's name.
    pub name: String,
    /// Its suspend cost, as "{1}{U}".
    pub cost: String,
    /// How many time counters it's exiled with; `None` for "Suspend X":
    /// the client asks for X (at least 1) and sends it as `Suspend.x`.
    pub count: Option<u32>,
    /// Whether the mana available pays it (with X = 1 for "Suspend X";
    /// `auto_payment` finds the sources).
    pub payable: bool,
    /// The action in words, for a button: "Suspend Rift Bolt: 1—{R}".
    #[serde(default)]
    pub label: String,
}

/// The cards in `player`'s hand they may suspend now (rules 702.62a,
/// 702.62c: when they could begin to cast them, with priority).
pub fn suspend_options(state: &GameState, player: PlayerId) -> Vec<SuspendOption> {
    if state.pending.is_some() || state.priority != Some(player) {
        return vec![];
    }
    let mut list = vec![];
    for &card in &state.player(player).hand {
        let Some(c) = crate::mechanics::suspend::suspend_offer(state, player, card) else {
            continue;
        };
        let name = state
            .object(card)
            .map(|o| o.card.name.clone())
            .unwrap_or_default();
        let action = GameAction::suspend(player, card)
            .x(if c.count.is_none() { 1 } else { 0 })
            .build();
        let count = c.count.map_or("X".to_string(), |n| n.to_string());
        list.push(SuspendOption {
            card,
            name: crate::i18n::card_name(&name),
            cost: c.cost.to_string(),
            count: c.count,
            payable: find_payment(state, &action, AUTO_PAY_BUDGET).is_ok(),
            label: tr!(
                "special-suspend",
                card = Arg::name(&name),
                count = count,
                cost = c.cost.to_string()
            ),
        });
    }
    list
}

/// A locked door of a Room `player` controls that they may unlock now
/// (rules 709.5e / 116.2m: the `Unlock` special action).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct UnlockOption {
    pub permanent: ObjectId,
    /// `Unlock.door`.
    pub door: SplitHalf,
    /// The door's name.
    pub name: String,
    /// Its unlock cost after reductions, as "{3}{W}".
    pub cost: String,
    /// Whether the mana available pays it (`auto_payment` finds the
    /// sources).
    pub payable: bool,
    /// The action in words, for a button: "Unlock Door Name {3}{W}".
    #[serde(default)]
    pub label: String,
}

/// The doors `player` may unlock now with the `Unlock` special action
/// (rules 709.5e / 116.2m): each locked door of each Room they control,
/// while they have priority with an empty stack in a main phase of their
/// turn; empty otherwise.
pub fn unlock_options(state: &GameState, player: PlayerId) -> Vec<UnlockOption> {
    let timing = state.pending.is_none()
        && state.priority == Some(player)
        && state.turn.active_player == player
        && state.turn.step.is_main()
        && state.stack.is_empty();
    if !timing {
        return vec![];
    }
    let mut list = vec![];
    for id in state.permanents_controlled_by(player) {
        let Some(obj) = state.object(id) else {
            continue;
        };
        let Some(split) = obj.card.split.as_deref().filter(|_| !obj.face_down) else {
            continue;
        };
        for door in SplitHalf::BOTH {
            let Some(cost) = crate::mechanics::room::unlock_cost(state, player, id, door) else {
                continue;
            };
            let action = GameAction::unlock(player, id, door, Payment::default());
            list.push(UnlockOption {
                permanent: id,
                door,
                name: split.half(door).name.clone(),
                label: tr!(
                    "special-unlock",
                    door = Arg::name(&split.half(door).name),
                    cost = cost.to_string()
                ),
                cost: cost.to_string(),
                payable: find_payment(state, &action, AUTO_PAY_BUDGET).is_ok(),
            });
        }
    }
    list
}

/// How a face-down permanent is turned face up; serialized as the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum FaceUpKind {
    /// For its morph cost (rule 702.37e).
    Morph,
    /// For its morph cost, a megamorph cost: it gets a +1/+1 counter
    /// (702.37b).
    Megamorph,
    /// For its disguise cost (702.168d).
    Disguise,
    /// A manifested or cloaked creature card, for its mana cost (701.40b /
    /// 701.58b).
    ManaCost,
}

/// A way to turn a face-down permanent `player` controls face up now
/// (rules 116.2b / 708.7: the `TurnFaceUp` special action).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FaceUpOption {
    pub permanent: ObjectId,
    pub kind: FaceUpKind,
    /// `TurnFaceUp.payment.alternative` for it: "Morph" (also for
    /// megamorph), "Disguise", or null for its mana cost.
    pub alternative: Option<AlternativeCost>,
    /// The cost, as "{1}{R}{R}", with any reduction applied (rule 118.7a).
    pub cost: String,
    /// The cost has an X (rule 702.168e): the client asks for its value
    /// and sends it as `TurnFaceUp.x`.
    #[serde(default)]
    pub has_x: bool,
    /// Whether it can be paid: the mana available pays it (`auto_payment`
    /// finds the sources), and there's enough for `costs`.
    pub payable: bool,
    /// The action in words, for a button: "Turn face up: morph {3}{G}",
    /// "Turn face up for its mana cost {2}{G}".
    #[serde(default)]
    pub label: String,
    /// "Morph—Reveal a [quality] card in your hand" (rule 701.20a): the
    /// cards in hand that may be revealed, which `costs` asks for too. Empty
    /// for a cost with no reveal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reveal_candidates: Vec<ObjectId>,
    /// "Morph—[non-mana costs]" (rule 702.37a): the choices they ask for,
    /// answered with entries in `TurnFaceUp.payment.additional`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub costs: Vec<super::costs::CostChoice>,
}

/// Whether a special action whose costs besides mana ask for `costs` can be
/// paid for (rule 118.3), `action` being it with those paid.
fn can_pay(
    state: &GameState,
    player: PlayerId,
    costs: &[super::costs::CostChoice],
    action: impl Fn(Vec<AdditionalCost>) -> GameAction,
) -> bool {
    crate::i18n::without_words(|| {
        Attempt::each(|attempt| {
            let additional = first_payment(state, player, costs.to_vec(), 0, attempt)?;
            find_payment(state, &action(additional), AUTO_PAY_BUDGET).ok()
        })
    })
    .is_some()
}

/// The ways `player` may turn each face-down permanent they control face up
/// now with the `TurnFaceUp` special action (rules 116.2b / 708.7): any
/// time they have priority with no decision pending; empty otherwise.
pub fn face_up_options(state: &GameState, player: PlayerId) -> Vec<FaceUpOption> {
    if state.pending.is_some() || state.priority != Some(player) {
        return vec![];
    }
    let mut list = vec![];
    for id in state.permanents_controlled_by(player) {
        for way in crate::mechanics::face_down::face_up_costs(state, player, id) {
            let kind = match way.alternative {
                Some(AlternativeCost::Morph) if way.mega => FaceUpKind::Megamorph,
                Some(AlternativeCost::Morph) => FaceUpKind::Morph,
                Some(AlternativeCost::Disguise) => FaceUpKind::Disguise,
                _ => FaceUpKind::ManaCost,
            };
            // Rule 701.20a: a reveal cost names one of the cards it may
            // reveal (with none, it can't be paid).
            let reveal_candidates =
                crate::mechanics::face_down::reveal_candidates(state, player, id, &way);
            let mut other = way.costs.clone();
            other.extend(way.reveal.clone().map(Cost::RevealFromHand));
            let costs = super::costs::cost_choices(state, player, id, &other);
            let payable = can_pay(state, player, &costs, |additional| {
                GameAction::turn_face_up(player, id)
                    .payment(Payment {
                        alternative: way.alternative,
                        additional,
                        ..Payment::default()
                    })
                    .build()
            });
            list.push(FaceUpOption {
                permanent: id,
                kind,
                alternative: way.alternative,
                label: match kind {
                    FaceUpKind::ManaCost => {
                        tr!("special-face-up-mana-cost", cost = way.cost.to_string())
                    }
                    FaceUpKind::Morph => match &way.reveal {
                        Some(f) => tr!(
                            "special-face-up-morph-reveal",
                            what = crate::queries::describe::describe_filter_a(f)
                        ),
                        None if !way.costs.is_empty() => {
                            let mut all = way.costs.clone();
                            if !way.cost.symbols.is_empty() && way.cost.mana_value() > 0 {
                                all.insert(0, crate::ability::Cost::Mana(way.cost.clone()));
                            }
                            tr!(
                                "special-face-up-morph-costs",
                                costs = crate::queries::describe::costs_list(&all)
                            )
                        }
                        None => tr!("special-face-up-morph", cost = way.cost.to_string()),
                    },
                    FaceUpKind::Megamorph => {
                        tr!("special-face-up-megamorph", cost = way.cost.to_string())
                    }
                    FaceUpKind::Disguise => {
                        tr!("special-face-up-disguise", cost = way.cost.to_string())
                    }
                },
                cost: way.cost.to_string(),
                has_x: way.has_x(),
                payable,
                reveal_candidates,
                costs,
            });
        }
    }
    list
}
