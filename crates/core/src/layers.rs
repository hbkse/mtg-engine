//! The layer system (rule 613): an object's current characteristics are
//! its copiable values with every applicable continuous effect applied,
//! layer by layer.
//!
//! Rules embodied here:
//! - 613.1: characteristics start from the object itself and continuous
//!   effects apply in layers: 613.1a layer 1 (copiable values: copy
//!   effects are applied as a permanent enters, rules 707.5 / 613.2a (613.2:
//!   layer 1's sublayers), so the object's `card` already holds them;
//!   613.2b: layer 1b replaces a face-down spell's or permanent's with the
//!   face-down characteristics (708.2, `mechanics::face_down`); 613.2c: after layer 1 they are
//!   the copiable values this computation starts from); 613.1b layer 2
//!   (`engine::control` keeps `GameObject::controller` as the
//!   control-changing effects say, which the filters read); 613.1d layer 4 (types), 613.1e layer 5 (color), 613.1f
//!   layer 6 (abilities added and removed) and 613.1g layer 7 (power and
//!   toughness) are applied here, in that order (`LAYERS`).
//! - 613.4 / 613.4a-d: layer 7 in sublayers: 7a characteristic-defining
//!   abilities, 7b effects that set power and toughness, 7c effects and
//!   counters that modify them, 7d effects that switch them.
//! - 613.3: within layers 2-6 (and 613.4a: first in layer 7), effects from
//!   characteristic-defining abilities apply before all others.
//! - 613.7 / 613.7b: within a layer, effects apply in timestamp order;
//!   613.7a: an effect from a static ability has the timestamp of the
//!   object it's on, or of the effect that granted the ability, whichever
//!   is later; 613.7d: objects get theirs as they enter a zone.
//! - 613.8 / 613.8a-c: dependency overrides timestamps: an effect depends on
//!   another in the same layer (and both or neither from
//!   characteristic-defining abilities) if applying the other would change
//!   its existence, what it applies to or what it does to them; a dependent
//!   effect waits until what it depends on has applied, the order is
//!   re-evaluated after each effect applies, and the effects of a
//!   dependency loop apply in timestamp order (`Sweep::next`).
//! - 613.6: an effect that started to apply in one layer keeps applying to
//!   the same objects in later layers, even if the ability generating it is
//!   removed meanwhile (`Started`).
//! - 613.9: one effect can override another: whatever applies later in the
//!   order wins ("has flying" and "loses all abilities" by timestamp);
//!   113.10c: of effects adding and removing the same ability the most
//!   recent generally prevails (101.2a: "can't" doesn't beat "gains").
//! - 611.2c: effects from resolved spells and abilities apply to the objects
//!   they were locked to (`ContinuousEffect::affected`); 611.3a: effects of
//!   static abilities apply to whatever matches at the moment, while the
//!   source has the ability (and "as long as" conditions hold).
//! - 604.3 / 604.3a: characteristic-defining abilities ("*/*") function in
//!   every zone (113.6a, 208.2a); 208.5 is respected by leaving an unset
//!   power unset.
//! - 305.6: an object with a basic land type has that type's intrinsic mana
//!   ability; 305.7: an effect that sets a land's subtype to basic land
//!   types makes it lose its old land types and every ability from its
//!   rules text, and it gains the new types' mana abilities (in layer 4).
//!
//! The whole board is worked out at once, as 613.1 describes it (`sweep`):
//! each layer's effects, one after the other, each on every object it
//! applies to, before the next layer. A question asked meanwhile (an "as
//! long as" condition, a filter, an amount) is answered with every object as
//! the effects so far have left it. The board is every permanent, and the
//! objects elsewhere that some effect may apply to; any other object is just
//! its copiable values (`plain`).
//!
//! A thread-local session keeps the results for the duration of one
//! outermost query on one `GameState`, and the next session starts from what
//! of them still holds (`Carried::kept_for`).
//!
//! Performance: characteristics are shared, not copied. An object's
//! `card` is an `Arc`; a computation starts from it and copies it
//! (`Arc::make_mut`) only once an effect actually changes something, and
//! the memo hands out `Arc`s. Effects refer to the abilities that generate
//! them (`Listed`) instead of cloning them.

use crate::ability::{Ability, Keyword, StaticAbility};
use crate::card::CardDefinition;
use crate::card_table::CardTable;
use crate::effect::{Amount, CharacteristicChanges};
use crate::engine::asker::Asker;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{Color, ManaType};
use crate::object::{AbilityIdentity, CounterKind, GameObject};
use crate::reads::{self, Parts};
use crate::shared::Shared;
use crate::state::{ActiveStatics, ContinuousEffectKind, GameState};
use crate::target::{FilterZone, ObjectFilter, Predicate, SharedQuality, SourceRelation};
use crate::zone::Zone;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

/// The layers and sublayers computed here, in order (rules 613.1, 613.4).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Layer {
    /// Layer 4: type-changing effects (613.1d).
    Type,
    /// Layer 5: color-changing effects (613.1e).
    Color,
    /// Layer 6: ability-adding and -removing effects (613.1f).
    Ability,
    /// Layer 7a: characteristic-defining power/toughness (613.4a).
    PtDefine,
    /// Layer 7b: setting power/toughness (613.4b), such as effects that
    /// set base power and toughness (208.4a).
    PtSet,
    /// Layer 7c: modifying power/toughness, counters included (613.4c).
    PtModify,
    /// Layer 7d: switching power and toughness (613.4d).
    PtSwitch,
}

const LAYERS: [Layer; 7] = [
    Layer::Type,
    Layer::Color,
    Layer::Ability,
    Layer::PtDefine,
    Layer::PtSet,
    Layer::PtModify,
    Layer::PtSwitch,
];

/// An object's characteristics partway through the layers, with where each
/// ability is from. Cheap to clone: the card is shared until something
/// changes it.
#[derive(Clone, Debug)]
struct Partial {
    card: Arc<CardDefinition>,
    granted: Shared<Vec<Granted>>,
}

/// Where one of an object's abilities is from.
#[derive(Clone, Debug, PartialEq)]
struct Granted {
    /// The timestamp of the effect that granted it (for rule 613.7a);
    /// `None` for the object's own.
    at: Option<u64>,
    from: Origin,
}

/// Which ability it is, whatever else the object gains or loses: what an
/// `AbilityIdentity` is made of (`identity`).
#[derive(Clone, Debug, PartialEq)]
enum Origin {
    /// The object's own: its index among them.
    Own(usize),
    /// Given by an ability of another object (or of itself): that object,
    /// which of its abilities, and which of those it gives.
    From(Arc<(ObjectId, Origin, usize)>),
    /// Given by the effect with that timestamp (of a resolved spell or
    /// ability, a counter, ...).
    Effect(u64, usize),
    /// Given by a rule (305.6, 702.147a).
    Rules(usize),
}

impl Partial {
    fn new(card: Arc<CardDefinition>) -> Self {
        let own = |i| Granted {
            at: None,
            from: Origin::Own(i),
        };
        let granted = (0..card.abilities.len()).map(own).collect::<Vec<_>>();
        Partial {
            card,
            granted: granted.into(),
        }
    }

    /// The characteristics, to change them (copied first if shared).
    fn card_mut(&mut self) -> &mut CardDefinition {
        Arc::make_mut(&mut self.card)
    }

    /// The ability `c` gives it: the `nth` of those it gives (counted here
    /// for an effect that isn't a static ability's).
    fn grant(&mut self, ability: Ability, c: &Effect, nth: usize) {
        let from = match (c.source, &c.ability) {
            (Some(source), Some(ability)) => Origin::From(Arc::new((source, ability.clone(), nth))),
            _ => {
                let of_it =
                    |g: &&Granted| matches!(g.from, Origin::Effect(t, _) if t == c.timestamp);
                Origin::Effect(c.timestamp, self.granted.iter().filter(of_it).count())
            }
        };
        self.grant_from(ability, c.timestamp, from);
    }

    fn grant_from(&mut self, ability: Ability, timestamp: u64, from: Origin) {
        self.card_mut().abilities.push(ability);
        self.granted.push(Granted {
            at: Some(timestamp),
            from,
        });
    }

    /// An ability the rules give it, not an effect.
    fn add_by_rule(&mut self, ability: Ability) {
        self.card_mut().abilities.push(ability);
        self.granted_by_rule(None);
    }

    /// Notes that the rules gave it the ability just added.
    fn granted_by_rule(&mut self, at: Option<u64>) {
        let by_rule = |g: &&Granted| matches!(g.from, Origin::Rules(_));
        let nth = self.granted.iter().filter(by_rule).count();
        self.granted.push(Granted {
            at,
            from: Origin::Rules(nth),
        });
    }

    /// Where each ability is from.
    fn origin(&self, index: usize) -> Option<Origin> {
        self.granted.get(index).map(|g| g.from.clone())
    }

    /// When each ability was granted.
    fn granted_at(&self, index: usize) -> Option<u64> {
        self.granted.get(index)?.at
    }

    fn clear_abilities(&mut self) {
        if !self.card.abilities.is_empty() {
            self.card_mut().abilities.clear();
        }
        self.granted.clear();
    }
}

/// What the layer system knows about an object on the board.
#[derive(Clone, Debug, PartialEq)]
struct Done {
    /// The final characteristics.
    card: Arc<CardDefinition>,
    /// Where each of its abilities is from.
    granted: Shared<Vec<Granted>>,
    /// Its power once layers 7a-b were applied: its base power (208.4b).
    base_power: Option<i32>,
    /// Its base toughness, likewise.
    base_toughness: Option<i32>,
    /// The parts of the state its own abilities made this read, beside the
    /// object itself (see `Carried::kept_for`).
    reads: Parts,
}

/// The characteristics of every object some effect may apply to.
#[derive(Clone)]
struct Board {
    done: BTreeMap<ObjectId, Done>,
    /// Objects to work out, with everything else as it is (`Board::alone`).
    missing: Vec<ObjectId>,
    /// What the static abilities that apply in the layers come from.
    sources: Rc<[ObjectId]>,
    /// The zones besides the battlefield where some static ability's effect
    /// may apply.
    zones: Rc<[FilterZone]>,
    /// What those static abilities read.
    reads: Parts,
    /// The static abilities' effects, layer by layer, as each started to
    /// apply: what applies to an object worked out alone.
    applied: Rc<Vec<(Layer, Effect)>>,
    /// Some effect could depend on another in its layer (613.8a), so the
    /// order is only right for the board as a whole.
    ordered_by_dependency: bool,
    /// Some effect asks about other objects what a later layer can change
    /// (`Waiting::looks_ahead`): only right with the whole board at the
    /// same layer (613.1).
    looks_ahead: bool,
    /// Some permanent says "[filter] can't have [keyword]" (113.11).
    bans: bool,
}

/// An object while the layers are being applied.
#[derive(Clone)]
struct Now {
    partial: Partial,
    /// Its base power, once layer 7b was applied.
    base_power: Option<Option<i32>>,
    /// Its base toughness, likewise.
    base_toughness: Option<Option<i32>>,
    reads: Parts,
}

/// One outermost query's memo.
struct Session {
    state: usize,
    /// The state the memo came from, if all of it holds for this one too.
    /// (Boxed: a state is kilobytes, and this is passed on with every
    /// session opened and closed.)
    snapshot: Option<Box<GameState>>,
    /// Something was worked out in this session, so it's known to hold for
    /// this state only.
    added: bool,
    board: Option<Board>,
    /// Objects no effect applies to (`plain`).
    plain: BTreeMap<ObjectId, Arc<CardDefinition>>,
    /// The objects the layers are being applied to, as they are so far
    /// (`None` if none are).
    now: Option<BTreeMap<ObjectId, Now>>,
    /// Whether some effect could give an object a static ability
    /// (`statics_may_be_granted`), once asked.
    statics_may_be_granted: Option<bool>,
    /// The static abilities that apply now (rules 604.2, 611.3a) of the
    /// objects asked about so far (`active_statics_once`).
    active_statics: BTreeMap<ObjectId, ActiveStatics>,
    /// The memo holds something worked out for another state or apart from
    /// the board, not yet compared with fresh results (`check_memo`).
    #[cfg(debug_assertions)]
    unchecked: bool,
}

impl Session {
    /// A session for the state at `address`, knowing what `carried` did.
    fn new(address: usize, carried: Option<Carried>) -> Session {
        #[cfg(debug_assertions)]
        let unchecked = carried.is_some();
        let (snapshot, board, plain) = match carried {
            Some(c) => (c.state, Some(c.board), c.plain),
            None => (None, None, BTreeMap::new()),
        };
        Session {
            state: address,
            snapshot,
            added: false,
            board,
            plain,
            now: None,
            statics_may_be_granted: None,
            active_statics: BTreeMap::new(),
            #[cfg(debug_assertions)]
            unchecked,
        }
    }
}

/// What a closed session knew, kept for the next one: most states differ
/// from the last one asked about in ways that change few characteristics.
struct Carried {
    /// The state it was worked out for (`None`: the one it's being kept
    /// for).
    state: Option<Box<GameState>>,
    board: Board,
    plain: BTreeMap<ObjectId, Arc<CardDefinition>>,
}

/// What the abilities of `card` read in the layers.
fn card_reads(card: &CardDefinition) -> Parts {
    card.abilities
        .iter()
        .fold(Parts::NONE, |all, a| all | reads::ability_reads(a))
}

/// Whether what `o` is can change other objects' characteristics by more
/// than the static abilities that make it one of the `sources`.
fn influences_others(o: &GameObject) -> bool {
    // Rules 613.2a / 707.2c: what it's attached to is a copy.
    o.chosen_copy_values.is_some()
        // Rule 122.1j.
        || o.counter(&CounterKind::hone()) > 0
        // Rule 113.11 (`banned_keywords`); rule 612.1: it changes the text of
        // every permanent and spell.
        || o.card.abilities.iter().any(|a| {
            could_ban_keywords(a)
                || matches!(
                    a,
                    Ability::Static(
                        StaticAbility::ColorWordsBecomeChosen
                            // Rule 612.6: whatever text it has.
                            | StaticAbility::HasFullTextOfTopGraveyardCard { .. }
                    )
                )
        })
}

/// Whether `a` is or grants "[filter] can't have [keyword]".
fn could_ban_keywords(a: &Ability) -> bool {
    let Ability::Static(st) = a else { return false };
    let mut st: &StaticAbility = st;
    while let StaticAbility::Conditional { ability, .. }
    | StaticAbility::MayIgnore { ability, .. } = st
    {
        st = ability;
    }
    match st {
        StaticAbility::CantHaveKeyword { .. } => true,
        StaticAbility::GrantAbility { ability, .. } => could_ban_keywords(ability),
        StaticAbility::SetCharacteristics { changes, .. } => {
            changes.add_abilities.iter().any(could_ban_keywords)
        }
        _ => false,
    }
}

impl Carried {
    /// What of it holds for `s`: each result until something it was worked
    /// out from has changed (rule 611.3a). An object's characteristics come
    /// from
    /// - the object itself, and the resolved effects on it (611.2c);
    /// - the permanents and emblems whose static abilities apply in the
    ///   layers (`sources`), and what those abilities' conditions, filters
    ///   and amounts read (`Board::reads`);
    /// - what its own abilities read (its `Done::reads`).
    ///
    /// `None` if the board has to be worked out again.
    fn kept_for(mut self, s: &GameState) -> Option<Carried> {
        let mut old = self.state.take()?;
        if self.board.bans
            || !CardTable::ptr_eq(&old.card_table, &s.card_table) && old.card_table != s.card_table
        {
            return None;
        }
        // Rule 611.2c: the objects whose resolved effects changed.
        let mut dropped: Vec<ObjectId> = vec![];
        let mut effects_read = Parts::NONE;
        let effects_changed = old.continuous_effects != s.continuous_effects;
        for (these, others) in [
            (&old.continuous_effects, &s.continuous_effects),
            (&s.continuous_effects, &old.continuous_effects),
        ]
        .into_iter()
        .take(if effects_changed { 2 } else { 1 })
        {
            for e in these {
                let Some(read) = reads::effect_reads(&e.kind) else {
                    continue;
                };
                effects_read |= read;
                if effects_changed && !others.contains(e) {
                    if match &e.kind {
                        ContinuousEffectKind::GainAbility(a) => could_ban_keywords(a),
                        ContinuousEffectKind::RulesText { abilities, .. } => {
                            abilities.iter().any(could_ban_keywords)
                        }
                        _ => false,
                    } {
                        return None;
                    }
                    dropped.extend(&e.affected);
                }
            }
        }

        // The objects that changed, and where.
        let mut changed = Parts::NONE;
        let mut influenced = false;
        let mut note = |id: ObjectId, a: Option<&GameObject>, b: Option<&GameObject>| {
            let parts = match (a, b) {
                (Some(a), Some(b)) => reads::object_changes(a, b),
                (a, b) => a.into_iter().chain(b).fold(Parts::NONE, |parts, o| {
                    parts | Parts::of_zone(o.zone) | Parts::STATUS | Parts::RECORDS
                }),
            };
            changed |= parts;
            if parts.meets(Parts::ALL_ZONES) {
                dropped.push(id);
                influenced |= a.into_iter().chain(b).any(influences_others);
            }
        };
        let (mut before, mut after) = (old.objects.iter().peekable(), s.objects.iter().peekable());
        while !Shared::ptr_eq(&old.objects, &s.objects) {
            match (before.peek(), after.peek()) {
                (Some((a, x)), Some((b, y))) if a == b => {
                    if !Shared::ptr_eq(x, y) {
                        note(**a, Some(x), Some(y));
                    }
                    before.next();
                    after.next();
                }
                (Some((a, x)), b) if b.is_none_or(|(b, _)| *a < b) => {
                    note(**a, Some(x), None);
                    before.next();
                }
                (_, Some((b, y))) => {
                    note(**b, None, Some(y));
                    after.next();
                }
                _ => break,
            }
        }
        // Rule 614.12: a permanent whose entering is being worked out is out
        // of the battlefield's list meanwhile (`without_on_battlefield`).
        if old.battlefield != s.battlefield {
            let missing = |a: &GameState, b: &GameState| -> Vec<ObjectId> {
                let gone = a
                    .battlefield
                    .iter()
                    .filter(|id| !b.battlefield.contains(id));
                gone.copied().collect()
            };
            for id in missing(&old, s).into_iter().chain(missing(s, &old)) {
                if let (Some(_), Some(o)) = (old.objects.get(&id), s.objects.get(&id)) {
                    note(id, None, Some(o));
                }
            }
        }
        if influenced {
            return None;
        }

        // The same sources, none of them changed: else anything may be.
        let lists_changed = old.battlefield != s.battlefield
            || old.command != s.command
            || !old
                .stack
                .iter()
                .map(|e| &e.source)
                .eq(s.stack.iter().map(|e| &e.source))
            || old.resolving_spell_off_stack() != s.resolving_spell_off_stack()
            || old
                .players
                .iter()
                .zip(&s.players)
                .any(|(a, b)| a.graveyard != b.graveyard);
        let board = &mut self.board;
        if (!dropped.is_empty() || lists_changed) && *list_sources(s) != *board.sources {
            return None;
        }
        let shared_reads = effects_read | board.reads;
        let wanted = board
            .done
            .values()
            .fold(shared_reads, |all, d| all | d.reads);
        changed |= reads::state_changes(&old, s, wanted);
        // What reads something that changed goes; and since it may have
        // changed itself, what reads where it is goes too.
        let mut at = 0;
        loop {
            while let Some(id) = dropped.get(at) {
                at += 1;
                if board.sources.contains(id) {
                    return None;
                }
                for o in [old.object(*id), s.object(*id)].into_iter().flatten() {
                    changed |= Parts::of_zone(o.zone);
                }
                board.done.remove(id);
                self.plain.remove(id);
            }
            if shared_reads.meets(changed) {
                return None;
            }
            dropped.extend(
                board
                    .done
                    .iter()
                    .filter(|(_, d)| d.reads.meets(changed))
                    .map(|(id, _)| *id),
            );
            if at == dropped.len() {
                break;
            }
        }
        // A permanent phasing in or out, or the like, is an object that
        // changed; the lists alone say which are on the battlefield.
        if dropped.is_empty() && !lists_changed {
            // All of it holds for both states: until something is worked
            // out for this one, there's no need to copy it. Its objects are
            // shared, though: with them, the next state is compared with
            // the objects as they are now, not once more with how they were
            // before a change that nothing here reads.
            old.objects = s.objects.clone();
            self.state = Some(old);
            return Some(self);
        }
        dropped.append(&mut board.missing);
        dropped.sort_unstable();
        dropped.dedup();
        dropped.retain(|id| s.object(*id).is_some_and(|o| on_board(s, o, &board.zones)));
        // Rule 613.8a: the order may be another with them there.
        if !dropped.is_empty() && (board.ordered_by_dependency || board.looks_ahead) {
            return None;
        }
        board.missing = dropped;
        Some(self)
    }
}

thread_local! {
    static SESSIONS: RefCell<Vec<Session>> = const { RefCell::new(Vec::new()) };
    static CARRIED: RefCell<Option<Carried>> = const { RefCell::new(None) };
    /// How many objects the layers were applied to on this thread
    /// (`computations`).
    static COMPUTED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has computed an object's characteristics
/// through the layers: what tests bound the layer system's work by.
pub(crate) fn computations() -> u64 {
    COMPUTED.with(|c| c.get())
}

/// `f()`, which neither uses nor leaves results kept from the last session,
/// and whose work isn't counted (`computations`).
#[cfg(debug_assertions)]
pub(crate) fn with_carried_aside<R>(f: impl FnOnce() -> R) -> R {
    let kept = CARRIED.with(|c| c.borrow_mut().take());
    let computed = computations();
    let result = f();
    COMPUTED.with(|c| c.set(computed));
    CARRIED.with(|c| *c.borrow_mut() = kept);
    result
}

/// Forgets the results kept from the last session.
pub(crate) fn forget_carried() {
    CARRIED.with(|c| *c.borrow_mut() = None);
}

fn address(s: &GameState) -> usize {
    s as *const GameState as usize
}

fn in_session(s: &GameState) -> bool {
    SESSIONS.with(|v| v.borrow().last().is_some_and(|x| x.state == address(s)))
}

/// Runs `f` with a layer session for `s` open, so every characteristics
/// query inside shares one memo. Only call it where `s` can't change.
pub(crate) fn with_session<R>(s: &GameState, f: impl FnOnce() -> R) -> R {
    let _scope = session(s);
    f()
}

/// A layer session kept open for as long as this lives (see
/// `with_session`), for a function that asks many questions of a state it
/// only reads; nothing if one is open already.
pub(crate) struct SessionScope<'a> {
    /// The state it opened a session for (`None` if one was open already).
    opened: Option<&'a GameState>,
}

impl Drop for SessionScope<'_> {
    fn drop(&mut self) {
        let Some(state) = self.opened else { return };
        let Some(session) = SESSIONS.with(|s| s.borrow_mut().pop()) else {
            return;
        };
        let Some(board) = session.board else { return };
        let carried = Carried {
            state: Some(
                session
                    .snapshot
                    .filter(|_| !session.added)
                    .unwrap_or_else(|| Box::new(state.clone())),
            ),
            board,
            plain: session.plain,
        };
        CARRIED.with(|c| *c.borrow_mut() = Some(carried));
    }
}

/// `work_out(s)`, which reads nothing but the state, worked out once for as
/// long as a session for `s` is open.
pub(crate) fn statics_may_be_granted(s: &GameState, work_out: fn(&GameState) -> bool) -> bool {
    if !in_session(s) {
        return work_out(s);
    }
    if let Some(known) = with_top(|t| t.statics_may_be_granted) {
        return known;
    }
    let found = work_out(s);
    with_top(|t| t.statics_may_be_granted = Some(found));
    found
}

/// `work_out()`, the static abilities of `id` that apply in `s`, worked out
/// once for as long as a session for `s` is open. Not while the layers are
/// being applied: which conditions hold may change from one to the next.
pub(crate) fn active_statics_once(
    s: &GameState,
    id: ObjectId,
    work_out: impl FnOnce() -> ActiveStatics,
) -> ActiveStatics {
    if !in_session(s) || with_top(|t| t.now.is_some()) {
        return work_out();
    }
    if let Some(known) = with_top(|t| t.active_statics.get(&id).cloned()) {
        return known;
    }
    let found = work_out();
    with_top(|t| t.active_statics.insert(id, found.clone()));
    found
}

pub(crate) fn session(s: &GameState) -> SessionScope<'_> {
    if in_session(s) {
        return SessionScope { opened: None };
    }
    // Start from the last session's results: those this state leaves as
    // they were.
    let carried = CARRIED
        .with(|c| c.borrow_mut().take())
        .and_then(|c| c.kept_for(s));
    let session = Session::new(address(s), carried);
    SESSIONS.with(|v| v.borrow_mut().push(session));
    SessionScope { opened: Some(s) }
}

fn with_top<R>(f: impl FnOnce(&mut Session) -> R) -> R {
    SESSIONS.with(|v| f(v.borrow_mut().last_mut().expect("layer session")))
}

/// In builds with debug assertions, so in every test: what the memo kept
/// from another state, or worked out apart from the board, must be what
/// working everything out from nothing gives. Once a session, since a
/// session's state doesn't change.
#[cfg(debug_assertions)]
fn check_memo(s: &GameState) {
    let kept =
        with_top(|t| std::mem::take(&mut t.unchecked).then(|| (t.board.clone(), t.plain.clone())));
    let Some((Some(board), plain)) = kept else {
        return;
    };
    let computed = computations();
    SESSIONS.with(|v| v.borrow_mut().push(Session::new(address(s), None)));
    let whole = Board::whole(s);
    let again: Vec<_> = plain
        .keys()
        .filter_map(|id| Some((*id, self::plain(s, s.object(*id)?))))
        .collect();
    SESSIONS.with(|v| v.borrow_mut().pop());
    COMPUTED.with(|c| c.set(computed));
    for (id, fresh) in &whole.done {
        let kept = board.done.get(id);
        assert!(
            kept.is_some_and(|d| d.card == fresh.card
                && (d.base_power, d.base_toughness) == (fresh.base_power, fresh.base_toughness)),
            "the layer memo's answer for {id:?} is stale (rule 613):\nkept {kept:#?}\nfresh {fresh:#?}"
        );
    }
    assert_eq!(
        board.done.len(),
        whole.done.len(),
        "the layer memo has objects no effect applies to (rule 613)"
    );
    for (id, fresh) in again {
        assert_eq!(
            plain[&id], fresh,
            "the layer memo's answer for {id:?} is stale (rule 613)"
        );
    }
}

/// The board is worked out for `s`, unless that's happening now.
fn ready(s: &GameState) {
    enum Need {
        Nothing,
        Whole,
        Alone(Board),
    }
    let need = with_top(|t| {
        if t.now.is_some() {
            return Need::Nothing;
        }
        match &mut t.board {
            None => Need::Whole,
            Some(b) if b.missing.is_empty() => Need::Nothing,
            Some(b) => Need::Alone(b.clone()),
        }
    });
    let board = match need {
        Need::Nothing => None,
        Need::Whole => Some(Board::whole(s)),
        Need::Alone(board) => Some(board.alone(s).unwrap_or_else(|| Board::whole(s))),
    };
    if board.is_some() {
        with_top(|t| {
            t.added = true;
            t.board = board;
        });
    }
    #[cfg(debug_assertions)]
    if with_top(|t| t.now.is_none()) {
        crate::lookups::unnoted(|| check_memo(s));
    }
}

/// What `on_board` knows of the object, during the layers as they leave it
/// so far; for an object on no board, `plain`.
fn known<R>(
    s: &GameState,
    id: ObjectId,
    now: impl Fn(&Now) -> R,
    done: impl Fn(&Done) -> R,
    otherwise: impl Fn(&Arc<CardDefinition>) -> R,
) -> Option<R> {
    // Mostly the session is open and the object worked out already.
    let worked_out = SESSIONS.with(|v| {
        let sessions = v.borrow();
        let t = sessions.last().filter(|t| t.state == address(s))?;
        #[cfg(debug_assertions)]
        if t.unchecked {
            return None;
        }
        match (&t.now, &t.board) {
            (Some(objects), _) => objects.get(&id).map(&now),
            (None, Some(b)) if b.missing.is_empty() => {
                let on_board = b.done.get(&id).map(&done);
                on_board.or_else(|| t.plain.get(&id).map(&otherwise))
            }
            _ => None,
        }
    });
    if worked_out.is_some() {
        return worked_out;
    }
    let obj = s.object(id)?;
    let _session = session(s);
    ready(s);
    with_top(|t| {
        if let Some(n) = t.now.as_ref().and_then(|now| now.get(&id)) {
            return Some(now(n));
        }
        if let Some(d) = t.board.as_ref().and_then(|b| b.done.get(&id)) {
            return Some(done(d));
        }
        let card = t.plain.entry(id).or_insert_with(|| {
            t.added = true;
            plain(s, obj)
        });
        Some(otherwise(card))
    })
}

/// Where the ability numbered `index` among those the object has now is
/// from.
fn origin(s: &GameState, id: ObjectId, index: usize) -> Option<Origin> {
    known(
        s,
        id,
        |n| n.partial.origin(index),
        |d| d.granted.get(index).map(|g| g.from.clone()),
        // No effect applies to it: its own, then those the rules give it.
        |card| {
            (index < card.abilities.len()).then(|| {
                let own = s.object(id).map_or(0, |o| starting(s, o).granted.len());
                match index.checked_sub(own) {
                    None => Origin::Own(index),
                    Some(nth) => Origin::Rules(nth),
                }
            })
        },
    )?
}

/// Which ability the one numbered `index` among those the object has now
/// is, whatever else the object gains or loses; `None` if it has none.
pub(crate) fn identity(s: &GameState, id: ObjectId, index: usize) -> Option<AbilityIdentity> {
    Some(identify(s, id, &origin(s, id, index)?))
}

fn identify(s: &GameState, id: ObjectId, origin: &Origin) -> AbilityIdentity {
    match origin {
        Origin::Own(index) => {
            let (card, index) = s
                .object(id)
                .map_or((String::new(), *index), |o| own_ability(s, o, *index));
            AbilityIdentity::Own { card, index }
        }
        Origin::From(from) => {
            let (object, ability, nth) = &**from;
            AbilityIdentity::From {
                object: *object,
                ability: Box::new(identify(s, *object, ability)),
                nth: *nth,
            }
        }
        Origin::Effect(timestamp, nth) => AbilityIdentity::Effect {
            timestamp: *timestamp,
            nth: *nth,
        },
        Origin::Rules(nth) => AbilityIdentity::Rules { nth: *nth },
    }
}

/// The card (or face) `obj` is or is a copy of, by its name, and which of
/// that card's abilities the object's own ability `index` is. Rule 709.5c:
/// a Room's is one of the half it's on, which unlocking the other half
/// doesn't change.
fn own_ability(s: &GameState, obj: &GameObject, index: usize) -> (String, usize) {
    // Rule 731.2e: a merged permanent's are its components' together
    // (`mechanics::merge` keeps their indexes true).
    if obj.merged.is_some() {
        return (String::new(), index);
    }
    let card = starting(s, obj).card;
    if obj.is_on_battlefield()
        && let Some(split) = card.split.as_deref()
    {
        let mut index = index;
        for half in crate::card::SplitHalf::BOTH {
            if !obj.unlocked.contains(&half) {
                continue;
            }
            let half = split.half(half);
            if index < half.abilities.len() {
                return (half.name.clone(), index);
            }
            index -= half.abilities.len();
        }
    }
    (card.name.clone(), index)
}

/// The card (or face) the ability numbered `index` among those the object
/// has now is printed on, with its index there, when it's the object's own:
/// not one it was given, nor one of a merged permanent or of a Room's half.
pub(crate) fn printed_on(
    s: &GameState,
    id: ObjectId,
    index: usize,
) -> Option<(Arc<CardDefinition>, usize)> {
    let obj = s.object(id)?;
    let Origin::Own(own) = origin(s, id, index)? else {
        return None;
    };
    let card = starting(s, obj).card;
    (obj.merged.is_none() && card.split.is_none()).then_some((card, own))
}

/// Whether the ability numbered `index` among those the object has now is
/// given to it by an ability of its own ("12+ | [Abilities]", 722.2).
pub(crate) fn given_by_itself(s: &GameState, id: ObjectId, index: usize) -> bool {
    matches!(origin(s, id, index), Some(Origin::From(from)) if from.0 == id)
}

/// Rule 613: the object's current characteristics.
pub(crate) fn characteristics(s: &GameState, id: ObjectId) -> Option<Arc<CardDefinition>> {
    known(
        s,
        id,
        |n| n.partial.card.clone(),
        |d| d.card.clone(),
        |c| c.clone(),
    )
}

/// Rules 601.2a / 601.3e: the characteristics `card` has as the spell
/// `player` casts from the object `id` (its face, half or inset spell being
/// cast): what the continuous effects that apply to it once it's on the
/// stack under their control make of it. Those of a spell already there are
/// `card`.
pub(crate) fn as_spell<'a>(
    s: &GameState,
    card: &'a CardDefinition,
    player: PlayerId,
    id: ObjectId,
) -> Cow<'a, CardDefinition> {
    let from_elsewhere = s.object(id).is_some_and(|o| o.zone != Zone::Stack);
    if !from_elsewhere || !reach_spells(s) {
        return Cow::Borrowed(card);
    }
    let mut proposed = s.clone();
    // Rule 400.7: the spell is a new object, which effects on the card
    // where it was don't apply to.
    if s.continuous_effects
        .iter()
        .any(|e| e.affected.contains(&id))
    {
        for e in proposed.continuous_effects.iter_mut() {
            e.affected.retain(|a| *a != id);
        }
    }
    if let Some(o) = proposed.object_mut(id) {
        o.zone = Zone::Stack;
        o.controller = player;
        o.face_down = o.face_down_as.is_some();
        o.card = Arc::new(card.clone());
    }
    match characteristics(&proposed, id) {
        Some(spell) => Cow::Owned(Arc::unwrap_or_clone(spell)),
        None => Cow::Borrowed(card),
    }
}

/// Whether some static ability's effect may apply to spells in the layers.
fn reach_spells(s: &GameState) -> bool {
    let _session = session(s);
    ready(s);
    with_top(|t| {
        t.now.is_none()
            && t.board.as_ref().is_some_and(|b| {
                b.zones
                    .iter()
                    .any(|z| crate::engine::targets::zone_ok(*z, Zone::Stack))
            })
    })
}

/// Rule 208.4b: the object's base power, after layers 7a-b.
pub(crate) fn base_power(s: &GameState, id: ObjectId) -> Option<i32> {
    known(
        s,
        id,
        // Asked before layer 7b is done: what it is so far.
        |n| n.base_power.unwrap_or(n.partial.card.power),
        |d| d.base_power,
        |c| c.power,
    )
    .flatten()
}

/// Rule 208.4b: the object's base toughness, after layers 7a-b.
pub(crate) fn base_toughness(s: &GameState, id: ObjectId) -> Option<i32> {
    known(
        s,
        id,
        |n| n.base_toughness.unwrap_or(n.partial.card.toughness),
        |d| d.base_toughness,
        |c| c.toughness,
    )
    .flatten()
}

/// The characteristics `StaticAbility::HasFullTextOfTopGraveyardCard`, if
/// `card` has it, gives the permanent `obj` now: `None` if it gives nothing.
fn full_text_of_top_graveyard_card(
    s: &GameState,
    obj: &GameObject,
    card: &CardDefinition,
) -> Option<CardDefinition> {
    let (filter, with) = card.abilities.iter().find_map(|a| match a {
        Ability::Static(StaticAbility::HasFullTextOfTopGraveyardCard { filter, with }) => {
            Some((filter, with))
        }
        _ => None,
    })?;
    // Rule 404.2: the top card is the one put there last.
    crate::lookups::note_graveyard_order();
    let top = *s.player(obj.controller).graveyard.last()?;
    let printed = &s.object(top)?.card;
    let matches = crate::engine::targets::matches_with_characteristics(
        s,
        filter,
        printed,
        obj.controller,
        top,
        Zone::Graveyard(obj.controller),
        Asker::new(obj.controller, Some(obj.id)),
    );
    if !matches {
        return None;
    }
    let mut text = (**printed).clone();
    // It's still this permanent: a token stays one, and it isn't represented
    // by a double-faced card because that card is (712.9).
    text.is_token = card.is_token;
    text.double_faced = None;
    text.abilities.extend(with.iter().cloned());
    Some(text)
}

/// The characteristics of an object no effect applies to: its copiable
/// values, with what the rules add to any object.
fn plain(s: &GameState, obj: &GameObject) -> Arc<CardDefinition> {
    let mut p = starting(s, obj);
    finish_types(&mut p);
    keyword_triggered_abilities(&mut p);
    p.card
}

/// Whether some effect may apply to the object in the layers: always, on
/// the battlefield; elsewhere, only where a static ability of the board
/// says so (`zones`), or by an effect of its own or a resolved one.
fn on_board(s: &GameState, o: &GameObject, zones: &[FilterZone]) -> bool {
    o.is_on_battlefield()
        || o.bestowed
        || !o.counters.is_empty()
        || zones
            .iter()
            .any(|z| crate::engine::targets::zone_ok(*z, o.zone))
        || o.card
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Static(st) if reads::applies_in_layers(st)))
        || s.continuous_effects
            .iter()
            .any(|e| e.affected.contains(&o.id) && reads::effect_reads(&e.kind).is_some())
}

/// The zones other than the battlefield where what `a` gives in the layers
/// applies (rules 604.2 / 611.3a).
fn zones_of(a: &Ability, out: &mut Vec<FilterZone>) {
    let Ability::Static(st) = a else { return };
    let mut st: &StaticAbility = st;
    while let StaticAbility::Conditional { ability, .. } = st {
        st = ability;
    }
    let mut note = |f: &ObjectFilter| {
        if !matches!(f.zone, FilterZone::Battlefield | FilterZone::Any) && !out.contains(&f.zone) {
            out.push(f.zone);
        }
    };
    match st {
        StaticAbility::ModifyPowerToughness { filter, .. }
        | StaticAbility::HasAbilitiesOf {
            to: Some(filter), ..
        } => note(filter),
        StaticAbility::GrantAbility { filter, ability } => {
            note(filter);
            zones_of(ability, out);
        }
        StaticAbility::SetCharacteristics { filter, changes } => {
            note(filter);
            for a in &changes.add_abilities {
                zones_of(a, out);
            }
        }
        _ => {}
    }
}

impl Board {
    /// Rule 613.1: every layer applied to everything it may apply to.
    fn whole(s: &GameState) -> Board {
        let sources = list_sources(s);
        let mut zones = vec![];
        let granted = s.continuous_effects.iter().flat_map(|e| match &e.kind {
            ContinuousEffectKind::GainAbility(a) => std::slice::from_ref(&**a),
            ContinuousEffectKind::Characteristics(c) => &c.add_abilities[..],
            ContinuousEffectKind::RulesText { abilities, .. } => &abilities[..],
            _ => &[],
        });
        for a in sources
            .iter()
            .filter_map(|id| s.object(*id))
            .flat_map(|o| {
                let copied = o.chosen_copy_values.iter().flat_map(|c| &c.abilities);
                o.card.abilities.iter().chain(copied)
            })
            .chain(granted)
        {
            zones_of(a, &mut zones);
        }
        let ids = s
            .objects
            .values()
            .filter(|o| on_board(s, o, &zones))
            .map(|o| o.id)
            .collect();
        let bans = s.could_have_static(|st| matches!(st, StaticAbility::CantHaveKeyword { .. }));
        let mut sweep = Sweep {
            s,
            ids,
            sources: &sources,
            applied: vec![],
            recorded: None,
            started: vec![],
            ordered_by_dependency: false,
            looks_ahead: false,
            reads: Parts::NONE,
            bans,
        };
        let done = crate::lookups::kept(|| sweep.run());
        let (reads, applied) = (sweep.reads, Rc::new(sweep.applied));
        let ordered_by_dependency = sweep.ordered_by_dependency;
        let looks_ahead = sweep.looks_ahead;
        Board {
            done,
            missing: vec![],
            reads,
            applied,
            ordered_by_dependency,
            looks_ahead,
            sources,
            zones: zones.into(),
            bans,
        }
    }

    /// The layers applied to the objects missing from the board alone, by
    /// the effects that applied to it. They find the others as all the
    /// layers leave them, so if one of their own effects looks ahead, the
    /// whole board has to be worked out: then it's `None`.
    fn alone(mut self, s: &GameState) -> Option<Board> {
        let mut sweep = Sweep {
            s,
            ids: std::mem::take(&mut self.missing),
            sources: &self.sources,
            applied: vec![],
            recorded: Some(self.applied.clone()),
            started: vec![],
            ordered_by_dependency: false,
            looks_ahead: false,
            reads: Parts::NONE,
            bans: self.bans,
        };
        let done = crate::lookups::kept(|| sweep.run());
        if sweep.looks_ahead {
            return None;
        }
        self.done.extend(done);
        Some(self)
    }
}

/// Rule 613.6: an effect that started to apply, and the objects it
/// continues to apply to.
struct Started {
    effect: Effect,
    to: Vec<ObjectId>,
}

/// The layers being applied (rule 613.1). The objects as they are so far
/// are in the session (`Session::now`), where every question asked
/// meanwhile finds them.
struct Sweep<'a> {
    s: &'a GameState,
    ids: Vec<ObjectId>,
    sources: &'a [ObjectId],
    /// Each static ability's effect as it started to apply.
    applied: Vec<(Layer, Effect)>,
    /// For a few objects alone: the effects that apply to the board.
    recorded: Option<Rc<Vec<(Layer, Effect)>>>,
    started: Vec<Started>,
    ordered_by_dependency: bool,
    looks_ahead: bool,
    reads: Parts,
    bans: bool,
}

/// An effect waiting to apply in a layer.
#[derive(Clone)]
struct Waiting {
    effect: Effect,
    /// Rule 613.6: the objects it already applies to, if it started to
    /// apply in an earlier layer.
    to: Option<Vec<ObjectId>>,
    /// The characteristics that decide whether, to what and how it applies.
    looks_at: Parts,
    /// The characteristics it changes.
    changes: Parts,
    /// It asks about objects other than the one it applies to and its
    /// source, and about characteristics this layer or a later one can
    /// change.
    looks_ahead: bool,
}

fn now<R>(f: impl FnOnce(&mut BTreeMap<ObjectId, Now>) -> R) -> R {
    with_top(|t| f(t.now.as_mut().expect("the layers being applied")))
}

/// The object partway through the layers.
fn partial(id: ObjectId) -> Option<Partial> {
    now(|now| now.get(&id).map(|n| n.partial.clone()))
}

impl Sweep<'_> {
    fn run(&mut self) -> BTreeMap<ObjectId, Done> {
        let s = self.s;
        COMPUTED.with(|c| c.set(c.get() + self.ids.len() as u64));
        let start: BTreeMap<ObjectId, Now> = self
            .ids
            .iter()
            .filter_map(|id| s.object(*id))
            .map(|o| {
                let partial = starting(s, o);
                let reads =
                    card_reads(&o.card) | card_reads(&partial.card) | reads::object_reads(o);
                (
                    o.id,
                    Now {
                        partial,
                        base_power: None,
                        base_toughness: None,
                        reads,
                    },
                )
            })
            .collect();
        with_top(|t| t.now = Some(start));
        for layer in LAYERS {
            self.layer(layer);
            match layer {
                Layer::Type => self.each(finish_types),
                Layer::Ability => {
                    if self.bans {
                        self.ban_keywords();
                    }
                    self.each(keyword_triggered_abilities);
                }
                Layer::PtSet => now(|now| {
                    for n in now.values_mut() {
                        n.base_power = Some(n.partial.card.power);
                        n.base_toughness = Some(n.partial.card.toughness);
                    }
                }),
                _ => {}
            }
        }
        let done = with_top(|t| t.now.take()).expect("the layers being applied");
        done.into_iter()
            .map(|(id, n)| {
                let reads = n.reads | card_reads(&n.partial.card);
                (
                    id,
                    Done {
                        card: n.partial.card,
                        granted: n.partial.granted,
                        base_power: n.base_power.flatten(),
                        base_toughness: n.base_toughness.flatten(),
                        reads,
                    },
                )
            })
            .collect()
    }

    fn each(&self, f: impl Fn(&mut Partial)) {
        now(|now| now.values_mut().for_each(|n| f(&mut n.partial)));
    }

    /// Rule 113.11: "[filter] can't have [keyword]": once layer 6 is done,
    /// each object loses every instance of it, however and whenever it was
    /// gained.
    fn ban_keywords(&self) {
        let banned: Vec<_> = self
            .ids
            .iter()
            .map(|id| (*id, banned_keywords(self.s, *id)))
            .filter(|(_, banned)| !banned.is_empty())
            .collect();
        now(|now| {
            for (id, banned) in banned {
                if let Some(n) = now.get_mut(&id) {
                    remove_abilities(&mut n.partial, |a| loses_keyword(a, &banned));
                }
            }
        });
    }

    /// Applies one layer's effects in the order of rules 613.3, 613.7 and
    /// 613.8.
    fn layer(&mut self, layer: Layer) {
        let s = self.s;
        // Rule 613.6: effects that already started to apply.
        let mut waiting: Vec<Waiting> = self
            .started
            .iter()
            .filter(|x| x.effect.view(s).has_part(layer))
            .map(|x| waiting_for(s, layer, x.effect.clone(), Some(x.to.clone())))
            .collect();
        self.looks_ahead |= waiting.iter().any(|w| w.looks_ahead);
        let mut found: Vec<Effect> = vec![];
        // Rule 611.2c: resolved effects, locked to what they affected.
        for (i, e) in s.continuous_effects.iter().enumerate() {
            if resolved_view(&e.kind).has_part(layer)
                && e.affected.iter().any(|id| self.ids.contains(id))
            {
                found.push(Effect {
                    key: Key::Resolved(i),
                    timestamp: e.timestamp,
                    cda: false,
                    source: None,
                    ability: None,
                    what: What::Resolved(i),
                    only: None,
                });
            }
        }
        for id in &self.ids {
            if let Some(p) = partial(*id) {
                found.extend(own_effects(s, *id, layer, &p));
            }
        }
        match &self.recorded {
            Some(all) => found.extend(
                all.iter()
                    .filter(|(at, _)| *at == layer)
                    .map(|(_, e)| e.clone()),
            ),
            None => {
                for id in self.sources {
                    if let Some(p) = partial(*id) {
                        static_effects(s, *id, layer, &p, &mut found);
                    }
                }
            }
        }
        let started: Vec<Key> = waiting.iter().map(|w| w.effect.key.clone()).collect();
        let mut had: Vec<Key> = vec![];
        self.join(layer, found, started, &mut waiting, &mut had);

        while !waiting.is_empty() {
            let next = self.next(layer, &waiting);
            let w = waiting.remove(next);
            let continues = w.to.is_some();
            let Some(to) = self.applies_to(&w) else {
                continue;
            };
            let e = w.effect;
            let from_static = e.only.is_none() && e.source.is_some();
            if from_static && !continues && self.recorded.is_none() {
                self.applied.push((layer, e.clone()));
            }
            if to.is_empty() {
                continue;
            }
            // Rule 611.3a: worked out for each before it changes any.
            let does: Vec<(ObjectId, Does)> =
                to.iter().map(|id| (*id, does(s, *id, layer, &e))).collect();
            now(|now| {
                for (id, does) in does {
                    if let Some(n) = now.get_mut(&id) {
                        apply_part(s, id, layer, &e, does, &mut n.partial);
                    }
                }
            });
            if w.changes.meets(Parts::GAINS) {
                self.gained(layer, &to, &mut waiting, &mut had);
            }
            if !continues && e.source.is_some() {
                self.started.push(Started { effect: e, to });
            }
        }
    }

    /// The effects in `found` wait their turn, but those already there:
    /// `known` (each once) and `had`, which they join.
    fn join(
        &mut self,
        layer: Layer,
        found: Vec<Effect>,
        mut known: Vec<Key>,
        waiting: &mut Vec<Waiting>,
        had: &mut Vec<Key>,
    ) {
        let s = self.s;
        had.extend(known.iter().cloned());
        for e in found {
            if let Some(i) = known.iter().position(|k| *k == e.key) {
                known.swap_remove(i);
                continue;
            }
            // What decides whether and how it applies.
            if e.source.is_some() && e.only.is_none() {
                self.reads |= reads_of(&e);
            }
            had.push(e.key.clone());
            let w = waiting_for(s, layer, e, None);
            self.looks_ahead |= w.looks_ahead;
            waiting.push(w);
        }
        waiting.sort_by_key(|w| (!w.effect.cda, w.effect.timestamp));
        self.ordered_by_dependency |= waiting.iter().enumerate().any(|(i, a)| {
            waiting
                .iter()
                .enumerate()
                .any(|(j, b)| i != j && may_depend(a, b))
        });
    }

    /// Rules 613.1f / 613.7a / 611.3a: an ability an object just gained in
    /// this layer whose effect applies in it (a gained "this creature has
    /// first strike") joins the effects still to apply, with the timestamp
    /// of the effect that granted it (when later than the object's).
    fn gained(
        &mut self,
        layer: Layer,
        to: &[ObjectId],
        waiting: &mut Vec<Waiting>,
        had: &mut Vec<Key>,
    ) {
        for id in to {
            let Some(p) = partial(*id) else { continue };
            if !p
                .card
                .abilities
                .iter()
                .any(|a| matches!(a, Ability::Static(st) if reads::applies_in_layers(st)))
            {
                continue;
            }
            let mut found = own_effects(self.s, *id, layer, &p);
            if self.recorded.is_none() && self.sources.contains(id) {
                static_effects(self.s, *id, layer, &p, &mut found);
            }
            let known = std::mem::take(had);
            self.join(layer, found, known, waiting, had);
        }
    }

    /// What the effect applies to with every object as it is now; `None` if
    /// it doesn't exist (rule 611.3a: its source hasn't the ability, or its
    /// condition doesn't hold).
    fn applies_to(&self, w: &Waiting) -> Option<Vec<ObjectId>> {
        let s = self.s;
        // Rule 613.6.
        if let Some(to) = &w.to {
            return Some(to.clone());
        }
        let e = &w.effect;
        if let What::Resolved(i) = &e.what {
            let affected = &s.continuous_effects[*i].affected;
            return Some(
                self.ids
                    .iter()
                    .copied()
                    .filter(|id| affected.contains(id))
                    .collect(),
            );
        }
        let recorded = self.recorded.is_some() && e.only.is_none();
        if !recorded && !exists(s, e) {
            return None;
        }
        let Some(filter) = e.filter() else {
            return Some(e.only.into_iter().collect());
        };
        // Rule 113.6b: what an object says of itself wherever it is, outside
        // the game too.
        if e.only.is_some() && *filter == ObjectFilter::in_zone(FilterZone::Any).this() {
            return Some(e.only.into_iter().collect());
        }
        let source = e.source?;
        let controller = s.object(source)?.controller;
        let everywhere = matches!(filter.zone, FilterZone::Battlefield | FilterZone::Any);
        Some(
            self.ids
                .iter()
                .copied()
                .filter(|id| e.only.is_none_or(|only| only == *id))
                .filter(|id| {
                    // Rules 604.2 / 611.3a: static abilities of permanents
                    // (and emblems, 114.4) apply to objects on the
                    // battlefield, and to spells and cards in other zones
                    // when they say so ("instant and sorcery spells you
                    // control have ...", "each instant and sorcery card in
                    // your hand has ...").
                    s.object(*id).is_some_and(|o| {
                        if everywhere {
                            o.is_on_battlefield()
                        } else {
                            crate::engine::targets::zone_ok(filter.zone, o.zone)
                        }
                    })
                })
                .filter(|id| {
                    crate::engine::targets::object_matches(
                        s,
                        filter,
                        *id,
                        Asker::new(controller, Some(source)),
                    )
                })
                .collect(),
        )
    }

    /// The effect in `waiting` (in timestamp order, 613.7) that applies
    /// next. Rule 613.3: characteristic-defining abilities first. Rules
    /// 613.8b-c: one that depends on others waits for them, unless they
    /// depend on it too: the effects of a loop apply in timestamp order.
    fn next(&self, layer: Layer, waiting: &[Waiting]) -> usize {
        let cda = waiting[0].effect.cda;
        let pool = waiting.iter().filter(|w| w.effect.cda == cda).count();
        let waiting = &waiting[..pool];
        // What each depends on, worked out when needed.
        let mut depends: Vec<Option<Vec<usize>>> = vec![None; pool];
        let mut reach = |from: usize| {
            let (mut all, mut at) = (vec![from], 0);
            while let Some(a) = all.get(at).copied() {
                at += 1;
                let on = depends[a].get_or_insert_with(|| {
                    (0..pool)
                        .filter(|b| *b != a && may_depend(&waiting[a], &waiting[*b]))
                        .filter(|b| self.depends(layer, &waiting[a], &waiting[*b]))
                        .collect()
                });
                for b in on {
                    if !all.contains(b) {
                        all.push(*b);
                    }
                }
            }
            all
        };
        (0..pool)
            .find(|a| {
                let on = reach(*a);
                on.iter().all(|b| b == a || reach(*b).contains(a))
            })
            .unwrap_or(0)
    }

    /// Rule 613.8a: whether applying `b` would change the existence of `a`,
    /// what it applies to, or what it does to any of those things.
    fn depends(&self, layer: Layer, a: &Waiting, b: &Waiting) -> bool {
        let s = self.s;
        let effect = || -> Option<Vec<(ObjectId, Does)>> {
            let to = self.applies_to(a)?;
            Some(
                to.into_iter()
                    .map(|id| (id, does(s, id, layer, &a.effect)))
                    .collect(),
            )
        };
        let Some(to) = self.applies_to(b).filter(|to| !to.is_empty()) else {
            return false;
        };
        let before = effect();
        let done: Vec<(ObjectId, Does)> = to
            .iter()
            .map(|id| (*id, does(s, *id, layer, &b.effect)))
            .collect();
        let saved = now(|now| {
            let saved: Vec<(ObjectId, Partial)> = to
                .iter()
                .filter_map(|id| Some((*id, now.get(id)?.partial.clone())))
                .collect();
            for (id, does) in done {
                if let Some(n) = now.get_mut(&id) {
                    apply_part(s, id, layer, &b.effect, does, &mut n.partial);
                }
            }
            saved
        });
        let after = effect();
        now(|now| {
            for (id, partial) in saved {
                if let Some(n) = now.get_mut(&id) {
                    n.partial = partial;
                }
            }
        });
        before != after
    }
}

/// Whether `a` could depend on `b` at all: `b` changes some characteristic
/// `a` looks at (rule 613.8a), and neither or both are from
/// characteristic-defining abilities.
fn may_depend(a: &Waiting, b: &Waiting) -> bool {
    a.effect.cda == b.effect.cda && a.looks_at.meets(b.changes)
}

fn waiting_for(s: &GameState, layer: Layer, effect: Effect, to: Option<Vec<ObjectId>>) -> Waiting {
    let view = effect.view(s);
    let mut looks_at = match (&view, layer) {
        (View::Changes(ch, _), Layer::PtSet) => ch
            .set_base_pt_amounts
            .as_ref()
            .map_or(Parts::NONE, |(p, t)| {
                reads::amount_reads(p) | reads::amount_reads(t)
            }),
        (View::Changes(ch, _), Layer::Type) => ch
            .add_creature_types_of
            .as_ref()
            .map_or(Parts::NONE, |f| reads::filter_reads(f) | Parts::TYPES),
        (View::Define(p, t), _) | (View::Modify(p, t), _) => {
            reads::amount_reads(p) | reads::amount_reads(t)
        }
        (View::SetBase(p, t), _) => p
            .iter()
            .chain(t)
            .fold(Parts::NONE, |all, a| all | reads::amount_reads(a)),
        (View::AbilitiesOf(of), _) => reads::filter_reads(of.from) | Parts::GAINS | Parts::LOSSES,
        _ => Parts::NONE,
    };
    // Once it started to apply, only what it does can change (613.6).
    if to.is_none()
        && let Some(listed) = effect.listed()
    {
        if let Ability::Static(st) = listed.ability() {
            let mut st: &StaticAbility = st;
            while let StaticAbility::Conditional { condition, ability } = st {
                looks_at |= reads::condition_reads(condition);
                st = ability;
            }
        }
        if let Some(filter) = effect.filter() {
            looks_at |= reads::filter_reads(filter);
        }
    }
    let unsettled = match layer {
        Layer::Type => Parts::TYPES | Parts::COLORS | Parts::GAINS | Parts::LOSSES | Parts::POWER,
        Layer::Color => Parts::COLORS | Parts::GAINS | Parts::LOSSES | Parts::POWER,
        Layer::Ability => Parts::GAINS | Parts::LOSSES | Parts::POWER,
        Layer::PtDefine | Layer::PtSet | Layer::PtModify | Layer::PtSwitch => Parts::POWER,
    };
    let looks_ahead = looks_at.meets(Parts::ALL_ZONES) && looks_at.meets(unsettled);
    // It has to have the ability, too.
    if to.is_none() && effect.listed().is_some() {
        looks_at |= Parts::LOSSES;
    }
    let changes = match (&view, layer) {
        (_, Layer::Color) => Parts::COLORS,
        (View::Changes(ch, chosen), Layer::Type) => {
            // Rule 305.7: a land's new types replace its abilities.
            let replaces = ch.set_subtypes.is_some()
                || (ch.sets_chosen_type() && chosen.kind.is_some())
                || ch.lose_all_land_types
                || ch.lose_all_subtypes;
            if replaces {
                Parts::TYPES | Parts::LOSSES
            } else {
                Parts::TYPES
            }
        }
        (_, Layer::Type) => Parts::TYPES,
        (View::Changes(ch, _), Layer::Ability) => {
            let mut changes = Parts::NONE;
            if !ch.add_abilities.is_empty() {
                changes |= Parts::GAINS;
            }
            if ch.lose_all_abilities
                || !ch.lose_keywords.is_empty()
                || !ch.lose_keyword_abilities.is_empty()
                || !ch.lose_abilities.is_empty()
                || !ch.lose_protection_from.is_empty()
            {
                changes |= Parts::LOSSES;
            }
            changes
        }
        (_, Layer::Ability) => Parts::GAINS,
        (_, Layer::PtDefine | Layer::PtSet | Layer::PtModify | Layer::PtSwitch) => Parts::POWER,
    };
    Waiting {
        to,
        looks_at,
        changes,
        looks_ahead,
        effect,
    }
}

/// What a static ability's effect reads (`reads::ability_reads`).
fn reads_of(e: &Effect) -> Parts {
    e.listed()
        .map_or(Parts::NONE, |l| reads::ability_reads(l.ability()))
}

/// Rule 611.3a: whether an effect of an ability exists now: its source has
/// the ability, and its "as long as" conditions hold.
fn exists(s: &GameState, e: &Effect) -> bool {
    let (Some(source), Some(listed)) = (e.source, e.listed()) else {
        return true;
    };
    let has = partial(source).is_some_and(|p| {
        Arc::ptr_eq(&p.card, &listed.card) || p.card.abilities.contains(listed.ability())
    });
    has && match (s.object(source), listed.ability()) {
        (Some(src), Ability::Static(st)) => conditions_hold(s, src, st),
        _ => true,
    }
}

/// The effects in `layer` of the static abilities of `source`, as it is now
/// (`p`), whether or not their conditions hold.
fn static_effects(
    s: &GameState,
    source: ObjectId,
    layer: Layer,
    p: &Partial,
    out: &mut Vec<Effect>,
) {
    let Some(src) = s.object(source) else {
        return;
    };
    // Rule 113.6b: from a graveyard, only the statics that say they work
    // there.
    let in_graveyard = matches!(src.zone, Zone::Graveyard(_));
    // Rule 113.6g: from the stack, only those that say they work there.
    let on_stack = src.zone == Zone::Stack;
    for (index, a) in p.card.abilities.iter().enumerate() {
        let Ability::Static(st) = a else { continue };
        if !is_layer_static(st)
            || (in_graveyard && !a.works_in_graveyard())
            || (on_stack && !a.works_on_the_stack())
            || !src.static_functions_here(a)
        {
            continue;
        }
        let mut e = own_ability_effect(src, p, index, p.granted_at(index), What::Static);
        e.only = None;
        if e.view(s).has_part(layer) {
            out.push(e);
        }
    }
}

/// What the rules make of an object's types once layer 4 is applied.
fn finish_types(p: &mut Partial) {
    // Rules 205.3d / 205.1a: an object has only the subtypes of the card
    // types it has now.
    let types = &p.card.types;
    if !p
        .card
        .subtypes
        .iter()
        .all(|t| crate::subtypes::corresponds_to(t, types))
    {
        let types = types.clone();
        p.card_mut()
            .subtypes
            .retain(|t| crate::subtypes::corresponds_to(t, &types));
    }
    // Rule 205.3m: only creatures and kindreds have creature types.
    if p.card.all_creature_types
        && !p.card.has_type(crate::card::CardType::Creature)
        && !p.card.has_type(crate::card::CardType::Kindred)
    {
        p.card_mut().all_creature_types = false;
    }
    intrinsic_mana_abilities(p);
    // Rule 310.12b: a Siege's intrinsic triggered ability, once its types
    // are known, before abilities are added or removed.
    if let Some(ability) = crate::mechanics::battle::intrinsic_abilities(&p.card) {
        p.add_by_rule(ability);
    }
}

/// Whether a static ability takes part in the layer system.
fn is_layer_static(a: &StaticAbility) -> bool {
    match a {
        StaticAbility::SetCharacteristics { .. }
        | StaticAbility::GrantAbility { .. }
        | StaticAbility::ModifyPowerToughness { .. } => true,
        // Rule 613.1f: abilities given to other objects.
        StaticAbility::HasAbilitiesOf { to, .. } => to.is_some(),
        StaticAbility::Conditional { ability, .. } => is_layer_static(ability),
        _ => false,
    }
}

/// Whether the card has a static ability that applies in the layers (so
/// its timestamp can matter, rule 613.7).
pub(crate) fn has_layer_static(card: &CardDefinition) -> bool {
    card.abilities
        .iter()
        .any(|a| matches!(a, Ability::Static(st) if is_layer_static(st)))
}

/// Whether an ability, once granted, would be a layer static itself.
fn grants_layer_static(a: &Ability) -> bool {
    matches!(a, Ability::Static(st) if is_layer_static(st))
}

/// Whether some effect could give a permanent a static ability that applies
/// in the layers.
fn could_grant_layer_static(s: &GameState) -> bool {
    s.continuous_effects.iter().any(|e| match &e.kind {
        ContinuousEffectKind::GainAbility(a) => grants_layer_static(a),
        ContinuousEffectKind::Characteristics(c) => c.add_abilities.iter().any(grants_layer_static),
        ContinuousEffectKind::RulesText { abilities, .. } => {
            abilities.iter().any(grants_layer_static)
        }
        _ => false,
    }) || s.static_sources().any(|o| {
        // Rules 613.2a / 707.2c: "enchanted creature is a copy of the
        // chosen creature" gives it the chosen creature's abilities.
        o.chosen_copy_values.is_some()
            || o.card.abilities.iter().any(|a| match a {
                Ability::Static(StaticAbility::GrantAbility { ability, .. }) => {
                    grants_layer_static(ability)
                }
                Ability::Static(StaticAbility::SetCharacteristics { changes, .. }) => {
                    changes.add_abilities.iter().any(grants_layer_static)
                }
                // Rule 612.6: whatever text it has.
                Ability::Static(StaticAbility::HasFullTextOfTopGraveyardCard { .. }) => true,
                _ => false,
            })
    })
}

/// Permanents and emblems whose statics may apply in the layers: those
/// with such a static printed, or every one of them if some effect could
/// grant one.
fn list_sources(s: &GameState) -> Rc<[ObjectId]> {
    let granting = could_grant_layer_static(s);
    // Rules 113.6b / 604.2: a card in a graveyard whose layer static says
    // it works there ("as long as this card is in your graveyard, creatures
    // you control have first strike").
    let in_graveyards = s
        .players
        .iter()
        .flat_map(|p| p.graveyard.iter())
        .filter_map(|id| s.object(*id))
        .filter(|o| {
            o.card
                .abilities
                .iter()
                .any(|a| a.works_in_graveyard() && grants_layer_static(a))
        });
    s.static_sources()
        .filter(|o| granting || has_layer_static(&o.card))
        .chain(in_graveyards)
        .map(|o| o.id)
        .collect()
}

/// One ability as listed on an object's characteristics (shared, not
/// copied): what a static ability's effect refers back to.
#[derive(Clone, Debug)]
struct Listed {
    card: Arc<CardDefinition>,
    index: usize,
}

impl Listed {
    fn ability(&self) -> &Ability {
        &self.card.abilities[self.index]
    }

    /// The static ability inside any "as long as" wrappers.
    fn inner(&self) -> Option<&StaticAbility> {
        let Ability::Static(st) = self.ability() else {
            return None;
        };
        let mut st: &StaticAbility = st;
        while let StaticAbility::Conditional { ability, .. } = st {
            st = ability;
        }
        Some(st)
    }

    fn same(&self, other: &Listed) -> bool {
        (Arc::ptr_eq(&self.card, &other.card) && self.index == other.index)
            || self.ability() == other.ability()
    }
}

/// Identifies an effect across layers (rule 613.6).
#[derive(Clone, Debug)]
enum Key {
    Resolved(usize),
    Static {
        source: ObjectId,
        listed: Listed,
    },
    Counters,
    /// Which of the counters giving that ability it is.
    KeywordCounter(Arc<Ability>, u32),
    Suspected,
    Hone,
    Bestowed,
    /// Rule 702.99a: the trigger the card (in exile) encoded on it gives.
    Encoded(ObjectId),
}

impl PartialEq for Key {
    fn eq(&self, other: &Key) -> bool {
        match (self, other) {
            (Key::Resolved(a), Key::Resolved(b)) => a == b,
            (
                Key::Static { source, listed },
                Key::Static {
                    source: s2,
                    listed: l2,
                },
            ) => source == s2 && listed.same(l2),
            (Key::Counters, Key::Counters) => true,
            (Key::KeywordCounter(a, i), Key::KeywordCounter(b, j)) => i == j && a == b,
            (Key::Suspected, Key::Suspected) => true,
            (Key::Hone, Key::Hone) => true,
            (Key::Bestowed, Key::Bestowed) => true,
            (Key::Encoded(a), Key::Encoded(b)) => a == b,
            _ => false,
        }
    }
}

/// Where an effect's instructions are.
#[derive(Clone, Debug)]
enum What {
    /// `GameState::continuous_effects[i]` (rule 611.2c).
    Resolved(usize),
    /// A static ability of its source.
    Static(Listed),
    /// A characteristic-defining power/toughness ability of the object.
    Define(Listed),
    /// A power/toughness-defining ability the object gained (rule 604.3a:
    /// not a characteristic-defining ability, so it sets them in layer 7b,
    /// 613.4b).
    GainedDefine(Listed),
    Counters,
    KeywordCounter(Arc<Ability>),
    /// Rule 701.60c: the suspected designation's menace and "can't block".
    Suspected,
    /// Rule 122.1j: the hone counters on Equipment attached to it.
    Hone,
    /// Rule 702.103b: the bestowed designation's Aura type and enchant
    /// creature.
    Bestowed,
    /// Rule 702.99a: an encoded card's trigger.
    Encoded(ObjectId),
}

/// What a `StaticAbility::HasAbilitiesOf` gives (rule 613.1f).
#[derive(Clone, Copy)]
struct AbilitiesOf<'a> {
    from: &'a ObjectFilter,
    activated: bool,
    triggered: bool,
    protection: bool,
    given: bool,
    once_each_turn: bool,
    loyalty_only: bool,
    landwalk: bool,
    keywords: &'a [crate::ability::Keyword],
    except_loyalty: bool,
    except_mana: bool,
    any_color_mana: bool,
}

/// What was chosen for the source of a static ability (rule 607.2d).
#[derive(Copy, Clone, Default)]
struct Chosen<'a> {
    /// The creature type, or land type.
    kind: Option<&'a String>,
    color: Option<crate::mana::Color>,
    name: Option<&'a String>,
}

impl AbilitiesOf<'_> {
    /// The ability it gives for `a`, one of those of an object with the
    /// characteristics `chars`, if it gives one.
    fn gives(&self, a: &Ability, chars: &CardDefinition) -> Option<Ability> {
        // Rule 702.16: a protection ability.
        if matches!(
            a,
            Ability::ProtectionFrom(_)
                | Ability::ProtectionKeepingAuras { .. }
                | Ability::ProtectionKeepingAttached { .. }
        ) {
            return self.protection.then(|| a.clone());
        }
        // Rules 702.1 / 702.11d: a listed keyword, or a variant of one.
        match a {
            Ability::Keyword(k) if self.keywords.contains(k) => {
                return Some(a.clone());
            }
            // Rule 702.14c.
            Ability::Landwalk(_) if self.landwalk => return Some(a.clone()),
            Ability::Keyword(k) if self.landwalk && k.landwalk_type().is_some() => {
                return Some(a.clone());
            }
            Ability::HexproofFrom(_) | Ability::HexproofFromAbilities
                if self.keywords.contains(&crate::ability::Keyword::Hexproof) =>
            {
                return Some(a.clone());
            }
            _ => {}
        }
        let form = crate::mechanics::as_activated(a, chars).filter(|_| self.activated);
        // Rule 605.1a.
        let form = form.filter(|x| !(self.except_mana && x.mana_ability));
        // Rule 606.2: a loyalty ability has a loyalty symbol in its cost.
        let form = form.filter(|x| {
            let loyalty = x.costs.iter().any(|c| {
                matches!(
                    c,
                    crate::ability::Cost::Loyalty(_) | crate::ability::Cost::LoyaltyMinusX
                )
            });
            if loyalty {
                !self.except_loyalty
            } else {
                !self.loyalty_only
            }
        });
        match form {
            Some(mut x) if self.once_each_turn || self.any_color_mana => {
                x.once_per_turn |= self.once_each_turn;
                x.any_color_mana |= self.any_color_mana;
                Some(Ability::Activated(x))
            }
            Some(_) => Some(a.clone()),
            None if self.triggered && matches!(a, Ability::Triggered(_)) => Some(a.clone()),
            None => None,
        }
    }
}

/// What an effect does, by part.
enum View<'a> {
    /// The changes, with the source's choices for those that refer to them.
    Changes(&'a CharacteristicChanges, Chosen<'a>),
    Grant(&'a Ability),
    /// Rule 701.60c: menace and "This creature can't block".
    Suspected,
    /// Rule 702.103b: an Aura enchantment, not a creature (layer 4), with
    /// enchant creature (layer 6).
    Bestowed,
    /// Rule 702.99a: the encoded card's trigger (layer 6).
    Encoded(ObjectId),
    Modify(&'a Amount, &'a Amount),
    ModifyFixed(i32, i32),
    Define(&'a Amount, &'a Amount),
    /// Rule 613.4b: sets base power and/or toughness to amounts.
    SetBase(Option<&'a Amount>, Option<&'a Amount>),
    /// Rule 613.1f: "has all activated [and triggered] abilities of ...":
    /// `from`, triggered, given to other objects ("[filter] have ...",
    /// `from` judged with the source as "this"), once each turn.
    AbilitiesOf(AbilitiesOf<'a>),
    Switch,
    Counters,
    Hone,
    Nothing,
}

impl View<'_> {
    fn has_part(&self, layer: Layer) -> bool {
        match self {
            View::Changes(c, chosen) => match layer {
                Layer::Type => {
                    c.set_types.is_some()
                        || !c.add_types.is_empty()
                        || !c.lose_types.is_empty()
                        || c.set_subtypes.is_some()
                        || !c.add_subtypes.is_empty()
                        || c.add_creature_types_of.is_some()
                        || !c.lose_subtypes.is_empty()
                        || (c.add_chosen_type && chosen.kind.is_some())
                        || c.set_name.is_some()
                        || (c.set_chosen_name && chosen.name.is_some())
                        || c.all_nonlegendary_creature_names
                        || c.all_creature_types
                        || c.lose_all_creature_types
                        || c.lose_all_subtypes
                        || c.lose_all_land_types
                        || (c.sets_chosen_type() && chosen.kind.is_some())
                        || !c.add_supertypes.is_empty()
                        || !c.lose_supertypes.is_empty()
                }
                Layer::Color => {
                    c.set_colors.is_some()
                        || !c.add_colors.is_empty()
                        || ((c.set_chosen_color || c.add_chosen_color) && chosen.color.is_some())
                }
                Layer::Ability => {
                    c.lose_all_abilities
                        || !c.add_abilities.is_empty()
                        || !c.lose_keywords.is_empty()
                        || !c.lose_keyword_abilities.is_empty()
                        || !c.lose_abilities.is_empty()
                        || !c.lose_protection_from.is_empty()
                }
                Layer::PtSet => {
                    c.set_base_pt.is_some()
                        || c.set_base_power.is_some()
                        || c.set_base_toughness.is_some()
                        || c.base_pt_from_counters.is_some()
                        || c.set_base_pt_amounts.is_some()
                }
                _ => false,
            },
            View::Grant(_) | View::Suspected | View::Encoded(_) | View::AbilitiesOf(..) => {
                layer == Layer::Ability
            }
            View::Bestowed => layer == Layer::Type || layer == Layer::Ability,
            View::SetBase(..) => layer == Layer::PtSet,
            View::Modify(..) | View::ModifyFixed(..) | View::Counters | View::Hone => {
                layer == Layer::PtModify
            }
            View::Define(..) => layer == Layer::PtDefine,
            View::Switch => layer == Layer::PtSwitch,
            View::Nothing => false,
        }
    }
}

fn resolved_view(kind: &ContinuousEffectKind) -> View<'_> {
    match kind {
        ContinuousEffectKind::ModifyPowerToughness { power, toughness } => {
            View::ModifyFixed(*power, *toughness)
        }
        ContinuousEffectKind::GainAbility(a) => View::Grant(a),
        ContinuousEffectKind::Characteristics(c) => View::Changes(c, Chosen::default()),
        ContinuousEffectKind::SwitchPowerToughness => View::Switch,
        _ => View::Nothing,
    }
}

/// A continuous effect as the layer system sees it.
#[derive(Clone, Debug)]
struct Effect {
    key: Key,
    timestamp: u64,
    /// From a characteristic-defining ability (rules 604.3, 613.3).
    cda: bool,
    /// For a static ability: its source (whose ability `what` lists), and
    /// which of the source's abilities it is.
    source: Option<ObjectId>,
    ability: Option<Origin>,
    what: What,
    /// The object it applies to, for an effect that's only about one.
    only: Option<ObjectId>,
}

impl Effect {
    fn view<'a>(&'a self, s: &'a GameState) -> View<'a> {
        match &self.what {
            What::Resolved(i) => s
                .continuous_effects
                .get(*i)
                .map_or(View::Nothing, |e| resolved_view(&e.kind)),
            What::Static(listed) => {
                let source = self.source.and_then(|src| s.object(src));
                match listed.inner() {
                    Some(StaticAbility::SetCharacteristics { changes, .. }) => {
                        let chosen = Chosen {
                            kind: source.and_then(|o| {
                                if changes.set_second_chosen_type {
                                    o.second_chosen_type.as_ref()
                                } else {
                                    o.chosen_creature_type.as_ref()
                                }
                            }),
                            color: source.and_then(|o| o.chosen_color),
                            name: source.and_then(|o| o.chosen_name.as_ref()),
                        };
                        View::Changes(changes, chosen)
                    }
                    Some(StaticAbility::GrantAbility { ability, .. }) => View::Grant(ability),
                    Some(StaticAbility::ModifyPowerToughness {
                        power, toughness, ..
                    }) => View::Modify(power, toughness),
                    Some(StaticAbility::HasAbilitiesOf {
                        from,
                        activated,
                        triggered,
                        protection,
                        to,
                        once_each_turn,
                        loyalty_only,
                        landwalk,
                        keywords,
                        except_loyalty,
                        except_mana,
                        any_color_mana,
                    }) => View::AbilitiesOf(AbilitiesOf {
                        from,
                        activated: *activated,
                        triggered: *triggered,
                        protection: *protection,
                        given: to.is_some(),
                        once_each_turn: *once_each_turn,
                        loyalty_only: *loyalty_only,
                        landwalk: *landwalk,
                        keywords,
                        except_loyalty: *except_loyalty,
                        except_mana: *except_mana,
                        any_color_mana: *any_color_mana,
                    }),
                    Some(StaticAbility::SetsBasePowerToughness { power, toughness }) => {
                        View::SetBase(power.as_ref(), toughness.as_ref())
                    }
                    _ => View::Nothing,
                }
            }
            What::Define(listed) => match listed.ability() {
                Ability::Static(StaticAbility::CharacteristicPowerToughness {
                    power,
                    toughness,
                }) => View::Define(power, toughness),
                _ => View::Nothing,
            },
            What::GainedDefine(listed) => match listed.ability() {
                Ability::Static(StaticAbility::CharacteristicPowerToughness {
                    power,
                    toughness,
                }) => View::SetBase(Some(power), Some(toughness)),
                _ => View::Nothing,
            },
            What::Counters => View::Counters,
            What::KeywordCounter(a) => View::Grant(a.as_ref()),
            What::Suspected => View::Suspected,
            What::Hone => View::Hone,
            What::Bestowed => View::Bestowed,
            What::Encoded(card) => View::Encoded(*card),
        }
    }

    /// The ability as listed on its source, for a static ability.
    fn listed(&self) -> Option<&Listed> {
        match &self.what {
            What::Static(l) | What::Define(l) | What::GainedDefine(l) => Some(l),
            _ => None,
        }
    }

    /// What a static ability applies to (`None` for the object's own
    /// characteristic-defining ability).
    fn filter(&self) -> Option<&ObjectFilter> {
        match &self.what {
            What::Static(l) => match l.inner()? {
                StaticAbility::SetCharacteristics { filter, .. }
                | StaticAbility::GrantAbility { filter, .. }
                | StaticAbility::ModifyPowerToughness { filter, .. }
                | StaticAbility::HasAbilitiesOf {
                    to: Some(filter), ..
                } => Some(filter),
                _ => None,
            },
            _ => None,
        }
    }
}

/// Whether the "as long as" conditions wrapping a static ability of `src`
/// hold (rule 611.3a).
#[inline]
fn conditions_hold(s: &GameState, src: &crate::object::GameObject, st: &StaticAbility) -> bool {
    let mut st = st;
    while let StaticAbility::Conditional { condition, ability } = st {
        if !crate::engine::resolve::condition_holds(
            s,
            condition,
            src.controller,
            Some(src.id),
            // Rules 702.33d / 113.6: a spell on the stack knows which
            // kicker costs were paid for it.
            src.kicked || src.kicked_with != 0,
        ) {
            return false;
        }
        st = ability;
    }
    true
}

/// The effects on `id` in `layer` that don't come from static abilities of
/// other objects, nor from resolved ones.
fn own_effects(s: &GameState, id: ObjectId, layer: Layer, partial: &Partial) -> Vec<Effect> {
    let mut out = vec![];
    let obj = s.object(id).expect("object exists");
    // Rule 113.6b: "as long as [this] isn't on the battlefield, it's a ...",
    // wherever else it is.
    if !obj.is_on_battlefield() && obj.zone != Zone::PhasedOut {
        for (index, a) in partial.card.abilities.iter().enumerate() {
            if a.works_off_the_battlefield() {
                let granted = partial.granted_at(index);
                let e = own_ability_effect(obj, partial, index, granted, What::Static);
                if e.view(s).has_part(layer) {
                    out.push(e);
                }
            }
        }
    }
    match layer {
        // Rules 604.3 / 613.4a: its own characteristic-defining power and
        // toughness, in every zone.
        Layer::PtDefine => {
            for (index, a) in partial.card.abilities.iter().enumerate() {
                // Rule 604.3a: only its own, not one it gained.
                if partial.granted_at(index).is_some() {
                    continue;
                }
                if let Ability::Static(StaticAbility::CharacteristicPowerToughness { .. }) = a {
                    let listed = Listed {
                        card: partial.card.clone(),
                        index,
                    };
                    out.push(Effect {
                        key: Key::Static {
                            source: id,
                            listed: listed.clone(),
                        },
                        timestamp: obj.timestamp,
                        cda: true,
                        source: Some(id),
                        ability: partial.origin(index),
                        what: What::Define(listed),
                        only: Some(id),
                    });
                }
            }
        }
        // Rule 613.4b: its own abilities that set its base power and
        // toughness, and power/toughness-defining abilities it gained
        // (604.3a: those aren't characteristic-defining), in layer 7b.
        Layer::PtSet => {
            for (index, a) in partial.card.abilities.iter().enumerate() {
                let granted = partial.granted_at(index);
                let what = match a {
                    Ability::Static(StaticAbility::SetsBasePowerToughness { .. }) => What::Static,
                    Ability::Static(StaticAbility::CharacteristicPowerToughness { .. })
                        if granted.is_some() =>
                    {
                        What::GainedDefine
                    }
                    _ => continue,
                };
                out.push(own_ability_effect(obj, partial, index, granted, what));
            }
        }
        // Rule 122.1b: a keyword counter grants its keyword, in layer 6
        // (613.1f) with the counters' timestamp (613.7c).
        Layer::Ability => {
            // Rule 613.1f: "[this] has all activated abilities of ...".
            for (index, a) in partial.card.abilities.iter().enumerate() {
                if let Ability::Static(StaticAbility::HasAbilitiesOf { to: None, .. }) = a {
                    let granted = partial.granted_at(index);
                    out.push(own_ability_effect(
                        obj,
                        partial,
                        index,
                        granted,
                        What::Static,
                    ));
                }
            }
            // Rules 113.6b / 611.3a: its own static abilities that say they
            // work where it is, outside the battlefield ("as long as ... and
            // this card is in your graveyard, it has flashback"): a grant
            // whose filter names that zone, while its conditions hold.
            if !obj.is_on_battlefield() {
                for (index, a) in partial.card.abilities.iter().enumerate() {
                    if own_grant_outside_battlefield(s, obj, a) {
                        out.push(own_ability_effect(obj, partial, index, None, What::Static));
                    }
                }
            }
            for (kind, n) in &obj.counters {
                if let CounterKind::Named(name) = kind
                    && *n > 0
                    && let Some(ability) = Ability::from_counter_name(name).map(Arc::new)
                {
                    // Rules 122.1b / 603.2: several counters are several
                    // instances, which only matters for a keyword that's a
                    // triggered ability (exalted).
                    let instances = match &*ability {
                        Ability::Keyword(_) => 1,
                        _ => *n,
                    };
                    for i in 0..instances {
                        out.push(Effect {
                            key: Key::KeywordCounter(ability.clone(), i),
                            timestamp: obj.counter_timestamp(kind),
                            cda: false,
                            source: None,
                            ability: None,
                            what: What::KeywordCounter(ability.clone()),
                            only: Some(id),
                        });
                    }
                }
            }
            // Rule 701.60c: a suspected permanent has menace and "This
            // creature can't block" for as long as it's suspected.
            if obj.suspected && obj.is_on_battlefield() {
                out.push(Effect {
                    key: Key::Suspected,
                    timestamp: obj.timestamp,
                    cda: false,
                    source: None,
                    ability: None,
                    what: What::Suspected,
                    only: Some(id),
                });
            }
            // Rule 702.99a: each card encoded on it gives it a trigger, with
            // that card's timestamp.
            for card in crate::mechanics::cipher::encoded_cards(s, id) {
                out.push(Effect {
                    key: Key::Encoded(card),
                    timestamp: s.object(card).map_or(0, |o| {
                        crate::lookups::note_given_static();
                        o.timestamp
                    }),
                    cda: false,
                    source: None,
                    ability: None,
                    what: What::Encoded(card),
                    only: Some(id),
                });
            }
            // Rule 702.103b: a bestowed Aura spell or Aura has enchant
            // creature.
            if obj.bestowed {
                out.push(Effect {
                    key: Key::Bestowed,
                    timestamp: obj.timestamp,
                    cda: false,
                    source: None,
                    ability: None,
                    what: What::Bestowed,
                    only: Some(id),
                });
            }
        }
        // Rules 613.4c / 122.1a: +X/+Y and -X/-Y counters.
        Layer::PtModify => {
            if counters_power_toughness(obj) != (0, 0) {
                out.push(Effect {
                    key: Key::Counters,
                    timestamp: 0,
                    cda: false,
                    source: None,
                    ability: None,
                    what: What::Counters,
                    only: Some(id),
                });
            }
            // Rule 122.1j: hone counters on Equipment attached to it.
            if hone_bonus(s, id) > 0 {
                out.push(Effect {
                    key: Key::Hone,
                    timestamp: 0,
                    cda: false,
                    source: None,
                    ability: None,
                    what: What::Hone,
                    only: Some(id),
                });
            }
        }
        // Rule 702.103b: a bestowed Aura spell or Aura is an Aura
        // enchantment, not a creature.
        Layer::Type if obj.bestowed => {
            out.push(Effect {
                key: Key::Bestowed,
                timestamp: obj.timestamp,
                cda: false,
                source: None,
                ability: None,
                what: What::Bestowed,
                only: Some(id),
            });
        }
        _ => {}
    }
    out
}

/// Rules 113.6b / 611.3a: whether `a` is a static ability of `obj` (not on
/// the battlefield) granting an ability to `obj` itself in the zone it's in
/// ("this card has flashback"; "each creature card in your graveyard has
/// ..." works only from the battlefield, 113.6), with its "as long as" conditions
/// holding (judged for `obj`'s controller with `obj` as the source).
fn own_grant_outside_battlefield(
    s: &GameState,
    obj: &crate::object::GameObject,
    a: &Ability,
) -> bool {
    let Ability::Static(st) = a else {
        return false;
    };
    let mut inner: &StaticAbility = st;
    while let StaticAbility::Conditional { ability, .. } = inner {
        inner = ability;
    }
    let StaticAbility::GrantAbility { filter, .. } = inner else {
        return false;
    };
    if matches!(
        filter.zone,
        crate::target::FilterZone::Battlefield | crate::target::FilterZone::Any
    ) || !filter.is_only_itself()
        || !crate::engine::targets::zone_ok(filter.zone, obj.zone)
    {
        return false;
    }
    let mut st: &StaticAbility = st;
    while let StaticAbility::Conditional { condition, ability } = st {
        if !crate::engine::resolve::condition_holds(
            s,
            condition,
            obj.controller,
            Some(obj.id),
            // Rules 702.33d / 113.6: a spell on the stack knows which
            // kicker costs were paid for it ("if this spell was kicked, it
            // has split second").
            obj.kicked || obj.kicked_with != 0,
        ) {
            return false;
        }
        st = ability;
    }
    true
}

/// An effect of one of the object's own static abilities that applies only
/// to itself. Rule 613.7a: its timestamp is the object's, or that of the
/// effect that granted the ability, whichever is later.
fn own_ability_effect(
    obj: &crate::object::GameObject,
    partial: &Partial,
    index: usize,
    granted: Option<u64>,
    what: fn(Listed) -> What,
) -> Effect {
    if !has_layer_static(&obj.card) {
        crate::lookups::note_given_static();
    }
    let listed = Listed {
        card: partial.card.clone(),
        index,
    };
    Effect {
        key: Key::Static {
            source: obj.id,
            listed: listed.clone(),
        },
        timestamp: granted.map_or(obj.timestamp, |g| g.max(obj.timestamp)),
        cda: false,
        source: Some(obj.id),
        ability: partial.origin(index),
        what: what(listed),
        only: Some(obj.id),
    }
}

/// Rule 122.1j: "a hone counter on an Equipment gives +1/+0 to any creature
/// that Equipment is attached to": the hone counters on the Equipment
/// attached to `id` (Equipment by its printed subtypes, which keeps this
/// from depending on the Equipment's own layers).
fn hone_bonus(s: &GameState, id: ObjectId) -> i32 {
    let hone = CounterKind::hone();
    s.permanents()
        .filter(|a| a.attached_to == Some(id) && a.counter(&hone) > 0)
        .filter(|a| a.card.subtypes.iter().any(|t| t == "Equipment"))
        .map(|a| a.counter(&hone) as i32)
        .sum()
}

/// What an effect does to one object, where that is worked out rather than
/// written in it (rule 613.8a: "what it does to any of the things it applies
/// to").
#[derive(Clone, Debug, PartialEq)]
enum Does {
    AsWritten,
    /// The power and toughness it sets or adds, those it has.
    PowerToughness(Option<i32>, Option<i32>),
    /// The abilities it gives, and which of what object's each is.
    Abilities(Vec<(Ability, Origin)>),
    /// The creature types it adds: those, or every one.
    CreatureTypes {
        every: bool,
        types: Vec<String>,
    },
}

/// What the part of `c` in `layer` does to `id`, with every object as it is
/// now.
fn does(s: &GameState, id: ObjectId, layer: Layer, c: &Effect) -> Does {
    // Rules 611.3a / 613.4c: for the source's controller, or for a resolved
    // effect the object's own.
    let you = || match c.source {
        Some(src) => s.object(src).map(|o| o.controller),
        None => s.object(id).map(|o| o.controller),
    };
    // Computed for the object it's applied to ("for each of its creature
    // types").
    let amounts = |p: &Amount, t: &Amount| {
        let Some(you) = you() else {
            return Does::AsWritten;
        };
        let value = |a: &Amount| match c.source == Some(id) {
            true => s.evaluate_own_amount(a, id),
            false => s.evaluate_amount_affecting(a, you, c.source, Some(id)),
        };
        Does::PowerToughness(Some(value(p)), Some(value(t)))
    };
    match (c.view(s), layer) {
        (View::Changes(ch, _), Layer::PtSet) => match &ch.set_base_pt_amounts {
            Some((p, t)) => amounts(p, t),
            None => Does::AsWritten,
        },
        (View::Define(p, t), Layer::PtDefine) | (View::Modify(p, t), Layer::PtModify) => {
            amounts(p, t)
        }
        // Rules 205.3m / 613.1d: "has the creature types of [those]", as
        // they are now.
        (View::Changes(ch, _), Layer::Type) => {
            let (Some(of), Some(you), Some(src)) = (&ch.add_creature_types_of, you(), c.source)
            else {
                return Does::AsWritten;
            };
            let (mut every, mut types) = (false, vec![]);
            for o in crate::engine::targets::matching_objects(s, of, Asker::new(you, Some(src))) {
                let Some(chars) = s.characteristics_arc(o) else {
                    continue;
                };
                every |= chars.all_creature_types;
                types.extend(
                    chars
                        .subtypes
                        .iter()
                        .filter(|t| crate::subtypes::creature_type_named(t).is_some())
                        .cloned(),
                );
            }
            Does::CreatureTypes { every, types }
        }
        // Rule 613.4b: set to the amounts, computed for its controller.
        (View::SetBase(p, t), Layer::PtSet) => {
            let value = |a: &Amount| s.evaluate_own_amount(a, id);
            Does::PowerToughness(p.map(value), t.map(value))
        }
        // Rule 613.1f: the activated (and triggered) abilities the matching
        // objects have now.
        // Rule 602.1: a keyword that is an activated ability is one too.
        // Rule 602.5b: "only once each turn" restricts each one gained.
        (View::AbilitiesOf(of), Layer::Ability) => {
            // Its own: judged for its controller with it as "this"; given
            // to others: for the source's controller with the source.
            let judged_by = if of.given { c.source } else { Some(id) };
            let Some(judged_by) = judged_by else {
                return Does::AsWritten;
            };
            let Some(controller) = s.object(judged_by).map(|o| o.controller) else {
                return Does::AsWritten;
            };
            Does::Abilities(
                crate::engine::targets::matching_objects(
                    s,
                    of.from,
                    Asker::new(controller, Some(judged_by)),
                )
                .into_iter()
                .filter(|o| *o != id)
                .filter_map(|o| Some((o, s.characteristics_arc(o)?)))
                .flat_map(|(o, chars)| {
                    chars
                        .abilities
                        .iter()
                        .enumerate()
                        .filter_map(|(index, a)| {
                            let given = of.gives(a, &chars)?;
                            // Rule 602.5c: it's that object's ability.
                            let from = origin(s, o, index)?;
                            Some((given, Origin::From(Arc::new((o, from, 0)))))
                        })
                        .collect::<Vec<_>>()
                })
                .collect(),
            )
        }
        _ => Does::AsWritten,
    }
}
/// Rules 613.4a-b: the power and toughness an effect sets, those it does.
fn set_power_toughness(p: &mut Partial, does: &Does) {
    if let Does::PowerToughness(power, toughness) = does {
        if power.is_some() {
            p.card_mut().power = *power;
        }
        if toughness.is_some() {
            p.card_mut().toughness = *toughness;
        }
    }
}

fn is_basic_land_type(t: &str) -> Option<ManaType> {
    crate::subtypes::basic_land_mana(t)
}

/// Rule 201.5a: an activated or triggered ability granted by a static
/// ability of `granter` remembers it, so text naming the granter means that
/// object. Rule 607.2d: a protection it grants "from [quality] of the
/// chosen [type]" reads the granter's as-enters choice, so the choice is
/// bound into it (`targets::bound_to_granters_choices`).
fn granted_by(s: &GameState, a: &Ability, granter: Option<ObjectId>) -> Ability {
    match (a, granter) {
        // "Landwalk of the chosen type".
        (Ability::Landwalk(lands), Some(g)) => Ability::Landwalk(
            crate::engine::targets::bound_to_granters_choices(s, lands, g),
        ),
        (Ability::ProtectionFrom(from), Some(g)) => Ability::ProtectionFrom(
            crate::engine::targets::bound_to_granters_choices(s, from, g),
        ),
        (Ability::ProtectionKeepingAuras { from, keeps }, Some(g)) => {
            Ability::ProtectionKeepingAuras {
                from: crate::engine::targets::bound_to_granters_choices(s, from, g),
                // Rules 201.5a / 702.16n: "this effect doesn't remove this
                // Aura" names the granter.
                keeps: crate::engine::targets::bound_to_granters_choices(s, keeps, g)
                    .naming_granter(g),
            }
        }
        (
            Ability::ProtectionKeepingAttached {
                from,
                keeps,
                granter,
            },
            Some(g),
        ) => Ability::ProtectionKeepingAttached {
            from: crate::engine::targets::bound_to_granters_choices(s, from, g),
            keeps: keeps.clone(),
            granter: granter.or(Some(g)),
        },
        (Ability::Activated(act), Some(g)) if act.granted_by.is_none() => {
            let mut act = act.clone();
            act.granted_by = Some(g);
            Ability::Activated(act)
        }
        (Ability::Triggered(t), Some(g)) if t.granted_by.is_none() => {
            let mut t = t.clone();
            t.granted_by = Some(g);
            Ability::Triggered(t)
        }
        // Rule 702.196b: "[the granter] can't be beamed up to cast a spell
        // this way".
        (
            Ability::BeamMeUp {
                cost,
                cant_return,
                granted_by: None,
            },
            Some(g),
        ) => Ability::BeamMeUp {
            cost: cost.clone(),
            cant_return: cant_return.clone(),
            granted_by: Some(g),
        },
        _ => a.clone(),
    }
}

/// Applies the part of `c` that belongs to `layer` to the object `id`, `p`
/// so far, with what `does` worked out for it.
fn apply_part(s: &GameState, id: ObjectId, layer: Layer, c: &Effect, does: Does, p: &mut Partial) {
    match (c.view(s), layer) {
        (View::Changes(ch, chosen), Layer::Type) => {
            if let Some(types) = &ch.set_types {
                p.card_mut().types = types.clone();
            }
            for t in &ch.add_types {
                if !p.card.types.contains(t) {
                    p.card_mut().types.push(*t);
                }
            }
            // Rule 613.1d: "isn't a [type]".
            if p.card.types.iter().any(|t| ch.lose_types.contains(t)) {
                p.card_mut().types.retain(|t| !ch.lose_types.contains(t));
            }
            // Rules 205.1a / 205.3m: changeling's creature types included.
            if ch.lose_all_subtypes {
                let card = p.card_mut();
                card.subtypes.clear();
                card.all_creature_types = false;
            }
            // Rule 305.7: "is the chosen [basic land] type".
            let chosen_land_type = ch
                .sets_chosen_type()
                .then(|| chosen.kind.cloned())
                .flatten()
                .map(|t| vec![t]);
            if let Some(sub) = ch.set_subtypes.as_ref().or(chosen_land_type.as_ref()) {
                let basic_land_types = p.card.is_land()
                    && !sub.is_empty()
                    && sub.iter().all(|t| is_basic_land_type(t).is_some());
                if basic_land_types {
                    // Rule 305.7: setting a land's subtype to basic land
                    // types removes its old land types and the abilities
                    // from its rules text; 305.6 then gives the new types'
                    // mana abilities (`intrinsic_mana_abilities`).
                    p.clear_abilities();
                    p.card_mut()
                        .subtypes
                        .retain(|t| !crate::subtypes::is_land_type(t));
                } else {
                    // Rule 205.1a: new subtypes replace the existing ones of
                    // the same kind (creature types, land types, ...), every
                    // creature type included (205.3m).
                    crate::subtypes::set_subtypes(&mut p.card_mut().subtypes, sub);
                    if p.card.all_creature_types
                        && sub
                            .iter()
                            .any(|n| crate::subtypes::creature_type_named(n).is_some())
                    {
                        p.card_mut().all_creature_types = false;
                    }
                }
                for t in sub {
                    if !p.card.subtypes.contains(t) {
                        p.card_mut().subtypes.push(t.clone());
                    }
                }
            }
            // Rule 205.3m: "loses all creature types" (after a changeling's
            // characteristic-defining ability, 613.3).
            if ch.lose_all_creature_types {
                let card = p.card_mut();
                card.all_creature_types = false;
                card.subtypes
                    .retain(|t| crate::subtypes::creature_type_named(t).is_none());
            }
            // Rule 613.1d: "loses all land types"; 305.6: with a basic land
            // type goes its intrinsic mana ability (a basic land card's
            // "{T}: Add [mana]" is that ability).
            if ch.lose_all_land_types {
                let lost: Vec<Ability> = p
                    .card
                    .subtypes
                    .iter()
                    .filter_map(|t| is_basic_land_type(t))
                    .map(Ability::tap_for_mana)
                    .collect();
                p.card_mut()
                    .subtypes
                    .retain(|t| !crate::subtypes::is_land_type(t));
                while let Some(i) = p.card.abilities.iter().position(|a| lost.contains(a)) {
                    p.card_mut().abilities.remove(i);
                    if i < p.granted.len() {
                        p.granted.remove(i);
                    }
                }
            }
            // Rule 205.3m: "is all creature types".
            if ch.all_creature_types && !p.card.all_creature_types {
                p.card_mut().all_creature_types = true;
            }
            // Rule 205.4b: a gained supertype leaves its types and other
            // supertypes alone.
            for st in &ch.add_supertypes {
                if !p.card.supertypes.contains(st) {
                    p.card_mut().supertypes.push(*st);
                }
            }
            // Rule 205.4: "isn't snow" removes only that supertype.
            if p.card
                .supertypes
                .iter()
                .any(|st| ch.lose_supertypes.contains(st))
            {
                p.card_mut()
                    .supertypes
                    .retain(|st| !ch.lose_supertypes.contains(st));
            }
            let chosen_type = chosen.kind.filter(|_| ch.add_chosen_type);
            for st in ch.add_subtypes.iter().chain(chosen_type) {
                if !p.card.subtypes.contains(st) {
                    p.card_mut().subtypes.push(st.clone());
                }
            }
            if let Does::CreatureTypes { every, types } = &does {
                if *every && !p.card.all_creature_types {
                    p.card_mut().all_creature_types = true;
                }
                for t in types {
                    if !p.card.subtypes.contains(t) {
                        p.card_mut().subtypes.push(t.clone());
                    }
                }
            }
            // Rule 205.1a: "that's no longer an Equipment".
            if !ch.lose_subtypes.is_empty() {
                p.card_mut()
                    .subtypes
                    .retain(|t| !ch.lose_subtypes.contains(t));
            }
            // Rule 612.8.
            let chosen_name = chosen.name.filter(|_| ch.set_chosen_name);
            if let Some(name) = ch.set_name.as_ref().or(chosen_name) {
                let card = p.card_mut();
                card.name = name.clone();
                card.all_nonlegendary_creature_names = false;
            }
            // Rule 201.2a: names in addition to its own.
            if ch.all_nonlegendary_creature_names && !p.card.all_nonlegendary_creature_names {
                p.card_mut().all_nonlegendary_creature_names = true;
            }
        }
        (View::Changes(ch, chosen), Layer::Color) => {
            // Rules 202.2f / 105.3: an effect sets the object's colors.
            if let Some(colors) = &ch.set_colors {
                p.card_mut().colors = colors.clone();
            }
            // Rules 105.3 / 607.2d: "is the chosen color".
            if let Some(color) = chosen.color.filter(|_| ch.set_chosen_color) {
                p.card_mut().colors = vec![color];
            }
            // Rules 105.3 / 607.2d: "is the chosen color in addition to its
            // other colors".
            let chosen = chosen.color.filter(|_| ch.add_chosen_color);
            for color in ch.add_colors.iter().copied().chain(chosen) {
                if !p.card.colors.contains(&color) {
                    p.card_mut().colors.push(color);
                }
            }
        }
        (View::Changes(ch, _), Layer::Ability) => {
            if ch.lose_all_abilities && ch.keep_mana_abilities {
                // Rule 605.1a: "except mana abilities".
                remove_abilities(p, |a| !a.is_mana_ability());
            } else if ch.lose_all_abilities {
                p.clear_abilities();
            }
            // Rule 113.10b: "loses [keyword]": every instance of it.
            if !ch.lose_keywords.is_empty() {
                remove_abilities(p, |a| loses_keyword(a, &ch.lose_keywords));
            }
            if !ch.lose_keyword_abilities.is_empty() {
                remove_abilities(p, |a| ch.lose_keyword_abilities.iter().any(|k| k.is(a)));
            }
            // Rule 113.10b: "loses '[ability]'": every instance of it.
            if !ch.lose_abilities.is_empty() {
                remove_abilities(p, |a| ch.lose_abilities.contains(a));
            }
            // Rules 113.10b / 702.16h: "loses protection from [color]".
            if !ch.lose_protection_from.is_empty() {
                lose_protection(p, &ch.lose_protection_from, s.object(id));
            }
            for (nth, a) in ch.add_abilities.iter().enumerate() {
                p.grant(granted_by(s, a, c.source), c, nth);
            }
        }
        (View::Changes(ch, _), Layer::PtSet) => {
            if let Some((pw, t)) = ch.set_base_pt {
                let card = p.card_mut();
                card.power = Some(pw);
                card.toughness = Some(t);
            }
            if let Some(pw) = ch.set_base_power {
                p.card_mut().power = Some(pw);
            }
            if let Some(t) = ch.set_base_toughness {
                p.card_mut().toughness = Some(t);
            }
            if let Some(kind) = &ch.base_pt_from_counters {
                let n = s.object(id).map_or(0, |o| o.counter(kind) as i32);
                let card = p.card_mut();
                card.power = Some(n);
                card.toughness = Some(n);
            }
            set_power_toughness(p, &does);
        }
        (View::Grant(a), Layer::Ability) => p.grant(granted_by(s, a, c.source), c, 0),
        // Rule 613.1f: each gained with this effect's timestamp.
        (View::AbilitiesOf(of), Layer::Ability) => {
            let Does::Abilities(gained) = does else {
                return;
            };
            for (a, from) in gained {
                // Rule 606.3: a loyalty ability it already has adds nothing.
                if of.loyalty_only && p.card.abilities.contains(&a) {
                    continue;
                }
                p.grant_from(a, c.timestamp, from);
            }
        }
        // Rules 613.4a / 613.4b.
        (View::SetBase(..), Layer::PtSet) | (View::Define(..), Layer::PtDefine) => {
            set_power_toughness(p, &does);
        }
        (View::Bestowed, Layer::Type) => {
            crate::mechanics::bestow::apply_types(p.card_mut());
        }
        (View::Bestowed, Layer::Ability) => p.grant(crate::mechanics::bestow::enchant(), c, 0),
        (View::Encoded(card), Layer::Ability) => {
            p.grant(crate::mechanics::cipher::encoded_trigger(card), c, 0)
        }
        (View::Suspected, Layer::Ability) => {
            for a in crate::mechanics::suspect::abilities() {
                p.grant(a, c, 0);
            }
        }
        (View::Modify(..), Layer::PtModify) => {
            if let Does::PowerToughness(pw, t) = does {
                modify_power_toughness(p.card_mut(), pw.unwrap_or(0), t.unwrap_or(0));
            }
        }
        (View::ModifyFixed(pw, t), Layer::PtModify) => {
            modify_power_toughness(p.card_mut(), pw, t);
        }
        (View::Counters, Layer::PtModify) => {
            let Some(obj) = s.object(id) else { return };
            let (dp, dt) = counters_power_toughness(obj);
            modify_power_toughness(p.card_mut(), dp, dt);
        }
        (View::Hone, Layer::PtModify) => {
            let n = hone_bonus(s, id);
            modify_power_toughness(p.card_mut(), n, 0);
        }
        (View::Switch, Layer::PtSwitch) => {
            let card = p.card_mut();
            std::mem::swap(&mut card.power, &mut card.toughness);
        }
        _ => {}
    }
}

/// Rule 613.4c: power and toughness modified by `dp` / `dt`. Rule 208.5: a
/// creature with no value for its power or toughness (a planeswalker that
/// became a creature) has 0, which is modified; rule 208.3: a noncreature
/// has none, and the modification does nothing (208.3a).
fn modify_power_toughness(card: &mut CardDefinition, dp: i32, dt: i32) {
    if card.is_creature() {
        card.power = Some(card.power.unwrap_or(0) + dp);
        card.toughness = Some(card.toughness.unwrap_or(0) + dt);
    } else {
        card.power = card.power.map(|x| x + dp);
        card.toughness = card.toughness.map(|x| x + dt);
    }
}

/// Rule 305.6: the intrinsic mana ability of each basic land type. A land
/// printed with "({T}: Add {U} or {R}.)" has them written as that one
/// ability, which isn't added a second time.
fn intrinsic_mana_abilities(p: &mut Partial) {
    if !p.card.is_land() {
        return;
    }
    // The result depends on the card alone, and most lands come here with
    // their printed card, shared: it's remembered for that card (kept
    // alive by the memo, so its address isn't reused), and every
    // computation of a basic land shares one copy instead of making its own.
    type Memo = std::collections::HashMap<usize, (Arc<CardDefinition>, Arc<CardDefinition>, usize)>;
    thread_local! {
        static INTRINSIC: RefCell<Memo> = RefCell::new(Memo::new());
    }
    let address = Arc::as_ptr(&p.card) as usize;
    if let Some((card, added)) = INTRINSIC.with(|m| {
        m.borrow()
            .get(&address)
            .map(|(_, card, added)| (card.clone(), *added))
    }) {
        p.card = card;
        for _ in 0..added {
            p.granted_by_rule(None);
        }
        return;
    }
    let before = p.card.clone();
    let types: Vec<ManaType> = p
        .card
        .subtypes
        .iter()
        .filter_map(|t| is_basic_land_type(t))
        .collect();
    let mut added = 0;
    for mana in types {
        let ability = Ability::tap_for_mana(mana);
        let has_it = |a: &Ability| {
            *a == ability
                || a.tap_mana_choice()
                    .is_some_and(|options| options.contains(&mana))
        };
        if !p.card.abilities.iter().any(has_it) {
            p.add_by_rule(ability);
            added += 1;
        }
    }
    // Only a card shared with something else (an object's), not one this
    // computation made.
    let here = 1 + usize::from(Arc::ptr_eq(&before, &p.card));
    if Arc::strong_count(&before) > here {
        INTRINSIC.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() >= 1024 {
                m.clear();
            }
            m.insert(address, (before, p.card.clone(), added));
        });
    }
}

/// Rule 113.11: the keywords the permanent `id` can't have now.
pub(crate) fn banned_keywords(s: &GameState, id: ObjectId) -> Vec<Keyword> {
    if !s.object(id).is_some_and(|o| o.is_on_battlefield())
        || !s.could_have_static(|st| matches!(st, StaticAbility::CantHaveKeyword { .. }))
    {
        return vec![];
    }
    let mut banned = vec![];
    for src in s.static_sources() {
        for st in s.active_statics(src) {
            if let StaticAbility::CantHaveKeyword { filter, keyword } = st
                && crate::engine::targets::object_matches(
                    s,
                    &filter,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                )
            {
                banned.push(keyword);
            }
        }
    }
    banned
}

/// Whether an object losing the keywords `lost` loses `a`: every instance
/// of each (rule 113.10b), with hexproof every "hexproof from [quality]"
/// ability too (rule 702.11e), and with banding every "bands with other"
/// ability (rule 702.22b).
pub(crate) fn loses_keyword(a: &Ability, lost: &[Keyword]) -> bool {
    match a {
        Ability::Keyword(k) => lost.contains(k),
        Ability::HexproofFrom(_) | Ability::HexproofFromAbilities => {
            lost.contains(&Keyword::Hexproof)
        }
        Ability::BandsWithOther(_) => lost.contains(&Keyword::Banding),
        _ => false,
    }
}

/// Rule 702.147a: decayed represents a triggered ability as well as a
/// static one: once layer 6 is done, each instance of the keyword the
/// object has, however it got it (printed, granted, or a decayed counter,
/// 122.1b), comes with "When this creature attacks, sacrifice it at end of
/// combat", with the keyword's grant timestamp.
fn keyword_triggered_abilities(p: &mut Partial) {
    let decayed: Vec<Option<u64>> = p
        .card
        .abilities
        .iter()
        .zip(p.granted.iter())
        .filter(|(a, _)| matches!(a, Ability::Keyword(Keyword::Decayed)))
        .map(|(_, granted)| granted.at)
        .collect();
    for granted in decayed {
        p.card_mut()
            .abilities
            .push(crate::mechanics::decayed::attack_trigger());
        p.granted_by_rule(granted);
    }
}

/// Removes the abilities matching `remove` (with where they're from).
fn remove_abilities(p: &mut Partial, remove: impl Fn(&Ability) -> bool) {
    if !p.card.abilities.iter().any(&remove) {
        return;
    }
    let keep: Vec<bool> = p.card.abilities.iter().map(|a| !remove(a)).collect();
    let mut flags = keep.iter();
    p.granted.retain(|_| *flags.next().unwrap_or(&true));
    let mut flags = keep.iter();
    p.card_mut()
        .abilities
        .retain(|_| *flags.next().unwrap_or(&true));
}

/// Rules 113.10b / 702.16h: its protections from `colors` are gone, also
/// where one is among several of "protection from each color" or "from each
/// of [an object's] colors".
fn lose_protection(p: &mut Partial, colors: &[Color], obj: Option<&GameObject>) {
    let without = |from: &ObjectFilter| -> Option<ObjectFilter> {
        // "The color of your choice" (607.2d) is the color chosen.
        let chosen = |p: &Predicate| match p {
            Predicate::Source(SourceRelation::ChosenColor) => obj?.chosen_color,
            Predicate::Source(SourceRelation::SecondChosenColor) => obj?.second_chosen_color,
            _ => None,
        };
        let any = || ObjectFilter::in_zone(crate::target::FilterZone::Any);
        let left = |c: &Color| !colors.contains(c);
        match from.all.as_slice() {
            [Predicate::Color(from)] if !from.iter().all(left) => {
                let rest: Vec<Color> = from.iter().copied().filter(|c| left(c)).collect();
                (!rest.is_empty()).then(|| any().with(Predicate::Color(rest)))
            }
            [one] if chosen(one).is_some_and(|c| !left(&c)) => None,
            [
                Predicate::Shares {
                    quality: SharedQuality::Color,
                    with,
                    ..
                },
            ] => Some(
                any().any_of(
                    Color::ALL
                        .into_iter()
                        .filter(left)
                        .map(|c| {
                            any().color(c).shares(
                                SharedQuality::Color,
                                (**with).clone().with(Predicate::Color(vec![c])),
                            )
                        })
                        .collect(),
                ),
            ),
            _ => Some(from.clone()),
        }
    };
    let abilities = p.card.abilities.clone();
    let left: Vec<(Ability, Granted)> = abilities
        .iter()
        .zip(p.granted.iter())
        .filter_map(|(a, granted)| {
            let kept = match a {
                Ability::ProtectionFrom(from) => Ability::ProtectionFrom(without(from)?),
                Ability::ProtectionKeepingAuras { from, keeps } => {
                    Ability::ProtectionKeepingAuras {
                        from: without(from)?,
                        keeps: keeps.clone(),
                    }
                }
                Ability::ProtectionKeepingAttached {
                    from,
                    keeps,
                    granter,
                } => Ability::ProtectionKeepingAttached {
                    from: without(from)?,
                    keeps: keeps.clone(),
                    granter: *granter,
                },
                other => other.clone(),
            };
            Some((kept, granted.clone()))
        })
        .collect();
    p.granted = left
        .iter()
        .map(|(_, granted)| granted.clone())
        .collect::<Vec<_>>()
        .into();
    p.card_mut().abilities = left.into_iter().map(|(a, _)| a).collect();
}

/// The object's characteristics as layers 1 to 3 leave them, with the
/// characteristic-defining abilities that come first in layer 4: what the
/// effects of the later layers start from.
/// Rules 612.5 / 701.12h: `id`'s rules text now: what's printed on it (or
/// copied, 613.2c), as the text-changing effects of layer 3 have it.
pub(crate) fn rules_text(s: &GameState, id: ObjectId) -> Option<ContinuousEffectKind> {
    let card = starting(s, s.object(id)?).card;
    Some(ContinuousEffectKind::RulesText {
        abilities: card.abilities.clone(),
        circled_colors: card.circled_colors.clone(),
    })
}

fn starting(s: &GameState, obj: &GameObject) -> Partial {
    let id = obj.id;
    // Rule 406.3a: a card exiled face down has no characteristics.
    if obj.face_down && obj.zone == Zone::Exile {
        return Partial::new(Arc::new(CardDefinition::no_characteristics()));
    }
    // Rule 613.2c: layer 1 is done; these are the copiable values.
    let mut card = obj.card.clone();
    // Rules 713.5c / 202.3c: a melded permanent has its combined back
    // face's characteristics, with its front faces' mana values added up
    // (not part of its copiable values).
    if let Some(mana_value) = crate::mechanics::meld::melded_mana_value(obj) {
        Arc::make_mut(&mut card).meld = Some(Box::new(crate::card::Meld::Melded { mana_value }));
    }
    // Rules 613.2a / 707.2c: "enchanted creature is a copy of the chosen
    // creature": the chosen creature's values as they were when the effect
    // began (the latest such Aura wins).
    if obj.is_on_battlefield()
        && let Some(values) = s
            .permanents()
            .filter(|a| a.attached_to == Some(id))
            .filter(|a| {
                a.card
                    .abilities
                    .contains(&Ability::Static(StaticAbility::AttachedIsCopyOfChosen))
            })
            .filter_map(|a| a.chosen_copy_values.as_ref().map(|v| (a.timestamp, v)))
            .max_by_key(|(t, _)| *t)
            .map(|(t, v)| (t, (**v).clone()))
    {
        let (began, mut values) = values;
        values.is_token = card.is_token;
        // Rule 110.5c: a flipped permanent stays flipped.
        card = crate::mechanics::flip::half(Arc::new(values), obj.flipped);
        // Rule 731.2a: what merged with it since is added.
        card = obj.copying_with_merged_since(card, began);
    }
    // Rules 613.2b / 708.2: layer 1b: a face-down spell or permanent has
    // the face-down characteristics as its copiable values.
    if obj.face_down_as.is_some() {
        card = obj.values_after_layer_1();
    }
    // Rules 709.5 / 709.5c: a Room permanent's shared type line: without a
    // half's unlocked designation it lacks that half's name, mana cost and
    // rules text (part of its copiable values, so right after layer 1).
    if obj.is_on_battlefield()
        && let Some(view) = crate::mechanics::room::permanent_characteristics(&card, &obj.unlocked)
    {
        card = Arc::new(view);
    }
    // Rule 613.1c: layer 3: its own text change comes first, its timestamp
    // being the permanent's (613.7a).
    if obj.is_on_battlefield()
        && let Some(text) = full_text_of_top_graveyard_card(s, obj, &card)
    {
        card = Arc::new(text);
    }
    // Rule 613.1c: layer 3, text-changing effects (612), before any
    // ability is added (612.3), so `granted` is sized after.
    crate::engine::text::apply(s, id, &mut card);
    // Rules 722.2 / 722.2c: a station card's printed power and toughness
    // are part of its station symbol's static ability, so the card has
    // none of its own.
    if card.power.is_some()
        && !card.is_creature()
        && crate::mechanics::station::has_no_printed_pt(&card)
    {
        let c = Arc::make_mut(&mut card);
        c.power = None;
        c.toughness = None;
    }
    let mut partial = Partial::new(card);
    // Rules 702.73a / 604.3 / 613.3: changeling, a characteristic-defining
    // ability, makes it every creature type in layer 4 before any other
    // effect there, in every zone.
    if partial.card.is_changeling() && !partial.card.all_creature_types {
        partial.card_mut().all_creature_types = true;
    }
    // Rules 604.3 / 613.3: "[this] is also a Cleric, Rogue, Warrior, and
    // Wizard", likewise first in layer 4, in every zone.
    let also: Vec<String> = partial
        .card
        .abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Static(StaticAbility::CharacteristicSubtypes(t)) => Some(t),
            _ => None,
        })
        .flatten()
        .filter(|t| !partial.card.subtypes.contains(t))
        .cloned()
        .collect();
    if !also.is_empty() {
        let card = partial.card_mut();
        for t in also {
            if !card.subtypes.contains(&t) {
                card.subtypes.push(t);
            }
        }
    }
    partial
}

/// Rule 122.1a: what the +X/+Y and -X/-Y counters on the object add to its
/// power and toughness together.
fn counters_power_toughness(obj: &crate::object::GameObject) -> (i32, i32) {
    obj.counters
        .iter()
        .filter_map(|(kind, n)| {
            let (p, t) = kind.power_toughness_change()?;
            Some((p * *n as i32, t * *n as i32))
        })
        .fold((0, 0), |(a, b), (p, t)| (a + p, b + t))
}
