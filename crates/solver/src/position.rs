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
//!   leads to, until something goes through all of it (noted too);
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
use std::hash::{DefaultHasher, Hasher};
use std::rc::Rc;

use mtg_engine_core::ability::Ability;
use mtg_engine_core::event::GameEvent;
use mtg_engine_core::lookups::{Kinds, Lookups, timed_effects};
use mtg_engine_core::object::GameObject;
use mtg_engine_core::shared::Shared;
use mtg_engine_core::stack::StackSource;
use mtg_engine_core::state::{ContinuousEffect, ContinuousEffectKind};
use mtg_engine_core::{GameState, ObjectId, Zone};
use serde::ser::{self, Serialize};

use crate::canon::{Canon, Key, MANA_SPENT, STAMPS, key_with};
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
        if self.keep.picked {
            return key_with(s, self.canon);
        }
        Builder::of(s, *self).key()
    }
}

/// How many of this turn's events the key of `s` keeps only as `keep`
/// says: the later ones, those since what's half done began, it keeps
/// whole. (`Lookups::watch` is given the same number.)
pub fn settled_events(s: &GameState) -> usize {
    let events = s.history.this_turn.len();
    if let Some(from) = s.under_way.as_ref().and_then(|u| u.from.as_deref()) {
        return settled_events(from).min(events);
    }
    let at_rest = s.pending.is_none()
        && s.paused_resolution.is_none()
        && s.pending_triggers.is_empty()
        && s.held_triggers.is_empty()
        && s.entering.is_empty();
    if at_rest {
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
    /// The objects of the game, by id (ascending).
    objects: Vec<(u32, Rc<Part>)>,
    /// The other parts.
    loose: Vec<Rc<Part>>,
    /// The timestamps of the effects that don't only add: all of the order
    /// of timestamps that can matter to those that do.
    basis: Vec<u64>,
}

/// An object, and its part.
type Written = (Shared<GameObject>, Rc<Part>);

thread_local! {
    /// The parts of objects written lately, by the object's address (kept
    /// alive with it, so an address is never another object's), and what
    /// was kept.
    static OBJECTS: RefCell<HashMap<(usize, [bool; 4]), Written>> =
        RefCell::new(HashMap::new());
}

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
    Object,
    /// An object as it was where the action under way was taken.
    ObjectBefore,
}

impl<'a> Builder<'a> {
    fn of(s: &'a GameState, position: Position) -> Self {
        let mut b = Builder {
            s,
            position,
            objects: Vec::with_capacity(s.objects.len()),
            loose: vec![],
            basis: vec![],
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
        self.loose.push(Rc::new(w.part));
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
            self.loose.push(Rc::new(w.part));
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
            let mut part = self.object(o);
            if let Some(n) = places.get(&id.0) {
                let mut p = (*part).clone();
                p.bytes.push(INT);
                p.bytes.extend_from_slice(&i64::from(*n).to_le_bytes());
                part = Rc::new(p);
            }
            match &now {
                None => self.objects.push((id.0, part)),
                Some(_) => {
                    let mut w = self.part(Tag::ObjectBefore);
                    w.id(id.0);
                    let at = w.part.bytes.len() as u32;
                    w.part.append(&part, at);
                    self.loose.push(Rc::new(w.part));
                }
            }
        }
        if let Some(now) = now {
            self.objects = now;
        }
    }

    /// One object's part (remembered).
    fn object(&self, o: &Shared<GameObject>) -> Rc<Part> {
        let keep = self.position.keep;
        let given = keep.given_statics;
        let address = &**o as *const GameObject as usize;
        let k = (
            address,
            [
                self.position.canon.mana_spent_lengths,
                given,
                keep.resolutions,
                keep.spells_they_were,
            ],
        );
        if let Some(p) = OBJECTS.with(|m| m.borrow().get(&k).map(|(_, p)| p.clone())) {
            return p;
        }
        let mut w = self.part(Tag::Object);
        if !given && !matches!(o.zone, Zone::Battlefield | Zone::PhasedOut | Zone::Command) {
            w.times = Times::None;
        }
        w.object(o);
        let part = Rc::new(w.part);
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
    /// still names.
    fn last_known(&mut self, s: &GameState) {
        if s.last_known.is_empty()
            && s.last_known_off_battlefield.is_empty()
            && s.left_stack.is_empty()
        {
            return;
        }
        let mut seen: BTreeSet<u32> = s.objects.keys().map(|id| id.0).collect();
        let mut next: Vec<u32> = seen.iter().copied().collect();
        if self.position.keep.departed {
            next.extend(
                s.last_known
                    .keys()
                    .map(|id| id.0)
                    .filter(|id| seen.insert(*id)),
            );
        }
        let reach = |p: &Part, seen: &mut BTreeSet<u32>, next: &mut Vec<u32>| {
            next.extend(
                p.ids
                    .iter()
                    .map(|(_, id)| *id)
                    .filter(|id| seen.insert(*id)),
            );
        };
        for p in self.objects.iter().map(|(_, p)| p).chain(&self.loose) {
            reach(p, &mut seen, &mut next);
        }
        while let Some(id) = next.pop() {
            let oid = ObjectId(id);
            for (tag, known) in [
                (Tag::LastKnown, &s.last_known),
                (Tag::LastKnownElsewhere, &s.last_known_off_battlefield),
            ] {
                if let Some(o) = known.get(&oid) {
                    let mut w = self.part(tag);
                    w.id(id);
                    if o.zone != Zone::Battlefield {
                        w.times = Times::None;
                    }
                    w.object(o);
                    reach(&w.part, &mut seen, &mut next);
                    self.loose.push(Rc::new(w.part));
                }
            }
            for e in &s.left_stack {
                if matches!(e.source, StackSource::Spell(x) if x == oid)
                    || e.ability_id == Some(oid)
                {
                    let mut w = self.part(Tag::LeftStack);
                    e.serialize(&mut w).expect("entries serialize");
                    reach(&w.part, &mut seen, &mut next);
                    self.loose.push(Rc::new(w.part));
                }
            }
        }
    }

    /// Numbers the objects by what they are and what names them, and puts
    /// the numbers in.
    fn key(&self) -> Key {
        // The things named: the objects, and ids of ones that are gone.
        let mut names: Vec<u32> = self.objects.iter().map(|(id, _)| *id).collect();
        let present = names.len();
        {
            let mut gone: Vec<u32> = vec![];
            for p in self.objects.iter().map(|(_, p)| p).chain(self.loose.iter()) {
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
            .map(|(_, p)| &**p)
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
        let first: Vec<u64> = parts
            .iter()
            .map(|(p, _)| {
                let mut h = hash64(&p.bytes);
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
        let write = |i: usize| -> Vec<u8> {
            let (p, slots) = &parts[i];
            let mut bytes = p.bytes.clone();
            for ((pos, _), slot) in p.ids.iter().zip(slots) {
                let pos = *pos as usize;
                let n = slot.map_or(0, |n| rank[n]);
                bytes[pos..pos + 4].copy_from_slice(&n.to_le_bytes());
            }
            for (from, to) in &p.sets {
                let at = |j: u32| p.ids[j as usize].0 as usize;
                let mut ranks: Vec<u32> = (*from..*to)
                    .map(|j| slots[j as usize].map_or(0, |n| rank[n]))
                    .collect();
                ranks.sort_unstable();
                for (j, n) in (*from..*to).zip(ranks) {
                    bytes[at(j)..at(j) + 4].copy_from_slice(&n.to_le_bytes());
                }
            }
            let ranks = p.stamps.iter().map(|(at, v)| (at, stamp(v)));
            for (at, r) in ranks.chain(p.times.iter().map(|(at, v)| (at, time(v)))) {
                let at = *at as usize;
                bytes[at..at + 4].copy_from_slice(&r.to_le_bytes());
            }
            bytes
        };
        let mut a = DefaultHasher::new();
        a.write_u8(0xA5);
        let mut b = DefaultHasher::new();
        b.write_u8(0x5A);
        let mut feed = |bytes: &[u8]| {
            a.write_usize(bytes.len());
            a.write(bytes);
            b.write(bytes);
            b.write_usize(bytes.len());
        };
        feed(&(names.len() as u32).to_le_bytes());
        for &i in order.iter().filter(|&&i| i < present) {
            feed(&rank[i].to_le_bytes());
            feed(&write(i));
        }
        let mut rest: Vec<Vec<u8>> = (present..parts.len()).map(write).collect();
        rest.sort_unstable();
        for bytes in &rest {
            feed(bytes);
        }
        ((a.finish() as u128) << 64) | b.finish() as u128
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
const SKIPPED: [&str; 18] = [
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
            | ("StackEntry" | "PendingTrigger", "source_name" | "text") => return Ok(()),
            ("GameObject", "ability_resolutions_this_turn") if !self.keep.resolutions => {
                return Ok(());
            }
            ("GameObject", "spell_it_was") if !self.keep.spells_they_were => return Ok(()),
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

fn hash64(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    h.write(bytes);
    h.finish()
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
