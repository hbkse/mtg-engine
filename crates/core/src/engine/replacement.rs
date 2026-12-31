//! Applying replacement and prevention effects to one event (rules 614-616).
//!
//! Each kind of event (damage, life gain, token creation, counters, a zone
//! change, entering the battlefield) describes itself as a small mutable
//! value and lists the effects that would modify it; `apply_all` then
//! applies them one at a time, following rule 616.1.
//!
//! Rules implemented here:
//! - 614.4 / 615.4: only effects that exist as the event would happen are
//!   considered; the list is gathered from the current state each time.
//! - 614.5: each effect gets one opportunity to modify an event, including
//!   the modified events that replace it.
//! - 614.7: once an event has been replaced by nothing (all damage
//!   prevented, a zone change redirected), effects waiting for it have no
//!   event to modify.
//! - 616.1 / 616.1e / 616.1f / 616.2: one applicable effect is applied, then
//!   the applicable effects are gathered again for the modified event (so an
//!   effect that becomes applicable only because of another one is
//!   considered too), until none are left.
//!
//! The order (616.1e). The player who would choose (the affected player,
//! or the affected object's controller) isn't asked: the engine applies
//! its default, the oldest applicable effect first (rule 613.7: a static
//! ability has its object's timestamp, an effect from a resolved spell or
//! ability its own), and logs that choice whenever more than one effect was
//! applicable. Where another order would have given a different outcome,
//! the choice is listed in `GameState::replacement_choices` (numbered in
//! the order made within one `apply` call), and the client may send the
//! same action again with `GameAction::WithReplacementOrder`, which this
//! choice then follows (`GameState::replacement_order`). Whether the order
//! matters is found by trying the other orders on a copy of the event when
//! every effect involved only changes the event (counters, tokens, damage
//! and life amounts, a destination); an effect that does more (uses up a
//! shield, performs an effect instead) can't be tried out, so a choice
//! involving one is always listed. With fewer than two applicable effects
//! nothing of this runs.
//!
//! The steps of rule 616.1 before 616.1e are ordered by where the engine
//! applies them. 616.1a: the self-replacement effects this engine supports
//! (614.15) are part of the resolving spell's own instructions and are
//! chosen before the event exists (see `Effect::If`). A permanent entering
//! the battlefield is one event modified in three stages, in 616.1 order:
//! first under whose control it enters (616.1b, `zones::entering_controller`,
//! itself an `apply_all` whose order the controller may choose among
//! several such effects), then whether it enters as a copy (616.1c, the
//! `EnterAsCopy` decision, asked before anything else about how it enters),
//! and only then the other effects on how it enters (616.1e,
//! `zones::apply_enters_replacements`), which see its new controller and
//! copied characteristics. No supported effect makes a card enter with its
//! back face up (616.1d).

use crate::ability::{Ability, AsksStatic, Instead, ProposedEvent, StaticAbility};
use crate::action::ReplacementOrder;
use crate::engine::asker::Asker;
use crate::engine::resolve::condition_holds;
use crate::error::InvalidAction;
use crate::i18n::{Arg, Message, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaType;
use crate::object::GameObject;
use crate::state::{GameState, ReplacementChoice, ReplacementEffectRef};
use crate::target::Target;
use crate::zone::Zone;
use std::collections::BTreeSet;

/// Identifies one replacement or prevention effect, so that it applies to
/// an event at most once (rule 614.5). Serialized where an event that
/// replacement effects have modified is still to happen (the rest of a
/// sequence of draws, rule 121.6b).
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum EffectId {
    /// A static ability: its object and its index among the object's
    /// abilities.
    Static(ObjectId, usize),
    /// A continuous effect from a resolved spell or ability, by timestamp.
    Resolved(u64),
    /// The protection of this object (rule 702.16b).
    Protection(ObjectId),
    /// This planeswalker's intrinsic "enters with loyalty counters"
    /// (rule 306.5b).
    Loyalty(ObjectId),
    /// An intrinsic "enters with counters" of this object's kind (rule
    /// 614.1c; a Saga's lore counter, 715.3a), by its position among them.
    IntrinsicCounters(ObjectId, usize),
    /// "Each land played this way enters tapped", from the effect that let
    /// this object be played (rules 614.1c, 400.7i).
    PlayedTapped(ObjectId),
    /// The replacement effect the finality counters on this permanent
    /// create (rule 122.1h).
    Finality(ObjectId),
    /// The replacement and prevention effects the shield counters on this
    /// permanent create (rule 122.1c).
    ShieldCounters(ObjectId),
    /// The replacement effect the stun counters on this permanent create
    /// (rule 122.1d).
    StunCounters(ObjectId),
}

impl EffectId {
    /// The object creating the effect and the ability, for a client.
    fn reference(self, label: Message) -> ReplacementEffectRef {
        let (source, ability) = match self {
            EffectId::Static(o, i) => (Some(o), Some(i)),
            EffectId::Protection(o)
            | EffectId::Loyalty(o)
            | EffectId::IntrinsicCounters(o, _)
            | EffectId::PlayedTapped(o)
            | EffectId::Finality(o)
            | EffectId::ShieldCounters(o)
            | EffectId::StunCounters(o) => (Some(o), None),
            EffectId::Resolved(_) => (None, None),
        };
        ReplacementEffectRef {
            source,
            ability,
            description: label,
        }
    }
}

/// A replacement or prevention effect that would modify an event.
#[derive(Clone)]
pub(crate) struct Applicable<K> {
    pub id: EffectId,
    /// Rule 613.7: the timestamp the default order follows.
    pub timestamp: u64,
    /// What the log calls it (usually its source's name,
    /// `log-effect-source`).
    pub label: Message,
    pub kind: K,
    /// Whether applying it does more than change the event value and log
    /// (uses up a shield, performs an effect, fires an event). Such an
    /// effect can't be tried out in another order, so a choice involving
    /// it is listed whenever there is one.
    pub side_effects: bool,
}

impl<K> Applicable<K> {
    pub(crate) fn new(id: EffectId, timestamp: u64, label: Message, kind: K) -> Self {
        Applicable {
            id,
            timestamp,
            label,
            kind,
            side_effects: false,
        }
    }

    /// An effect of `src`'s static ability number `index`.
    pub(crate) fn of_static(src: &GameObject, index: usize, kind: K) -> Self {
        Applicable::new(
            EffectId::Static(src.id, index),
            src.timestamp,
            msg!("log-effect-source", card = src.name_arg()),
            kind,
        )
    }

    /// Marks whether applying it does more than change the event.
    pub(crate) fn with_side_effects(mut self, side_effects: bool) -> Self {
        self.side_effects = side_effects;
        self
    }
}

/// Choices with more effects than this aren't tried out (that many orders
/// would be too many); they're listed whenever there is one.
const MAX_ORDERS_TRIED: usize = 5;

/// Rule 616.1: applies the replacement and prevention effects that would
/// modify `event` one at a time, each at most once (614.5), re-gathering
/// the applicable ones after each (616.1f, 616.2). `chooser` is the player
/// who would choose the order (the affected player, or the affected
/// object's controller), `affected` what the event is about and `describe`
/// says what the event is, for the client (called only when a choice is
/// listed). The default choice is the oldest timestamp; see the module
/// comment for how a choice is listed and overridden.
pub(crate) fn apply_all<E, K>(
    s: &mut GameState,
    event: &mut E,
    chooser: PlayerId,
    affected: Target,
    describe: impl Fn(&GameState, &E) -> Message,
    applicable: impl Fn(&GameState, &E) -> Vec<Applicable<K>>,
    mut apply: impl FnMut(&mut GameState, &mut E, K),
) where
    E: Clone + PartialEq,
{
    let mut applied: Vec<EffectId> = vec![];
    // The order used at each of this event's choices so far.
    let mut orders: Vec<Vec<EffectId>> = vec![];
    loop {
        let mut options = gather(s, event, &applicable, &applied);
        if options.is_empty() {
            return;
        }
        let mut chosen = false;
        let pick = if options.len() == 1 {
            0
        } else {
            sort_default(&mut options);
            match ordered_pick(&orders, &options) {
                Some(i) => {
                    chosen = i != 0;
                    i
                }
                None => {
                    let order = choose(
                        s,
                        event,
                        (chooser, affected),
                        &describe,
                        &applicable,
                        &mut apply,
                        (&applied, &orders),
                        &options,
                    );
                    let i = options.iter().position(|o| o.id == order[0]).unwrap_or(0);
                    chosen = i != 0;
                    orders.push(order);
                    i
                }
            }
        };
        let first = options.remove(pick);
        if !options.is_empty() {
            let others: Vec<Arg> = options.iter().map(|a| a.label.clone().into()).collect();
            s.log(if chosen {
                msg!(
                    "log-replacement-first-chosen",
                    player = s.player_arg(chooser),
                    effect = first.label.clone(),
                    others = crate::engine::log::and_list(others)
                )
            } else {
                msg!(
                    "log-replacement-first-default",
                    player = s.player_arg(chooser),
                    effect = first.label.clone(),
                    others = crate::engine::log::and_list(others)
                )
            });
        }
        applied.push(first.id);
        apply(s, event, first.kind);
    }
}

/// The effects applicable to `event` now that haven't applied yet (614.5).
fn gather<E, K>(
    s: &GameState,
    event: &E,
    applicable: &impl Fn(&GameState, &E) -> Vec<Applicable<K>>,
    applied: &[EffectId],
) -> Vec<Applicable<K>> {
    let mut options = applicable(s, event);
    options.retain(|a| !applied.contains(&a.id));
    options
}

/// Rule 616.1e: the engine's default order, the oldest timestamp first
/// (ties broken by which effect it is).
fn sort_default<K>(options: &mut [Applicable<K>]) {
    options.sort_by_key(|a| (a.timestamp, a.id));
}

/// Which of `options` an order already chosen for this event puts first,
/// if one covers all of them.
fn ordered_pick<K>(orders: &[Vec<EffectId>], options: &[Applicable<K>]) -> Option<usize> {
    let order = orders
        .iter()
        .find(|order| options.iter().all(|o| order.contains(&o.id)))?;
    options
        .iter()
        .enumerate()
        .min_by_key(|(_, o)| order.iter().position(|id| *id == o.id))
        .map(|(i, _)| i)
}

/// Rule 616.1e: the order for a new choice among `options` (sorted in the
/// default order): the default, or the override for it when the choice
/// matters, which is then listed in `GameState::replacement_choices`.
#[allow(clippy::too_many_arguments)]
fn choose<E, K>(
    s: &mut GameState,
    event: &E,
    (chooser, affected): (PlayerId, Target),
    describe: &impl Fn(&GameState, &E) -> Message,
    applicable: &impl Fn(&GameState, &E) -> Vec<Applicable<K>>,
    apply: &mut impl FnMut(&mut GameState, &mut E, K),
    (applied, orders): (&[EffectId], &[Vec<EffectId>]),
    options: &[Applicable<K>],
) -> Vec<EffectId>
where
    E: Clone + PartialEq,
{
    let default: Vec<EffectId> = options.iter().map(|o| o.id).collect();
    if !order_matters(s, event, applicable, apply, applied, orders, options) {
        return default;
    }
    let index = s.replacement_choices.len();
    let positions: Vec<usize> = s
        .replacement_order
        .iter()
        .find(|o| o.choice == index)
        .map(|o| o.order.clone())
        .filter(|order| is_permutation(order, default.len()))
        .unwrap_or_else(|| (0..default.len()).collect());
    let description = describe(s, event);
    s.replacement_choices.push(ReplacementChoice {
        index,
        player: chooser,
        affected,
        event: description,
        effects: options
            .iter()
            .map(|o| o.id.reference(o.label.clone()))
            .collect(),
        order: positions.clone(),
    });
    positions.iter().map(|&i| default[i]).collect()
}

/// Whether another order of `options` (the later choices of the event left
/// at the default) would change the event: each order is tried on a copy
/// of it. An effect with side effects can't be tried, so then it matters.
fn order_matters<E, K>(
    s: &mut GameState,
    event: &E,
    applicable: &impl Fn(&GameState, &E) -> Vec<Applicable<K>>,
    apply: &mut impl FnMut(&mut GameState, &mut E, K),
    applied: &[EffectId],
    orders: &[Vec<EffectId>],
    options: &[Applicable<K>],
) -> bool
where
    E: Clone + PartialEq,
{
    if options.len() > MAX_ORDERS_TRIED || options.iter().any(|o| o.side_effects) {
        return true;
    }
    let ids: Vec<EffectId> = options.iter().map(|o| o.id).collect();
    // Trying an order changes only the copied event and the log.
    let log_len = s.log.len();
    let differs = {
        let mut outcomes = permutations(ids.len()).into_iter().map(|p| {
            let order: Vec<EffectId> = p.iter().map(|&i| ids[i]).collect();
            try_order(s, event, applicable, apply, applied, orders, order)
        });
        match outcomes.next().flatten() {
            None => true,
            Some(default) => outcomes.any(|o| o.as_ref() != Some(&default)),
        }
    };
    if s.log.len() > log_len {
        s.log.truncate(log_len);
    }
    differs
}

/// The event after applying the rest of the effects with `order` at the
/// new choice, or `None` if an effect with side effects would apply.
fn try_order<E, K>(
    s: &mut GameState,
    event: &E,
    applicable: &impl Fn(&GameState, &E) -> Vec<Applicable<K>>,
    apply: &mut impl FnMut(&mut GameState, &mut E, K),
    applied: &[EffectId],
    orders: &[Vec<EffectId>],
    order: Vec<EffectId>,
) -> Option<E>
where
    E: Clone,
{
    let mut event = event.clone();
    let mut applied = applied.to_vec();
    let mut orders = orders.to_vec();
    orders.push(order);
    loop {
        let mut options = gather(s, &event, applicable, &applied);
        if options.is_empty() {
            return Some(event);
        }
        sort_default(&mut options);
        let pick = ordered_pick(&orders, &options).unwrap_or(0);
        let first = options.remove(pick);
        if first.side_effects {
            return None;
        }
        applied.push(first.id);
        apply(s, &mut event, first.kind);
    }
}

/// Every order of `0..n`, the identity first.
fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = vec![];
    for first in 0..n {
        for rest in permutations(n - 1) {
            let mut order = vec![first];
            order.extend(rest.into_iter().map(|i| if i >= first { i + 1 } else { i }));
            out.push(order);
        }
    }
    out
}

/// Whether `order` lists each of `0..n` once.
fn is_permutation(order: &[usize], n: usize) -> bool {
    let mut seen = vec![false; n];
    order.len() == n
        && order
            .iter()
            .all(|&i| i < n && !std::mem::replace(&mut seen[i], true))
}

/// After an `apply` call: each `WithReplacementOrder` override must have
/// been for a listed choice of it, with a permutation of that choice's
/// effects (rule 616.1e: the order is among the applicable effects).
pub(crate) fn check_overrides(s: &mut GameState) -> Result<(), InvalidAction> {
    let overrides: Vec<ReplacementOrder> = std::mem::take(&mut s.replacement_order);
    for (i, o) in overrides.iter().enumerate() {
        let refuse = |reason: crate::i18n::Message| {
            Err(InvalidAction::InvalidReplacementOrder {
                choice: o.choice,
                reason,
            })
        };
        if overrides[..i].iter().any(|p| p.choice == o.choice) {
            return refuse(crate::i18n::msg!("errors-replacement-order-twice"));
        }
        let Some(choice) = s.replacement_choices.get(o.choice) else {
            return refuse(crate::i18n::msg!("errors-no-replacement-choice"));
        };
        if !is_permutation(&o.order, choice.effects.len()) {
            return refuse(crate::i18n::msg!("errors-replacement-order-permutation"));
        }
    }
    Ok(())
}

/// A replacement effect on the mana a spell or ability would add.
pub(crate) struct ManaReplacement<'a> {
    pub source: &'a GameObject,
    /// The effect's number among its source's abilities.
    pub index: usize,
    /// What it does to the mana.
    pub change: ManaChange,
}

/// What a replacement effect does to the mana a spell or ability would add.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ManaChange {
    /// The least amount of mana it applies to.
    at_least: u32,
    /// It replaces only the colored mana among it
    /// (`ProposedEvent::ColoredManaAdded`).
    colored_only: bool,
    pub instead: Instead,
}

impl ManaChange {
    pub fn applies_to(&self, mana: &[ManaType]) -> bool {
        mana.len() >= self.at_least as usize
            && (!self.colored_only || mana.iter().any(|m| m.color().is_some()))
            && match &self.instead {
                Instead::ProducesInsteadOf { from, .. } => mana.contains(from),
                _ => true,
            }
    }

    /// Whether its player chooses the type produced instead.
    pub fn asks_type(&self) -> bool {
        matches!(&self.instead, Instead::ProducesType { options, .. } if options.len() > 1)
    }

    /// The mana produced instead of `mana` (none, if none would be);
    /// `choice` is the type its player named as they tapped the permanent,
    /// for "mana of a color of your choice".
    pub fn apply(&self, mana: Vec<ManaType>, choice: Option<ManaType>) -> Vec<ManaType> {
        let (mut kept, mana): (Vec<ManaType>, Vec<ManaType>) = mana
            .into_iter()
            .partition(|m| self.colored_only && m.color().is_none());
        kept.extend(match &self.instead {
            Instead::Double => mana.repeat(2),
            Instead::Triple => mana.repeat(3),
            Instead::Produces(kinds) => kinds.clone(),
            Instead::ProducesInsteadOf { from, to } => mana
                .into_iter()
                .map(|m| if m == *from { *to } else { m })
                .collect(),
            Instead::ProducesType { options, amount } => {
                let n = amount.map_or(mana.len(), |n| n as usize);
                // The choice was validated when the ability was activated.
                let kind = choice.filter(|m| options.contains(m)).unwrap_or(options[0]);
                vec![kind; n]
            }
            _ => mana,
        });
        kept
    }
}

/// Rules 106.12b / 614.1a: the replacement effects that apply to mana a
/// spell or ability of `source` that `player` controls adds; `tapped`: by
/// tapping `source` for mana.
pub(crate) fn mana_replacements(
    s: &GameState,
    source: ObjectId,
    player: PlayerId,
    tapped: bool,
) -> Vec<ManaReplacement<'_>> {
    let of_mana = |st: &StaticAbility| {
        matches!(
            st,
            StaticAbility::Replace {
                event: ProposedEvent::TappedForMana { .. } | ProposedEvent::ColoredManaAdded { .. },
                ..
            }
        )
    };
    static_effects_like(s, None, of_mana)
        .into_iter()
        .filter_map(|(src, index, st)| {
            let StaticAbility::Replace {
                event,
                instead:
                    instead @ (Instead::Double
                    | Instead::Triple
                    | Instead::Produces(_)
                    | Instead::ProducesInsteadOf { .. }
                    | Instead::ProducesType { .. }),
            } = st
            else {
                return None;
            };
            let (at_least, colored_only) = match event {
                // Rule 113.7a: a permanent its mana ability's cost
                // sacrificed, as it last existed.
                ProposedEvent::TappedForMana {
                    what,
                    at_least,
                    colored_only,
                } if tapped
                    && crate::engine::targets::matches_now_or_last_known(
                        s,
                        &what,
                        source,
                        Asker::new(src.controller, Some(src.id)),
                    ) =>
                {
                    (at_least, colored_only)
                }
                ProposedEvent::ColoredManaAdded { by }
                    if GameState::who_ok(by, player, src.controller) =>
                {
                    (0, true)
                }
                _ => return None,
            };
            Some(ManaReplacement {
                source: src,
                index,
                change: ManaChange {
                    at_least,
                    colored_only,
                    instead,
                },
            })
        })
        .collect()
}

/// Rules 106.7 / 616.1: every result the replacement effects on `mana`,
/// added by an ability of `source` that `player` controls (`tapped`: by
/// tapping it for mana), could have, applied in any order, with any type
/// chosen where one gives a choice; just `mana` when none applies.
pub(crate) fn possible_replaced_mana(
    s: &GameState,
    source: ObjectId,
    player: PlayerId,
    tapped: bool,
    mana: Vec<ManaType>,
) -> BTreeSet<Vec<ManaType>> {
    if mana.is_empty() {
        return BTreeSet::from([mana]);
    }
    changed_mana(mana, &mana_changes(s, source, player, tapped), None)
}

/// What [`mana_replacements`] do to the mana.
pub(crate) fn mana_changes(
    s: &GameState,
    source: ObjectId,
    player: PlayerId,
    tapped: bool,
) -> Vec<ManaChange> {
    mana_replacements(s, source, player, tapped)
        .into_iter()
        .map(|r| r.change)
        .collect()
}

/// What `mana` can come out as when these effects apply to it, in any order;
/// for "mana of a color of your choice", with `choice` when it's one of those
/// offered, else with any of them.
pub(crate) fn changed_mana(
    mana: Vec<ManaType>,
    effects: &[ManaChange],
    choice: Option<ManaType>,
) -> BTreeSet<Vec<ManaType>> {
    fn apply(
        mana: Vec<ManaType>,
        effects: &[ManaChange],
        choice: Option<ManaType>,
        out: &mut BTreeSet<Vec<ManaType>>,
    ) {
        let mut done = true;
        for (i, effect) in effects.iter().enumerate() {
            // Two effects doing the same needn't be told apart.
            if !effect.applies_to(&mana) || effects[..i].contains(&effects[i]) {
                continue;
            }
            done = false;
            // Rule 614.5: each applies once.
            let mut rest = effects.to_vec();
            rest.remove(i);
            let choices = match &effect.instead {
                Instead::ProducesType { options, .. } => {
                    match choice.filter(|chosen| options.contains(chosen)) {
                        None => options.iter().copied().map(Some).collect(),
                        chosen => vec![chosen],
                    }
                }
                _ => vec![None],
            };
            for chosen in choices {
                apply(effect.apply(mana.clone(), chosen), &rest, choice, out);
            }
        }
        if done {
            out.insert(mana);
        }
    }
    let mut out = BTreeSet::new();
    apply(mana, effects, choice, &mut out);
    out
}

/// The static abilities whose replacement or prevention effects may apply
/// to an event: those of permanents and emblems and, for `own`, that
/// object's own abilities wherever it is (a card's "if this would be put
/// into a graveyard from anywhere"). Each comes with its index among its
/// object's abilities; "as long as" abilities count only while their
/// condition holds (611.3a).
pub(crate) fn static_effects(
    s: &GameState,
    own: Option<ObjectId>,
) -> Vec<(&GameObject, usize, StaticAbility)> {
    static_effects_like(s, own, |_| true)
}

/// The [`static_effects`] that are `wanted`: quick to answer when nothing
/// has one.
pub(crate) fn static_effects_like(
    s: &GameState,
    own: Option<ObjectId>,
    wanted: impl Fn(&StaticAbility) -> bool,
) -> Vec<(&GameObject, usize, StaticAbility)> {
    static_effects_asked(s, own, &wanted)
}

/// The static abilities among `src`'s `abilities` that work where it is and
/// are `wanted`, of those that `may`, each with its index; of what's only "as
/// long as" a condition holds, what it says if that holds in `now` (rule
/// 611.3a).
pub(crate) fn statics_at_work<'a, 'b>(
    now: impl Fn() -> &'b GameState,
    src: &'a GameObject,
    abilities: &crate::state::AbilityList,
    may: impl Fn(&Ability) -> bool,
    wanted: AsksStatic,
) -> Vec<(&'a GameObject, usize, StaticAbility)> {
    let holds = |condition: &crate::effect::Condition| {
        condition_holds(now(), condition, src.controller, Some(src.id), src.kicked)
    };
    abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| may(a) && src.static_functions_here(a))
        .filter_map(|(i, a)| match a {
            Ability::Static(StaticAbility::Conditional { condition, ability }) => {
                (wanted(ability) && holds(condition)).then(|| (src, i, (**ability).clone()))
            }
            Ability::Static(st) => wanted(st).then(|| (src, i, st.clone())),
            _ => None,
        })
        .collect()
}

/// Whether there could be any [`static_effects_like`] these, by what's
/// printed and granted (`GameState::could_have_static`).
pub(crate) fn could_apply(s: &GameState, own: Option<ObjectId>, wanted: AsksStatic) -> bool {
    let departed = crate::engine::history::departed_in_group(s);
    let departed = departed.iter().filter_map(|(id, _)| s.last_known.get(id));
    let elsewhere = s.players.iter().flat_map(|p| &p.graveyard).copied();
    s.could_have_static(wanted)
        || elsewhere
            .chain(own)
            .filter_map(|id| s.object(id))
            .chain(departed.map(|o| &**o))
            .any(|o| o.lists_static(wanted))
}

fn static_effects_asked<'a>(
    s: &'a GameState,
    own: Option<ObjectId>,
    wanted: AsksStatic,
) -> Vec<(&'a GameObject, usize, StaticAbility)> {
    if !could_apply(s, own, wanted) {
        return vec![];
    }
    let _layers = s.layer_session();
    let own = own
        .and_then(|id| s.object(id))
        .filter(|o| {
            !o.is_on_battlefield() && (o.zone != Zone::Command || s.card_in_command_zone(o.id))
        })
        // One waiting on the stack is among the static sources (113.6g);
        // one resolving isn't any more.
        .filter(|o| {
            !(o.has_static_working_on_the_stack() && s.static_sources().any(|src| src.id == o.id))
        });
    // Rules 614.1 / 603.2c: permanents that left the battlefield earlier in
    // this group of simultaneous events still apply, as they last existed
    // ("if a creature an opponent controls would die, exile it instead"
    // when it's destroyed at the same time as them).
    let departed: Vec<&GameObject> = crate::engine::history::departed_in_group(s)
        .into_iter()
        .filter_map(|(id, _)| s.last_known.get(&id).map(|o| &**o))
        .collect();
    // Rule 113.6b: a card in a graveyard whose static ability says it
    // works there ("as long as this card is in your graveyard, if you would
    // ..., instead ..."), its own or granted (613.1f: "land cards in your
    // graveyard have dredge 2"); only those of its abilities work there.
    let says_graveyard = Ability::works_in_graveyard;
    let in_graveyards = s
        .players
        .iter()
        .flat_map(|p| p.graveyard.iter())
        .filter_map(|id| s.object(*id))
        .filter(|o| own.is_none_or(|own| own.id != o.id))
        .map(|o| (o, s.ability_list(o.id), true))
        .filter(|(_, abilities, _)| abilities.iter().any(says_graveyard));
    // Rule 113.6: off the battlefield, only what it says of itself ("if this
    // card would be put into a graveyard from anywhere"), not of a group
    // that happens to include it.
    let own = own.into_iter().flat_map(|src| {
        let abilities = s.ability_list(src.id);
        statics_at_work(|| s, src, &abilities, |_| true, wanted)
            .into_iter()
            .filter(|(_, _, st)| about_itself(st))
    });
    s.static_sources()
        .map(|src| (src, s.ability_list(src.id), false))
        .chain(in_graveyards)
        .chain(
            departed
                .into_iter()
                .map(|o| (o, crate::state::AbilityList::of(o.card.clone()), false)),
        )
        .flat_map(|(src, abilities, graveyard_only)| {
            let may = |a: &Ability| !graveyard_only || says_graveyard(a);
            statics_at_work(|| s, src, &abilities, may, wanted)
        })
        .chain(own)
        .collect()
}

/// Whether a replacement of an object's move is about its own source alone.
fn about_itself(st: &StaticAbility) -> bool {
    match st {
        StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard { what } | ProposedEvent::Discarded { what, .. },
            ..
        } => what.is_only_itself(),
        _ => true,
    }
}

/// The [`static_effects`] that replace an `event` like this.
pub(crate) fn static_replacements(
    s: &GameState,
    own: Option<ObjectId>,
    event: impl Fn(&ProposedEvent) -> bool,
) -> Vec<(&GameObject, usize, StaticAbility)> {
    static_effects_like(
        s,
        own,
        |st| matches!(st, StaticAbility::Replace { event: replaced, .. } if event(replaced)),
    )
}

/// What replacement effects make of a keyword action: an effect to follow,
/// with its controller and source, or (`None`) the action itself.
pub(crate) type InsteadStep = Option<(crate::effect::Effect, PlayerId, ObjectId)>;

/// Rule 614.1a: the replacement effects "if [a permanent] would [do a
/// keyword action], instead [effect], then it [does it]"
/// (`Instead::EffectThenEvent`) or "instead it [does it], then [does it]
/// again" (`Instead::Double`) that apply to `object`, controlled by
/// `player`, doing the action `event` matches (connive 701.50, explore
/// 701.44), in the order of rule 616.1, each once (614.5): the effects to
/// follow and the action itself, in order. `verb` describes the event for the client ("connives").
pub(crate) fn effects_then_event(
    s: &mut GameState,
    object: ObjectId,
    player: PlayerId,
    verb: &str,
    event: impl Fn(&crate::ability::ProposedEvent) -> Option<&crate::target::ObjectFilter>,
) -> Vec<InsteadStep> {
    let mut steps: Vec<InsteadStep> = vec![None];
    apply_all(
        s,
        &mut steps,
        player,
        Target::Object(object),
        |s, _| {
            msg!(
                "replacement-event-keyword-action",
                card = s.name_arg(object),
                action = verb
            )
        },
        |s, _| {
            static_effects(s, None)
                .into_iter()
                .filter_map(|(src, index, st)| match st {
                    StaticAbility::Replace {
                        event: replaced,
                        instead:
                            instead @ (crate::ability::Instead::EffectThenEvent(_)
                            | crate::ability::Instead::Double),
                    } if event(&replaced).is_some_and(|what| {
                        crate::engine::targets::matches_now_or_last_known(
                            s,
                            what,
                            object,
                            Asker::new(src.controller, Some(src.id)),
                        )
                    }) =>
                    {
                        let effect = match instead {
                            crate::ability::Instead::EffectThenEvent(effect) => {
                                Some((*effect, src.controller, src.id))
                            }
                            _ => None,
                        };
                        Some(Applicable::of_static(src, index, effect))
                    }
                    _ => None,
                })
                .collect()
        },
        |_, steps, found| {
            *steps = match found {
                // Rule 616.1f: the event that's left, and it alone, is what
                // the next effect may modify.
                Some(effect) => steps
                    .drain(..)
                    .flat_map(|step| match step {
                        None => vec![Some(effect.clone()), None],
                        done => vec![done],
                    })
                    .collect(),
                None => steps
                    .drain(..)
                    .flat_map(|step| match step {
                        None => vec![None, None],
                        done => vec![done],
                    })
                    .collect(),
            }
        },
    );
    steps
}
