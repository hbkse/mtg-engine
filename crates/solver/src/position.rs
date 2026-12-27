//! What a state is as a position: the search's key, the same for every way
//! of reaching the same position (the same spells in another order, cast in
//! another step), so that each position is searched once.
//!
//! [`crate::canon`]'s key is the whole state up to renumbering, the turn's
//! events and every zone in order. Two lines that differ only in the order
//! of what they did have different keys there, though nothing that can still
//! happen depends on it. This key leaves out:
//!
//! - **this turn's events**, but for the kinds something looked up, and
//!   their order but for the kinds whose order something looked up. That
//!   isn't judged from the cards: the engine notes every lookup
//!   (`mtg_engine_core::lookups`), and the search, on noting one the key
//!   leaves out, starts over with a key that keeps it (`Search`). When the
//!   search ends, everything it did depended only on what its key keeps;
//! - **the order of zones** other than libraries, noted in the same way: a
//!   graveyard's order when something asks for it, and the whole state in
//!   its order once something is chosen at random from a list. The
//!   battlefield's creatures stay in order while the opponent has one (the
//!   blocking policy's tie-break, `blocking`);
//! - **object ids**, which are only names: they're replaced by a numbering
//!   of the objects by what they are and what refers to them;
//! - **what's known of objects that are gone** and that nothing in the state
//!   leads to, until something goes through all of it (noted too). Of one
//!   that only what's past leads to (a creature it dealt damage to, an event
//!   it was in), and not what's still to happen (a spell or ability on the
//!   stack, an effect, a delayed trigger), the key keeps that something is
//!   known of it, but how it was only once something looks at that (noted);
//! - **what a card was** in the zone it came from (rule 400.7), the creature
//!   that died, until something goes back so (noted): that it became the
//!   card is kept only where something else leads to the creature;
//! - **what made the mana in a pool**, and its order there, where no card
//!   reads the sources of mana (`payments::forget_sources`);
//! - **when effects that only add began** (+N/+N until end of turn, a keyword
//!   gained), but for what they came before and after of the effects that
//!   take away or set something (rule 613.7);
//! - words that are only shown (names of sources, origins of effects).
//!
//! Everything else is kept: a field of the state this module doesn't name is
//! part of the key, so a new one in the engine is covered without a change
//! here.
//!
//! A state that asks something in the middle of an action is where the
//! action was taken from, the action and the answers so far: the engine
//! goes on by running it again from there (`ActionUnderWay`).
//!
//! # Why it's sound
//!
//! Take a finished search. What it did in each state it searched (the moves
//! found, the states they lead to, whether one is won) read nothing the key
//! leaves out, so it comes out the same, up to names, in every state with
//! the same key: the same moves lead to states that again have the same
//! keys. So a state skipped because its key had been searched has the
//! outcome found for it. The numbering can only fail to merge, never merge
//! wrongly: it's one-to-one, whatever breaks its ties.
//!
//! That takes for granted that the engine treats ids as names and gives the
//! same outcomes whatever the order of what it goes through (but where it
//! notes otherwise). `Options::check_merges` checks it by play: on meeting a
//! key again through a different state, it plays every move of both and
//! compares the keys they lead to.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use mtg_engine_core::ability::Ability;
use mtg_engine_core::event::GameEvent;
use mtg_engine_core::lookups::{Kinds, Lookups, Watch, timed_effects};
use mtg_engine_core::mana::ManaUnit;
use mtg_engine_core::object::GameObject;
use mtg_engine_core::shared::Shared;
use mtg_engine_core::stack::StackSource;
use mtg_engine_core::state::{ContinuousEffect, ContinuousEffectKind};
use mtg_engine_core::{GameState, ObjectId, Zone};
use serde::ser::{self, Serialize};

use crate::canon::{Canon, Key, MANA_SOURCES, MANA_SPENT, STAMPS, key_with};
use crate::play::OPP;

/// What the keys keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub canon: Canon,
    /// What was looked up, of what a key leaves out unless it was.
    pub keep: Lookups,
}

impl Position {
    /// The key of `s`.
    pub fn key(&self, s: &GameState) -> Key {
        self.key_and_left_out(s).0
    }

    /// The key of `s`, and the objects that left of which it keeps only that
    /// they did ([`Self::watch`]).
    pub fn key_and_left_out(&self, s: &GameState) -> (Key, LeftOut) {
        if self.keep.picked {
            return (key_with(s, self.canon), LeftOut::default());
        }
        let b = Builder::of(s, *self);
        (b.key(), b.left_out)
    }

    /// For `Lookups::watch`, to note what's looked up of `s`, and of the
    /// states it leads to, that its key keeps only as `keep` says
    /// (`left_out`: `key_and_left_out`).
    pub fn watch(&self, s: &GameState, left_out: LeftOut) -> Watch {
        Watch {
            events_from: settled_events(s),
            objects_from: new_objects(s),
            left_out: left_out.out.into(),
        }
    }
}

/// Which of the objects that left a key keeps only that they did.
#[derive(Clone, Debug, Default)]
pub struct LeftOut {
    /// Those, ascending.
    out: Vec<ObjectId>,
    /// Those of which it keeps all that's known.
    whole: Vec<ObjectId>,
}

impl LeftOut {
    /// Whether this key, of a state a move led to, keeps something that the
    /// key of the state before (`Position::watch`) left out: a spell or
    /// ability on the stack came to name what only the past did. Then the
    /// key before said too little, as if that had been looked at.
    pub fn brings_back(&self, before: &Watch) -> bool {
        !before.left_out.is_empty()
            && self
                .whole
                .iter()
                .any(|id| before.left_out.binary_search(id).is_ok())
    }
}

/// The objects of `s` whose ids are at least this moved since what's half
/// done began: its key names what they were in the zone they came from,
/// and what the others were only as `keep` says.
fn new_objects(s: &GameState) -> ObjectId {
    if let Some(from) = s.under_way.as_ref().and_then(|u| u.from.as_deref()) {
        return new_objects(from);
    }
    let half_done = s.history.this_turn.unnoted().iter().skip(settled_events(s));
    half_done
        .filter_map(|e| match e {
            GameEvent::ZoneChange { object, .. } => Some(*object),
            _ => None,
        })
        .min()
        .unwrap_or(ObjectId(s.next_object_id))
}

/// How many of this turn's events the key of `s` keeps only as `keep`
/// says: the later ones, those since what's half done began, it keeps
/// whole.
fn settled_events(s: &GameState) -> usize {
    let events = s.history.this_turn.len();
    if let Some(from) = s.under_way.as_ref().and_then(|u| u.from.as_deref()) {
        return settled_events(from).min(events);
    }
    let settled = s.pending.is_none()
        && s.paused_resolution.is_none()
        && s.pending_triggers.is_empty()
        && s.held_triggers.is_empty()
        && s.entering.is_empty();
    if settled {
        return events;
    }
    let mut from = s.history.group_start as usize;
    if let Some(p) = &s.paused_resolution {
        for began in [p.ctx.events_from, p.ctx.process_from]
            .into_iter()
            .flatten()
        {
            from = from.min(began as usize);
        }
    }
    from.min(events)
}

/// A part of the state, written out: its bytes, with a gap wherever an
/// object is named or a timestamp stands.
#[derive(Clone, Debug, Default)]
struct Part {
    bytes: Vec<u8>,
    /// Where an object's number goes, and which object.
    ids: Vec<(u32, u32)>,
    /// Which of `ids` (from, to) are a list whose order doesn't matter.
    sets: Vec<(u32, u32)>,
    /// Where the rank of a timestamp, or of an identity drawn from the same
    /// counter, goes (`canon::STAMPS`), and its value.
    stamps: Vec<(u32, u64)>,
    /// Where goes how many of `Builder::basis` a timestamp comes after, and
    /// its value.
    times: Vec<(u32, u64)>,
    /// `digest` of the bytes, gaps and all, once it's written (`finish`).
    digest: u128,
}

/// Whether an effect only adds: none of its kind changes what another
/// makes, so only what sets or takes away has to come before or after it
/// (rule 613.7).
fn only_adds(e: &ContinuousEffect) -> bool {
    let keyword = |a: &Ability| matches!(a, Ability::Keyword(_));
    match &e.kind {
        // Layer 7c: added up, after all that's set in 7b (rule 613.4).
        ContinuousEffectKind::ModifyPowerToughness { .. } => true,
        ContinuousEffectKind::GainAbility(a) => keyword(a),
        ContinuousEffectKind::Characteristics(c) => {
            let mut rest = c.clone();
            rest.add_types.clear();
            rest.add_subtypes.clear();
            rest.add_supertypes.clear();
            rest.add_colors.clear();
            rest.all_creature_types = false;
            rest.add_abilities.retain(|a| !keyword(a));
            rest == Default::default()
        }
        _ => false,
    }
}

struct Builder<'a> {
    s: &'a GameState,
    position: Position,
    /// The objects of the game, by id (ascending), each with its place in
    /// its zone where that matters.
    objects: Vec<(u32, Rc<Part>, Option<u32>)>,
    /// The other parts.
    loose: Vec<Rc<Part>>,
    /// The timestamps of the effects that don't only add: all of the order
    /// of timestamps that can matter to those that do.
    basis: Vec<u64>,
    /// The objects from this id on came to be since what's half done began:
    /// what they were is all there. What the others were, only as far as it
    /// was looked up (`last_known`).
    new_objects_from: ObjectId,
    /// Which of `GameState::left_stack` are written.
    left_stack_written: Vec<usize>,
    /// The objects that left of which only that they did is written.
    left_out: LeftOut,
}

/// An object, and its part.
type Written = (Shared<GameObject>, Rc<Part>);

thread_local! {
    /// The parts of objects written lately, by the object's address (kept
    /// alive with it, so an address is never another object's), and what
    /// was kept.
    static OBJECTS: RefCell<HashMap<Remembered, Written>> = RefCell::new(HashMap::new());
}

/// What a remembered part is of: the object's address, what was kept, and
/// for the last known information of an object, whose, and which.
type Remembered = (usize, [bool; 5], Option<(u32, u8)>);

/// At most this many objects' parts are remembered.
const REMEMBERED: usize = 20_000;

/// What a loose part is (its first byte).
#[repr(u8)]
#[derive(Clone, Copy)]
enum Tag {
    State,
    Effect,
    DelayedTrigger,
    SpecialAction,
    PlayPermission,
    NextSpell,
    /// Events of kinds whose order was looked up, in order.
    Ordered,
    /// An event of another kind looked up.
    Event,
    /// The events since what's half done began.
    HalfDone,
    LastKnown,
    LastKnownElsewhere,
    LeftStack,
    /// What an object was in the zone it came from.
    Former,
    /// There's last known information of an object.
    Known,
    KnownElsewhere,
    Object,
    /// An object as it was where the action under way was taken.
    ObjectBefore,
}

/// The parts that aren't about what's still to happen: they name objects as
/// they were, or as the objects there now do.
const PAST: [Tag; 8] = [
    Tag::Event,
    Tag::Ordered,
    Tag::LastKnown,
    Tag::LastKnownElsewhere,
    Tag::Former,
    Tag::Known,
    Tag::KnownElsewhere,
    Tag::ObjectBefore,
];

impl<'a> Builder<'a> {
    fn of(s: &'a GameState, position: Position) -> Self {
        let mut b = Builder {
            s,
            position,
            objects: Vec::with_capacity(s.objects.len()),
            loose: vec![],
            basis: vec![],
            new_objects_from: new_objects(s),
            left_stack_written: vec![],
            left_out: LeftOut::default(),
        };
        b.write(s);
        // The state the action under way was taken in: what differs.
        if let Some(from) = s.under_way.as_ref().and_then(|u| u.from.as_deref()) {
            b.s = from;
            b.write(from);
            b.s = s;
        }
        b.basis.sort_unstable();
        b.basis.dedup();
        b
    }

    fn part(&self, tag: Tag) -> Writer<'a> {
        let mut w = Writer::new(self.s, self.position);
        w.part.bytes.push(tag as u8);
        w
    }

    /// `value` written as a loose part.
    fn add<T: Serialize + ?Sized>(&mut self, tag: Tag, value: &T) {
        let mut w = self.part(tag);
        value.serialize(&mut w).expect("states serialize");
        self.loose.push(w.part.finish());
    }

    fn write(&mut self, s: &'a GameState) {
        // The rest of the state (`SKIPPED` left out).
        self.add(Tag::State, s);
        for e in &s.continuous_effects {
            let mut w = self.part(Tag::Effect);
            if only_adds(e) {
                w.times = Times::Relative;
            } else {
                self.basis.push(e.timestamp);
            }
            e.serialize(&mut w).expect("effects serialize");
            self.loose.push(w.part.finish());
        }
        for e in &s.delayed_triggers {
            self.add(Tag::DelayedTrigger, e);
        }
        for e in &s.special_actions {
            self.add(Tag::SpecialAction, e);
        }
        for e in &s.play_permissions {
            self.add(Tag::PlayPermission, e);
        }
        for e in &s.next_spell_effects {
            self.add(Tag::NextSpell, e);
        }
        self.history(s);
        self.game_objects(s);
        self.last_known(s);
    }

    /// The events something can still look up.
    fn history(&mut self, s: &GameState) {
        let events = s.history.this_turn.unnoted();
        let (settled, half_done) = events.split_at(settled_events(s));
        if !half_done.is_empty() {
            self.add(Tag::HalfDone, half_done);
        }
        let Lookups { kinds, ordered, .. } = self.position.keep;
        if kinds == Kinds::NONE {
            return;
        }
        let (in_order, others): (Vec<&GameEvent>, Vec<&GameEvent>) = settled
            .iter()
            .filter(|e| kinds.has(e.kind()))
            .partition(|e| ordered.has(e.kind()));
        if !in_order.is_empty() {
            self.add(Tag::Ordered, &in_order);
        }
        for e in others {
            self.add(Tag::Event, e);
        }
    }

    /// Every object in the game.
    fn game_objects(&mut self, s: &GameState) {
        let keep = self.position.keep;
        // Where an object's place in its zone matters: its number there.
        let mut places: HashMap<u32, u32> = HashMap::new();
        for p in &s.players {
            let graveyard = keep.graveyard_order.then_some(&p.graveyard);
            for zone in std::iter::once(&p.library).chain(graveyard) {
                places.extend(zone.iter().zip(0..).map(|(id, i)| (id.0, i)));
            }
        }
        // The opponent's permanents (what they do at one time is done in
        // that order), and all once a creature of theirs could block: the
        // blocking policy's tie-break.
        let permanents = || s.battlefield.iter().filter_map(|id| s.object(*id));
        let blockers = permanents().any(|o| o.controller == OPP && may_be_creature(s, o));
        let ordered =
            permanents().filter(|o| o.controller == OPP || (blockers && may_be_creature(s, o)));
        places.extend(ordered.zip(0..).map(|(o, i)| (o.id.0, i)));
        // Of the state an action under way was taken in, what has changed.
        let now = (!self.objects.is_empty()).then(|| std::mem::take(&mut self.objects));
        for (id, o) in &s.objects {
            if keep.given_statics || timed_effects(o) {
                self.basis.push(o.timestamp);
            }
            let part = self.object(o, None);
            let place = places.get(&id.0).copied();
            match &now {
                None => self.objects.push((id.0, part, place)),
                Some(_) => {
                    let mut w = self.part(Tag::ObjectBefore);
                    w.id(id.0);
                    let at = w.part.bytes.len() as u32;
                    w.part.append(&part, at);
                    if let Some(place) = place {
                        w.int(place.into());
                    }
                    self.loose.push(w.part.finish());
                }
            }
        }
        if let Some(now) = now {
            self.objects = now;
        }
    }

    /// One object's part (remembered); with `known`, that of the last known
    /// information of the object with that id, one of `Tag`.
    fn object(&self, o: &Shared<GameObject>, known: Option<(u32, Tag)>) -> Rc<Part> {
        let keep = self.position.keep;
        let given = keep.given_statics;
        let id = known.map_or(o.id, |(id, _)| ObjectId(id));
        let former_id = keep.former_ids || id >= self.new_objects_from;
        let address = &**o as *const GameObject as usize;
        let k = (
            address,
            [
                self.position.canon.mana_spent_lengths,
                given,
                keep.resolutions,
                keep.spells_they_were,
                former_id,
            ],
            known.map(|(id, tag)| (id, tag as u8)),
        );
        if let Some(p) = OBJECTS.with(|m| m.borrow().get(&k).map(|(_, p)| p.clone())) {
            return p;
        }
        let mut w;
        match known {
            None => {
                w = self.part(Tag::Object);
                if !given && !matches!(o.zone, Zone::Battlefield | Zone::PhasedOut | Zone::Command)
                {
                    w.times = Times::None;
                }
            }
            Some((id, tag)) => {
                w = self.part(tag);
                w.id(id);
                if o.zone != Zone::Battlefield {
                    w.times = Times::None;
                }
            }
        }
        w.former_id = former_id;
        w.object(o);
        let part = w.part.finish();
        OBJECTS.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() >= REMEMBERED {
                m.clear();
            }
            m.insert(k, (o.clone(), part.clone()));
        });
        part
    }

    /// What's known of the objects no longer there that something kept
    /// still names. How they were is all there only of those that what's
    /// still to happen names (what's on the stack, a delayed trigger, ...);
    /// of the others (`left_out`), such as a creature that dealt damage to
    /// one still there, only as far as it was looked up.
    fn last_known(&mut self, s: &GameState) {
        let keep = self.position.keep;
        self.left_stack_written.clear();
        let (known, elsewhere) = (
            s.last_known.unnoted(),
            s.last_known_off_battlefield.unnoted(),
        );
        // What objects were, for those that don't name it.
        let mut became: Vec<(u32, u32)> = [&*s.objects, known, elsewhere]
            .into_iter()
            .flatten()
            .filter(|(id, _)| !keep.former_ids && **id < self.new_objects_from)
            .filter_map(|(id, o)| Some((id.0, o.previous_id?.0)))
            .collect();
        became.sort_unstable();
        became.dedup();
        // The ids named, and those of them whose objects are all there.
        let mut named: BTreeSet<u32> = s.objects.keys().map(|id| id.0).collect();
        let mut whole: BTreeSet<u32> = BTreeSet::new();
        // Those still to go on from.
        let mut next: Vec<u32> = named.iter().copied().collect();
        let mut next_whole: Vec<u32> = match keep.departed {
            true => known.keys().map(|id| id.0).collect(),
            false => vec![],
        };
        let new = s.objects.range(self.new_objects_from..);
        next_whole.extend(new.map(|(id, _)| id.0));
        for (_, p, _) in &self.objects {
            next.extend(p.ids.iter().map(|(_, id)| *id));
        }
        for p in &self.loose {
            let past = PAST.iter().any(|tag| *tag as u8 == p.bytes[0]);
            let to = if past { &mut next } else { &mut next_whole };
            to.extend(p.ids.iter().map(|(_, id)| *id));
        }
        loop {
            if let Some(id) = next_whole.pop() {
                next.push(id);
                if !whole.insert(id) {
                    continue;
                }
                for (tag, known) in [
                    (Tag::LastKnown, known),
                    (Tag::LastKnownElsewhere, elsewhere),
                ] {
                    if let Some(o) = known.get(&ObjectId(id)) {
                        let part = self.object(o, Some((id, tag)));
                        next.extend(part.ids.iter().map(|(_, id)| *id));
                        self.loose.push(part);
                    }
                }
            } else if let Some(id) = next.pop() {
                if keep.as_they_left && !whole.contains(&id) {
                    next_whole.push(id);
                }
                named.insert(id);
            } else {
                // The entries of what's named, and what became of it, which
                // is then named with it.
                let before = (self.loose.len(), became.len());
                self.left_stack(s, &named, &mut next_whole);
                became.retain(|(id, was)| {
                    if !named.contains(was) {
                        return true;
                    }
                    let mut w = self.part(Tag::Former);
                    w.id(*id);
                    w.id(*was);
                    self.loose.push(w.part.finish());
                    next.push(*id);
                    false
                });
                if before == (self.loose.len(), became.len()) {
                    break;
                }
            }
        }
        for id in named.difference(&whole) {
            for (tag, known) in [(Tag::Known, known), (Tag::KnownElsewhere, elsewhere)] {
                if known.contains_key(&ObjectId(*id)) {
                    let mut w = self.part(tag);
                    w.id(*id);
                    self.loose.push(w.part.finish());
                    self.left_out.out.push(ObjectId(*id));
                }
            }
        }
        self.left_out.out.sort_unstable();
        self.left_out.out.dedup();
        self.left_out.whole = whole.into_iter().map(ObjectId).collect();
    }

    /// The entries of the spells and abilities that left the stack, of
    /// those `named`; what they name is still to happen, if they're copied.
    fn left_stack(&mut self, s: &GameState, named: &BTreeSet<u32>, names: &mut Vec<u32>) {
        for (i, e) in s.left_stack.iter().enumerate() {
            let spell = match e.source {
                StackSource::Spell(x) => Some(x),
                _ => None,
            };
            let ids = [spell, e.ability_id];
            if self.left_stack_written.contains(&i)
                || !ids.into_iter().flatten().any(|id| named.contains(&id.0))
            {
                continue;
            }
            self.left_stack_written.push(i);
            let mut w = self.part(Tag::LeftStack);
            e.serialize(&mut w).expect("entries serialize");
            names.extend(w.part.ids.iter().map(|(_, id)| *id));
            self.loose.push(w.part.finish());
        }
    }

    /// Numbers the objects by what they are and what names them, and puts
    /// the numbers in.
    fn key(&self) -> Key {
        // The things named: the objects, and ids of ones that are gone.
        let mut names: Vec<u32> = self.objects.iter().map(|(id, ..)| *id).collect();
        let present = names.len();
        {
            let mut gone: Vec<u32> = vec![];
            for p in self
                .objects
                .iter()
                .map(|(_, p, _)| p)
                .chain(self.loose.iter())
            {
                for (_, id) in &p.ids {
                    if names[..present].binary_search(id).is_err() {
                        gone.push(*id);
                    }
                }
            }
            gone.sort_unstable();
            gone.dedup();
            names.extend(gone);
        }
        let index = |id: u32| -> Option<usize> {
            names[..present].binary_search(&id).ok().or_else(|| {
                names[present..]
                    .binary_search(&id)
                    .ok()
                    .map(|i| i + present)
            })
        };
        let parts: Vec<(&Part, Vec<Option<usize>>)> = self
            .objects
            .iter()
            .map(|(_, p, _)| &**p)
            .chain(self.loose.iter().map(|p| &**p))
            .map(|p| (p, p.ids.iter().map(|(_, id)| index(*id)).collect()))
            .collect();
        // Refinement: each object's colour is what it is, then also what it
        // refers to and what refers to it, until that tells no more apart.
        let mut stamps: Vec<u64> = parts
            .iter()
            .flat_map(|(p, _)| p.stamps.iter().map(|(_, v)| *v))
            .collect();
        stamps.sort_unstable();
        stamps.dedup();
        let stamp = |v: &u64| stamps.binary_search(v).expect("collected") as u32;
        let time = |v: &u64| self.basis.partition_point(|b| b <= v) as u32;
        let place = |i: usize| self.objects.get(i).and_then(|(_, _, place)| *place);
        let first: Vec<u64> = parts
            .iter()
            .enumerate()
            .map(|(i, (p, _))| {
                let mut h = mix(p.digest as u64, (p.digest >> 64) as u64);
                h = place(i).map_or(h, |n| mix(h, u64::from(n)));
                for (_, v) in &p.stamps {
                    h = mix(h, u64::from(stamp(v)));
                }
                for (_, v) in &p.times {
                    h = mix(h, u64::from(time(v)));
                }
                h
            })
            .collect();
        let mut colour: Vec<u64> = (0..names.len())
            .map(|i| if i < present { first[i] } else { 0x5EED })
            .collect();
        let mut referred = vec![false; names.len()];
        for n in parts.iter().flat_map(|(_, slots)| slots.iter().flatten()) {
            referred[*n] = true;
        }
        let round = |colour: &mut Vec<u64>| {
            let mut incoming = vec![0u64; names.len()];
            let mut next = colour.clone();
            for (i, (p, slots)) in parts.iter().enumerate() {
                if slots.is_empty() {
                    continue;
                }
                let own = if i < present { colour[i] } else { first[i] };
                let of = |slot: &Option<usize>| slot.map_or(1, |n| colour[n]);
                // Each slot's place: the first of its list's, in a list
                // whose order doesn't matter.
                let mut h = own;
                let mut sets = p.sets.iter().peekable();
                let mut j = 0;
                while j < slots.len() {
                    match sets.next_if(|(from, _)| *from as usize == j) {
                        Some((_, to)) => {
                            let sum = slots[j..*to as usize]
                                .iter()
                                .fold(0u64, |a, s| a.wrapping_add(mix(of(s), 7)));
                            h = mix(h, sum);
                            j = *to as usize;
                        }
                        None => {
                            h = mix(h, of(&slots[j]));
                            j += 1;
                        }
                    }
                }
                let mut sets = p.sets.iter().peekable();
                for (j, slot) in slots.iter().enumerate() {
                    while sets.next_if(|(_, to)| *to as usize <= j).is_some() {}
                    let place = match sets.peek() {
                        Some((from, _)) if *from as usize <= j => *from as u64,
                        _ => j as u64,
                    };
                    if let Some(n) = slot {
                        incoming[*n] = incoming[*n].wrapping_add(mix(h, place));
                    }
                }
                if i < present {
                    next[i] = h;
                }
            }
            for (n, i) in next.iter_mut().zip(&incoming) {
                *n = mix(*n, *i);
            }
            *colour = next;
        };
        let classes = |colour: &[u64]| {
            let mut c = colour.to_vec();
            c.sort_unstable();
            c.dedup();
            c.len()
        };
        let settle = |colour: &mut Vec<u64>| {
            let mut n = classes(colour);
            loop {
                round(colour);
                let m = classes(colour);
                if m <= n {
                    break;
                }
                n = m;
            }
        };
        round(&mut colour);
        settle(&mut colour);
        // Objects alike in every way seen, that something refers to: one of
        // them (whichever: they're interchangeable, nearly always) is told
        // apart, and what refers to it with it.
        loop {
            let mut c: Vec<(u64, usize)> = (0..names.len()).map(|i| (colour[i], i)).collect();
            c.sort_unstable();
            let Some(w) = c.windows(2).find(|w| w[0].0 == w[1].0 && referred[w[0].1]) else {
                break;
            };
            colour[w[0].1] = mix(w[0].0, 0xD1FF);
            settle(&mut colour);
        }
        let mut order: Vec<usize> = (0..names.len()).collect();
        // Ties (objects alike in every way seen) by id: any order will do.
        order.sort_by_key(|&i| (colour[i], names[i]));
        let mut rank = vec![0u32; names.len()];
        for (r, &i) in order.iter().enumerate() {
            rank[i] = r as u32 + 1;
        }
        // Each part with its gaps filled in: what's between them, then what
        // goes in each.
        let whole = |i: usize| -> u128 {
            let (p, slots) = &parts[i];
            let mut d = Digest::new();
            d.add(p.digest as u64, (p.digest >> 64) as u64);
            d.add(place(i).map_or(0, |n| u64::from(n) + 1), slots.len() as u64);
            let mut ranks: Vec<u32> = slots.iter().map(|n| n.map_or(0, |n| rank[n])).collect();
            for (from, to) in &p.sets {
                ranks[*from as usize..*to as usize].sort_unstable();
            }
            let stamps = p.stamps.iter().map(|(_, v)| stamp(v));
            let times = p.times.iter().map(|(_, v)| time(v));
            for n in ranks.into_iter().chain(stamps).chain(times) {
                d.add(u64::from(n), 0);
            }
            d.finish()
        };
        let mut d = Digest::new();
        d.add(names.len() as u64, present as u64);
        for &i in order.iter().filter(|&&i| i < present) {
            let part = whole(i);
            d.add(u64::from(rank[i]), 0);
            d.add(part as u64, (part >> 64) as u64);
        }
        let mut rest: Vec<u128> = (present..parts.len()).map(whole).collect();
        rest.sort_unstable();
        for part in rest {
            d.add(part as u64, (part >> 64) as u64);
        }
        d.finish()
    }
}

/// Whether it's a creature, or could be one.
fn may_be_creature(s: &GameState, o: &GameObject) -> bool {
    o.card.is_creature()
        || o.card.power.is_some()
        || !o.card.abilities.is_empty()
        || s.continuous_effects
            .iter()
            .any(|e| e.affected.contains(&o.id))
}

/// Fields of `GameState` left out of the main part: per-`apply` inputs and
/// outputs, counters, and what `Builder` writes apart.
const SKIPPED: [&str; 19] = [
    "asked_by",
    "log",
    "replacement_choices",
    "replacement_order",
    "next_object_id",
    "next_timestamp",
    "card_table",
    "objects",
    "battlefield",
    "exile",
    "command",
    "last_known",
    "last_known_off_battlefield",
    "left_stack",
    "continuous_effects",
    "delayed_triggers",
    "special_actions",
    "play_permissions",
    "next_spell_effects",
];

/// Lists of objects whose order is only the one they were named in.
const UNORDERED: [&str; 6] = [
    "affected",
    "sacrificed_for_cost",
    "crewed_by",
    "saddled_by",
    "convoked",
    "attachment_ids_when_left",
];

/// How an object's or effect's own timestamps are written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Times {
    /// By rank, as every other.
    Ranked,
    /// By what they come after of `Builder::basis`.
    Relative,
    /// Not at all.
    None,
}

struct Writer<'a> {
    s: &'a GameState,
    mana_spent_lengths: bool,
    keep: Lookups,
    /// Whether the object written names what it was in the zone it came from.
    former_id: bool,
    part: Part,
    /// The structs being written, outermost first.
    within: Vec<&'static str>,
    times: Times,
    /// Inside the random generator: its numbers as they are.
    raw: bool,
    /// Inside a field or variant that holds timestamps or identities
    /// (`canon::STAMPS`): any other number is written as it is.
    stamping: bool,
    /// Inside the object's or effect's own.
    timing: bool,
}

const NONE: u8 = 0;
const SOME: u8 = 1;
const END: u8 = 2;
const SEQ: u8 = 3;
const SMALL: u8 = 4;
const INT: u8 = 5;
const STAMP: u8 = 6;
const ID: u8 = 7;
const STR: u8 = 8;
const VARIANT: u8 = 9;
const TRUE: u8 = 10;
const FALSE: u8 = 11;
const RELATIVE: u8 = 12;

impl Part {
    /// The part, all written.
    fn finish(mut self) -> Rc<Part> {
        self.digest = Digest::of(&self.bytes);
        Rc::new(self)
    }

    /// `other`, whose bytes go at `at`, the end.
    fn append(&mut self, other: &Part, at: u32) {
        let slots = self.ids.len() as u32;
        self.bytes.extend_from_slice(&other.bytes);
        self.ids
            .extend(other.ids.iter().map(|(p, id)| (p + at, *id)));
        self.sets
            .extend(other.sets.iter().map(|(a, b)| (a + slots, b + slots)));
        self.stamps
            .extend(other.stamps.iter().map(|(p, v)| (p + at, *v)));
        self.times
            .extend(other.times.iter().map(|(p, v)| (p + at, *v)));
    }
}

impl<'a> Writer<'a> {
    fn new(s: &'a GameState, position: Position) -> Self {
        Writer {
            s,
            mana_spent_lengths: position.canon.mana_spent_lengths,
            keep: position.keep,
            former_id: true,
            part: Part::default(),
            within: vec![],
            times: Times::Ranked,
            raw: false,
            stamping: false,
            timing: false,
        }
    }
    fn tag(&mut self, t: u8) {
        self.part.bytes.push(t);
    }
    fn int(&mut self, v: i64) {
        if let Ok(b) = i8::try_from(v) {
            self.part.bytes.extend_from_slice(&[SMALL, b as u8]);
        } else {
            self.tag(INT);
            self.part.bytes.extend_from_slice(&v.to_le_bytes());
        }
    }
    fn str(&mut self, v: &str) {
        self.tag(STR);
        self.part
            .bytes
            .extend_from_slice(&(v.len() as u32).to_le_bytes());
        self.part.bytes.extend_from_slice(v.as_bytes());
    }
    fn id(&mut self, id: u32) {
        self.tag(ID);
        if id == ObjectId::NONE.0 {
            self.part.bytes.extend_from_slice(&u32::MAX.to_le_bytes());
            return;
        }
        let pos = self.part.bytes.len() as u32;
        self.part.bytes.extend_from_slice(&[0; 4]);
        self.part.ids.push((pos, id));
    }

    /// An object. What its abilities did is a set, kept in the order it
    /// happened.
    fn object(&mut self, o: &GameObject) {
        let several = [
            &o.abilities_activated_this_turn,
            &o.abilities_activated_ever,
            &o.triggers_fired_this_turn,
            &o.triggers_fired_ever,
            &o.done_once_this_turn,
        ]
        .iter()
        .any(|l| l.len() > 1)
            || o.ability_resolutions_this_turn.len() > 1;
        if !several {
            return o.serialize(&mut *self).expect("objects serialize");
        }
        let mut o = o.clone();
        for l in [
            &mut o.abilities_activated_this_turn,
            &mut o.abilities_activated_ever,
            &mut o.triggers_fired_this_turn,
            &mut o.triggers_fired_ever,
            &mut o.done_once_this_turn,
        ] {
            l.sort_by_cached_key(|a| format!("{a:?}"));
        }
        o.ability_resolutions_this_turn
            .sort_by_cached_key(|a| format!("{a:?}"));
        o.serialize(&mut *self).expect("objects serialize");
    }

    /// `v`, a number that means something only next to another.
    fn relative(&mut self, key: &str, v: i64) -> R {
        self.str(key);
        self.tag(RELATIVE);
        self.int(v);
        Ok(())
    }

    fn field<T: ?Sized + Serialize>(&mut self, key: &'static str, value: &T) -> R {
        let of = self.within.last().copied().unwrap_or("");
        if self.within.len() == 1 && of == "GameState" {
            if SKIPPED.contains(&key) {
                return Ok(());
            }
            if key == "rng" {
                self.raw = true;
                let r = value.serialize(&mut *self);
                self.raw = false;
                return r;
            }
        }
        let number = || {
            let mut l = List::default();
            let _ = value.serialize(&mut l);
            l.0.first().map(|v| *v as i64)
        };
        match (of, key) {
            // What `Builder` writes, and words for display.
            ("Player", "library" | "hand" | "graveyard" | "name")
            | ("History", "this_turn" | "group" | "group_start")
            | ("ActionUnderWay", "from" | "logged")
            | ("GameObject", "id" | "origin")
            | ("ContinuousEffect" | "DelayedTrigger", "origin")
            | ("StackEntry" | "PendingTrigger", "source_name" | "text")
            | ("StackEntry" | "PendingTrigger" | "ResolutionContext", "created_by") => {
                return Ok(());
            }
            ("GameObject", "ability_resolutions_this_turn") if !self.keep.resolutions => {
                return Ok(());
            }
            ("GameObject", "spell_it_was") if !self.keep.spells_they_were => return Ok(()),
            ("GameObject", "previous_id") if !self.former_id && self.within.len() == 1 => {
                return Ok(());
            }
            ("ManaPool", "units") if self.mana_spent_lengths => {
                let units = serde_json::to_value(value).ok();
                let mut units: Vec<ManaUnit> = units
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default();
                crate::payments::forget_sources(&mut units);
                self.str(key);
                return units.serialize(&mut *self);
            }
            // Lists of names, whose order is only that they were added in.
            ("Player", "resolved_spell_names" | "cycled_this_game") => {
                let names = serde_json::to_value(value).ok();
                let mut names: Vec<String> = names
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default();
                names.sort_unstable();
                self.str(key);
                return names.serialize(&mut *self);
            }
            ("GameObject" | "ContinuousEffect", "timestamp")
            | ("GameObject", "counter_timestamps")
                if self.times == Times::None =>
            {
                return Ok(());
            }
            _ if self.mana_spent_lengths && key == MANA_SOURCES => return Ok(()),
            _ if self.mana_spent_lengths && MANA_SPENT.contains(&key) => {
                let mut l = List::default();
                let _ = value.serialize(&mut l);
                if let Some(n) = l.1 {
                    self.str(key);
                    self.int(n as i64);
                    return Ok(());
                }
            }
            // Places in the turn's events: how far back from now.
            (_, "events_from" | "process_from" | "began") => {
                if let Some(v) = number() {
                    return self.relative(key, self.s.history.this_turn.len() as i64 - v);
                }
            }
            ("PendingTrigger", "group") => {
                if let Some(v) = number() {
                    return self.relative(key, i64::from(self.s.history.group) - v);
                }
            }
            // Which triggers went on the stack together: by the first of
            // them, not by number.
            ("StackEntry", "trigger_batch") => {
                if let Some(v) = number() {
                    let same = |b: Option<u32>| b.map(i64::from) == Some(v);
                    let first = self.s.stack.iter().position(|e| same(e.trigger_batch));
                    return self.relative(key, first.map_or(-1, |i| i as i64));
                }
            }
            _ => {}
        }
        self.str(key);
        let was = std::mem::replace(&mut self.stamping, STAMPS.contains(&key));
        let own = matches!(of, "GameObject" | "ContinuousEffect")
            && matches!(key, "timestamp" | "counter_timestamps");
        let timed = std::mem::replace(&mut self.timing, own && self.times == Times::Relative);
        let from = self.part.ids.len() as u32;
        let r = value.serialize(&mut *self);
        self.stamping = was;
        self.timing = timed;
        let to = self.part.ids.len() as u32;
        if to - from > 1 && UNORDERED.contains(&key) {
            self.part.sets.push((from, to));
        }
        r
    }
}

/// A 128-bit hash, made for speed: nobody picks what's hashed, so it need
/// only be unlikely to give two different inputs the same value by chance.
/// Two sums, each multiplying what's added into all of what came before.
struct Digest(u64, u64);

impl Digest {
    fn new() -> Digest {
        Digest(0x243F_6A88_85A3_08D3, 0x1319_8A2E_0370_7344)
    }

    fn add(&mut self, x: u64, y: u64) {
        let fold = |a: u64, b: u64| {
            let product = u128::from(a) * u128::from(b);
            product as u64 ^ (product >> 64) as u64
        };
        let Digest(a, b) = *self;
        self.0 = fold(a ^ x ^ 0xA409_3822_299F_31D0, y ^ 0x082E_FA98_EC4E_6C89)
            .wrapping_add(b.rotate_left(23));
        self.1 = fold(b ^ y ^ 0x4528_21E6_38D0_1377, x ^ 0xBE54_66CF_34E9_0C6C)
            .wrapping_add(a.rotate_left(41));
    }

    fn of(bytes: &[u8]) -> u128 {
        let mut d = Digest::new();
        let (whole, rest) = bytes.as_chunks::<16>();
        let mut last = [0; 16];
        last[..rest.len()].copy_from_slice(rest);
        for chunk in whole.iter().chain([&last]) {
            let both = u128::from_le_bytes(*chunk);
            d.add(both as u64, (both >> 64) as u64);
        }
        d.add(bytes.len() as u64, 0);
        d.finish()
    }

    fn finish(mut self) -> u128 {
        self.add(0xC0AC_29B7_C97C_50DD, 0x3F84_D5B5_B547_0917);
        self.add(0x9216_D5D9_8979_FB1B, 0xD131_0BA6_98DF_B5AC);
        u128::from(self.0) << 64 | u128::from(self.1)
    }
}

fn mix(a: u64, b: u64) -> u64 {
    let x = (a ^ b.rotate_left(29)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (x ^ (x >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ (x >> 29)
}

#[derive(Debug)]
pub struct Error(String);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
impl ser::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Error(msg.to_string())
    }
}

type R = Result<(), Error>;

impl ser::Serializer for &mut Writer<'_> {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> R {
        self.tag(if v { TRUE } else { FALSE });
        Ok(())
    }
    fn serialize_i8(self, v: i8) -> R {
        self.int(v.into());
        Ok(())
    }
    fn serialize_i16(self, v: i16) -> R {
        self.int(v.into());
        Ok(())
    }
    fn serialize_i32(self, v: i32) -> R {
        self.int(v.into());
        Ok(())
    }
    fn serialize_i64(self, v: i64) -> R {
        self.int(v);
        Ok(())
    }
    fn serialize_u8(self, v: u8) -> R {
        self.int(v.into());
        Ok(())
    }
    fn serialize_u16(self, v: u16) -> R {
        self.int(v.into());
        Ok(())
    }
    fn serialize_u32(self, v: u32) -> R {
        self.int(v.into());
        Ok(())
    }
    /// The engine's timestamps and the identities it draws from the same
    /// counter: their rank among the ones kept.
    fn serialize_u64(self, v: u64) -> R {
        if self.raw {
            self.tag(INT);
            self.part.bytes.extend_from_slice(&v.to_le_bytes());
            return Ok(());
        }
        if !self.stamping {
            self.int(v as i64);
            return Ok(());
        }
        self.tag(STAMP);
        let pos = self.part.bytes.len() as u32;
        self.part.bytes.extend_from_slice(&[0; 4]);
        if self.timing {
            self.part.times.push((pos, v));
        } else {
            self.part.stamps.push((pos, v));
        }
        Ok(())
    }
    fn serialize_f32(self, v: f32) -> R {
        self.int(v.to_bits().into());
        Ok(())
    }
    fn serialize_f64(self, v: f64) -> R {
        self.tag(INT);
        self.part
            .bytes
            .extend_from_slice(&v.to_bits().to_le_bytes());
        Ok(())
    }
    fn serialize_char(self, v: char) -> R {
        self.int(i64::from(u32::from(v)));
        Ok(())
    }
    fn serialize_str(self, v: &str) -> R {
        self.str(v);
        Ok(())
    }
    fn serialize_bytes(self, v: &[u8]) -> R {
        self.int(v.len() as i64);
        self.part.bytes.extend_from_slice(v);
        Ok(())
    }
    fn serialize_none(self) -> R {
        self.tag(NONE);
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> R {
        self.tag(SOME);
        value.serialize(self)
    }
    fn serialize_unit(self) -> R {
        self.tag(NONE);
        Ok(())
    }
    fn serialize_unit_struct(self, _name: &'static str) -> R {
        self.tag(NONE);
        Ok(())
    }
    fn serialize_unit_variant(self, _name: &'static str, index: u32, _variant: &'static str) -> R {
        self.tag(VARIANT);
        self.part
            .bytes
            .extend_from_slice(&(index as u16).to_le_bytes());
        Ok(())
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, name: &'static str, value: &T) -> R {
        if name == "ObjectId" {
            let mut l = List::default();
            value.serialize(&mut l)?;
            if let Some(id) = l.0.first() {
                self.id(*id as u32);
                return Ok(());
            }
        }
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _name: &'static str,
        index: u32,
        variant: &'static str,
        value: &T,
    ) -> R {
        self.tag(VARIANT);
        self.part
            .bytes
            .extend_from_slice(&(index as u16).to_le_bytes());
        let stamps = STAMPS.contains(&variant);
        let was = std::mem::replace(&mut self.stamping, stamps);
        let r = value.serialize(&mut *self);
        self.stamping = was;
        r
    }
    fn serialize_seq(self, _len: Option<usize>) -> Result<Self, Error> {
        self.tag(SEQ);
        Ok(self)
    }
    fn serialize_tuple(self, _len: usize) -> Result<Self, Error> {
        self.tag(SEQ);
        Ok(self)
    }
    fn serialize_tuple_struct(self, _name: &'static str, _len: usize) -> Result<Self, Error> {
        self.tag(SEQ);
        Ok(self)
    }
    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self, Error> {
        self.tag(VARIANT);
        self.part
            .bytes
            .extend_from_slice(&(index as u16).to_le_bytes());
        Ok(self)
    }
    fn serialize_map(self, _len: Option<usize>) -> Result<Self, Error> {
        self.tag(SEQ);
        Ok(self)
    }
    fn serialize_struct(self, name: &'static str, _len: usize) -> Result<Self, Error> {
        self.within.push(name);
        Ok(self)
    }
    fn serialize_struct_variant(
        self,
        name: &'static str,
        index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self, Error> {
        self.tag(VARIANT);
        self.part
            .bytes
            .extend_from_slice(&(index as u16).to_le_bytes());
        self.within.push(name);
        Ok(self)
    }
}

macro_rules! elements {
    ($($trait:ident :: $f:ident),*) => {
        $(impl ser::$trait for &mut Writer<'_> {
            type Ok = ();
            type Error = Error;
            fn $f<T: ?Sized + Serialize>(&mut self, value: &T) -> R {
                value.serialize(&mut **self)
            }
            fn end(self) -> R {
                self.tag(END);
                Ok(())
            }
        })*
    };
}
elements!(
    SerializeSeq::serialize_element,
    SerializeTuple::serialize_element,
    SerializeTupleStruct::serialize_field,
    SerializeTupleVariant::serialize_field
);
impl ser::SerializeMap for &mut Writer<'_> {
    type Ok = ();
    type Error = Error;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> R {
        key.serialize(&mut **self)
    }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> R {
        value.serialize(&mut **self)
    }
    fn end(self) -> R {
        self.tag(END);
        Ok(())
    }
}
macro_rules! fields {
    ($($trait:ident),*) => {
        $(impl ser::$trait for &mut Writer<'_> {
            type Ok = ();
            type Error = Error;
            fn serialize_field<T: ?Sized + Serialize>(&mut self, key: &'static str, value: &T) -> R {
                self.field(key, value)
            }
            fn end(self) -> R {
                self.tag(END);
                self.within.pop();
                Ok(())
            }
        })*
    };
}
fields!(SerializeStruct, SerializeStructVariant);

/// Reads the numbers in a value (one, an optional one, a list of them),
/// and a list's length.
#[derive(Default)]
struct List(Vec<u64>, Option<usize>);

macro_rules! numbers {
    ($($f:ident($t:ty)),*) => {
        $(fn $f(self, v: $t) -> R { self.0.push(v as u64); Ok(()) })*
    };
}
macro_rules! nothing {
    ($($f:ident($($n:ident : $t:ty),*)),*) => {
        $(fn $f(self, $($n: $t),*) -> R { Ok(()) })*
    };
}

impl ser::Serializer for &mut List {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = Self;
    type SerializeTuple = ser::Impossible<(), Error>;
    type SerializeTupleStruct = ser::Impossible<(), Error>;
    type SerializeTupleVariant = ser::Impossible<(), Error>;
    type SerializeMap = ser::Impossible<(), Error>;
    type SerializeStruct = ser::Impossible<(), Error>;
    type SerializeStructVariant = ser::Impossible<(), Error>;
    numbers!(
        serialize_i8(i8),
        serialize_i16(i16),
        serialize_i32(i32),
        serialize_i64(i64),
        serialize_u8(u8),
        serialize_u16(u16),
        serialize_u32(u32),
        serialize_u64(u64)
    );
    nothing!(
        serialize_bool(_v: bool),
        serialize_f32(_v: f32),
        serialize_f64(_v: f64),
        serialize_char(_v: char),
        serialize_str(_v: &str),
        serialize_bytes(_v: &[u8]),
        serialize_none(),
        serialize_unit(),
        serialize_unit_struct(_n: &'static str),
        serialize_unit_variant(_n: &'static str, _i: u32, _v: &'static str)
    );
    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> R {
        value.serialize(self)
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _n: &'static str, v: &T) -> R {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _value: &T,
    ) -> R {
        Ok(())
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Self, Error> {
        self.1 = len;
        Ok(self)
    }
    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_tuple_struct(
        self,
        _n: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_tuple_variant(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_struct(
        self,
        _n: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_struct_variant(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Error> {
        Err(Error("not a list".into()))
    }
}
impl ser::SerializeSeq for &mut List {
    type Ok = ();
    type Error = Error;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> R {
        value.serialize(&mut **self)
    }
    fn end(self) -> R {
        Ok(())
    }
}
