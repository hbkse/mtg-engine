//! Resolving spells and abilities (608): their instructions, one by one.
//!
//! An instruction that needs a choice stops the game for it, and is come back
//! to with `State::stage` one further.
use crate::cards::*;
use crate::cast::MOST_X;
use crate::events::Event;
use crate::look::{Past, Seen};
use crate::mana::{Busy, Spent};
use crate::play::{Choice, Game};
use crate::state::*;

/// What an instruction says of the ones after it.
enum Then {
    Next,
    Skip(u16),
    /// A player has to choose something first.
    Wait,
}
use Then::*;

const fn bit(i: u8) -> u128 {
    1 << i
}

/// The slots in a set.
fn slots(set: u128) -> All {
    let mut out = All::default();
    let mut left = set;
    while left != 0 {
        out.push(left.trailing_zeros() as u8);
        left &= left - 1;
    }
    out
}

impl<'a> Game<'a> {
    /// Rule 608.
    pub(crate) fn resolve(&mut self, mut item: Item) {
        // Rule 608.2b: illegal targets are ignored; all of them, and it does
        // nothing.
        let (mut chosen, mut legal) = (0, 0);
        let whole = item;
        // "Controlled by different players" is about both of them.
        let related = |n: u8| self.spec(&whole, n).is_some_and(|x| x.other_controller);
        let apart =
            (1..item.chosen).all(|n| !related(n) || self.apart(whole.targets[n as usize], &whole));
        for n in 0..item.chosen {
            let t = item.targets[n as usize];
            if t != Tgt::None {
                chosen += 1;
                if apart
                    && self
                        .spec(&whole, n)
                        .is_some_and(|spec| self.legal(spec, t, &whole))
                {
                    legal += 1;
                } else {
                    item.targets[n as usize] = Tgt::None;
                }
            }
        }
        let text = self.text(&item);
        let off = chosen > 0 && legal == 0
            || text
                .condition
                .is_some_and(|c| !self.holds(c, &self.asks(&item)));
        self.s.named = Named::default();
        self.s.naming = false;
        self.s.moved = 0;
        self.s.exiled = 0;
        self.s.drew = 0;
        self.s.that = NONE;
        self.fresh();
        if off {
            self.finish(&item);
            return self.priority(self.s.active);
        }
        if text.counts {
            // Whether or not its source is still there (608.2h).
            match self.seen(&item, Tgt::Object(item.source, item.generation)) {
                Seen::Now(i) => self.s.at(i).resolved += 1,
                Seen::Was(Past::Slot(i)) => self.s.at(i).was.resolved += 1,
                Seen::Was(Past::Older(k)) => self.s.older[k as usize].1.resolved += 1,
                Seen::Gone => {}
            }
        }
        self.s.resolving = Some((item, 0));
        self.go_on();
    }

    fn fresh(&mut self) {
        self.s.stage = 0;
        self.s.asked = 0;
        self.s.chosen = 0;
        self.s.answer = 0;
        self.s.looked = 0;
    }

    /// Rules 608.2n, 702.34a: a spell leaves the stack.
    fn finish(&mut self, item: &Item) {
        if item.kind == Kind::Spell
            && self.s.obj(item.source).generation == item.generation
            && self.s.obj(item.source).zone == Zone::Stack
        {
            self.send(&[item.source], Zone::Graveyard);
        }
    }

    /// Goes on after a choice that something on its way to the battlefield
    /// needed.
    pub(crate) fn resume(&mut self) {
        if self.s.resolving.is_some() {
            self.go_on();
        } else {
            self.priority(self.s.receives);
        }
    }

    /// Follows the instructions of what is resolving, from where it is.
    pub(crate) fn go_on(&mut self) {
        while let Some((item, at)) = self.s.resolving {
            if self.over() || !self.arrive() {
                return;
            }
            let card = &self.table.cards[item.card as usize];
            if item.kind == Kind::Spell && card.is(ty::PERMANENT) {
                // Rules 608.3a, 608.3c.
                if self.s.stage == 0 && self.s.obj(item.source).zone == Zone::Stack {
                    self.s.stage = 1;
                    if card.enchants.is_some()
                        && let Tgt::Object(host, _) = item.targets[0]
                    {
                        self.s.at(item.source).host = host;
                    }
                    self.s.entering.push(item.source);
                    continue;
                }
                self.s.resolving = None;
                break;
            }
            let ops = &self.text(&item).ops;
            let Some(op) = ops.get(at as usize) else {
                self.s.resolving = None;
                self.s.naming = false;
                self.finish(&item);
                // Rule 605.3b: whoever activated it goes on.
                if item.kind == Kind::Activated && self.activated_of(&item).mana {
                    return self.priority(item.controller);
                }
                break;
            };
            self.s.had_len = 0;
            let n = match self.follow(&item, op) {
                Next => 1,
                Skip(n) => 1 + n,
                Wait => return,
            };
            // The end of the turn ends it too.
            let Some((_, at)) = &mut self.s.resolving else {
                return;
            };
            *at += n;
            self.fresh();
        }
        self.priority(self.s.active);
    }

    /// Asks player `p`, and comes back to the instruction.
    fn ask(&mut self, p: u8, what: Pending) -> Then {
        self.s.player = p;
        self.s.pending = what;
        Wait
    }

    fn pick(&mut self, p: u8, from: u128, min: u8, max: u8, op: &Op) -> Then {
        let n = from.count_ones() as u8;
        self.s.pick = Pick {
            from,
            min: min.min(n),
            max: max.min(n),
            taken: List::default(),
            why: For::Op(*op),
        };
        self.ask(p, Pending::Pick)
    }

    /// Which player does what doesn't say who.
    fn doer(&self, item: &Item) -> u8 {
        match self.s.that {
            NONE => item.controller,
            p => p,
        }
    }

    /// How much it is for player `p`, one of those `sel` names: where it
    /// speaks of "that player", of each of them.
    fn each_amount(&mut self, item: &Item, n: Num, p: u8) -> i32 {
        let that = self.s.that;
        if that == NONE {
            self.s.that = p;
        }
        let n = self.num(n, &self.asks(item));
        self.s.that = that;
        n
    }

    /// The first player `sel` names, the active one before the other.
    fn first(&self, item: &Item, sel: Sel) -> Option<u8> {
        let asks = self.asks(item);
        [self.s.active, 1 - self.s.active]
            .into_iter()
            .find(|p| self.names(sel, *p, &asks))
    }

    /// One instruction.
    fn follow(&mut self, item: &Item, op: &Op) -> Then {
        let you = item.controller;
        let players = [self.s.active, 1 - self.s.active];
        let asks = self.asks(item);
        let amount = |g: &Self, n: Num| g.num(n, &asks);
        let on = |g: &Self, sel: Sel| {
            let mut out = All::default();
            g.objects(sel, &asks, &mut out);
            out
        };
        let named = |g: &Self, sel: Sel, p: u8| g.names(sel, p, &asks);
        match *op {
            Op::If(c, n) => {
                if !self.holds(c, &asks) {
                    return Skip(n);
                }
            }
            Op::Skip(n) => return Skip(n),
            Op::May(n) if self.s.that == GONE => return Skip(n),
            Op::May(n) => {
                // Rule 608.2d: nor may they take counters that aren't there.
                let then = self.s.resolving.and_then(|(x, at)| {
                    let ops = &self.text(&x).ops;
                    ops.get(at as usize + 1)
                });
                if let Some(&Op::Uncounter(kind, k)) = then
                    && !matches!(
                        self.seen(item, self.who_is(One::This, &asks)),
                        Seen::Now(i) if self.counters(i, kind) >= k as i32
                    )
                {
                    return Skip(n);
                }
                if self.s.stage == 0 {
                    if self.cant_begin(item) {
                        return Skip(n);
                    }
                    return self.ask(self.doer(item), Pending::May);
                }
                if self.s.answer == 0 {
                    return Skip(n);
                }
            }
            Op::Pay(payer, price, n) => {
                let Some(p) = self.first(item, payer) else {
                    return Skip(n);
                };
                let price = &self.table.prices[price as usize];
                return self.may_pay(p, price, n, op);
            }
            Op::That(sel) => {
                // Nobody does what comes until the next of these.
                let nobody = if sel == Sel::Nothing { NONE } else { GONE };
                self.s.that = self.first(item, sel).unwrap_or(nobody);
            }
            Op::Name => {
                // Until it's done, what was named before is.
                self.s.next = Named {
                    excess: self.s.named.excess,
                    ..Named::default()
                };
                self.s.naming = true;
            }
            Op::Named => {
                self.s.named = Named {
                    players: self.s.named.players,
                    ..self.s.next
                };
                self.s.naming = false;
            }
            Op::Damage { from, to, n } => {
                let Some(d) = self.dealer(item, self.who_is(from, &asks)) else {
                    return Next;
                };
                // Rule 608.2h: what the ability is of or about, or what was
                // sacrificed for it, still deals it when it's gone.
                // So does what it has just destroyed or moved.
                let moved = self.s.moved >> d.slot & 1 != 0;
                if d.was.is_some()
                    && !moved
                    && !matches!(from, One::This | One::Triggering | One::Paid)
                {
                    return Next;
                }
                let at = on(self, to);
                let mut each = [0; OBJECTS];
                for (k, &i) in at.iter().enumerate() {
                    each[k] = self.num(
                        n,
                        &crate::look::Asks {
                            affected: i,
                            ..asks
                        },
                    );
                }
                for (k, &i) in at.iter().enumerate() {
                    self.damage(d, Ok(i), each[k], false);
                }
                for p in players {
                    if named(self, to, p) {
                        let n = match n {
                            // Rule 601.2d: as often as they were chosen.
                            Num::Listings => {
                                let times = |t: &&Tgt| **t == Tgt::Player(p);
                                item.chosen().iter().filter(times).count() as i32
                            }
                            n => amount(self, n),
                        };
                        self.damage(d, Err(p), n, false);
                    }
                }
                self.dealt_at_once();
                self.was_dealt();
            }
            Op::DamageEach(each) => {
                let Some(d) = self.dealer(item, self.who_is(One::This, &asks)) else {
                    return Next;
                };
                for (k, n) in each.into_iter().enumerate() {
                    match item.targets[k] {
                        Tgt::Player(p) => {
                            self.damage(d, Err(p), n, false);
                        }
                        t => {
                            if let Some(i) = self.found(item, t) {
                                self.damage(d, Ok(i), n, false);
                            }
                        }
                    }
                }
                self.dealt_at_once();
                self.was_dealt();
            }
            Op::Destroy(sel) => {
                let these = on(self, sel);
                self.destroy(&these);
            }
            Op::Exile(sel) => self.send(&on(self, sel), Zone::Exile),
            Op::ExileUntil(sel) => {
                // Rule 610.3a: not if it has left already.
                let source = Tgt::Object(item.source, item.generation);
                let there = |g: &Self| {
                    let i = g.s.found(source);
                    i.is_some_and(|i| g.s.obj(i).zone == Zone::Battlefield)
                };
                for &i in on(self, sel).iter() {
                    if there(self) {
                        self.send(&[i], Zone::Exile);
                        if self.s.obj(i).zone == Zone::Exile {
                            self.s.at(i).held = source;
                        }
                    }
                }
            }
            Op::ExileTop(sel, n) => {
                let n = amount(self, n);
                for p in players {
                    if named(self, sel, p) {
                        for _ in 0..n {
                            if let Some(&i) = self.s.library[p as usize].last() {
                                self.send(&[i], Zone::Exile);
                            }
                        }
                    }
                }
            }
            Op::ExileUntilValue(n) => {
                let n = amount(self, n);
                let mut so_far = 0;
                while so_far < n
                    && let Some(&i) = self.s.library[you as usize].last()
                {
                    so_far += self.mana_value(i);
                    self.send(&[i], Zone::Exile);
                }
            }
            Op::ExileUntilFound(f) => {
                while let Some(&i) = self.s.library[you as usize].last() {
                    let is = self.fits(f, i, &asks);
                    self.send(&[i], Zone::Exile);
                    if is {
                        break;
                    }
                }
            }
            Op::FlipCoins(n) => {
                let n = amount(self, n).max(0);
                let heads = (0..n).filter(|_| self.s.below(2) == 1).count();
                self.s.next.n += heads as i32;
                self.s.at_random = true;
            }
            Op::SkipTurns(sel, n) => {
                let n = amount(self, n).clamp(0, 99) as u8;
                for p in players {
                    if named(self, sel, p) {
                        self.s.skips[p as usize] += n;
                    }
                }
            }
            Op::ToHand(sel) => self.send(&on(self, sel), Zone::Hand),
            Op::ToGraveyard(sel) => self.send(&on(self, sel), Zone::Graveyard),
            Op::Counter(_) => {
                let t = match *op {
                    Op::Counter(Sel::Target(n)) => item.targets[n as usize],
                    _ => item.triggering,
                };
                self.counter(t);
            }
            Op::Tap(sel) | Op::Untap(sel) => {
                for &i in on(self, sel).iter() {
                    self.tap(i, matches!(op, Op::Tap(_)));
                }
            }
            Op::UntapLands(n) => {
                if self.s.stage == 0 {
                    let mut from = 0;
                    for &i in self.s.battlefield.iter() {
                        if self.s.obj(i).tapped && self.is_a(i, ty::LAND) {
                            from |= bit(i);
                        }
                    }
                    if from == 0 {
                        return Next;
                    }
                    return self.pick(you, from, 0, n, op);
                }
                for &i in slots(self.s.chosen).iter() {
                    self.tap(i, false);
                }
            }
            Op::Draw(sel, n) => {
                let n = amount(self, n);
                for p in players {
                    if named(self, sel, p) {
                        for _ in 0..n {
                            self.draw(p);
                        }
                    }
                }
            }
            Op::Discard(sel, n) => {
                for p in players {
                    if self.s.asked & (1 << p) != 0 || !named(self, sel, p) {
                        continue;
                    }
                    self.s.asked |= 1 << p;
                    let n = self.each_amount(item, n, p).clamp(0, 99) as u8;
                    if n == 0 {
                        continue;
                    }
                    if self.s.hand[p as usize].len() > n as usize {
                        let mut from = 0;
                        for i in self.s.hand[p as usize].iter() {
                            from |= bit(*i);
                        }
                        return self.pick(p, from, n, n, op);
                    }
                    for i in self.s.hand[p as usize].iter() {
                        self.s.chosen |= bit(*i);
                    }
                }
                self.discard_chosen(you);
            }
            Op::DiscardAny(sel) => {
                let Some(p) = self.first(item, sel) else {
                    return Next;
                };
                let hand = self.s.hand[p as usize];
                if self.s.stage == 0 && !hand.is_empty() {
                    let from = hand.iter().fold(0, |s, i| s | bit(*i));
                    return self.pick(p, from, 0, hand.len() as u8, op);
                }
                self.discard_chosen(you);
            }
            Op::DiscardAtRandom(sel, n) => {
                let n = amount(self, n).max(0) as usize;
                for p in players {
                    if !named(self, sel, p) {
                        continue;
                    }
                    let mut hand = self.s.hand[p as usize];
                    for _ in 0..n.min(hand.len()) {
                        let i = hand[self.s.below(hand.len())];
                        hand.remove(i);
                        self.s.chosen |= bit(i);
                        self.s.at_random = true;
                    }
                }
                self.discard_chosen(you);
            }
            Op::DiscardHand(sel) => {
                for p in players {
                    if named(self, sel, p) {
                        for i in self.s.hand[p as usize].iter() {
                            self.s.chosen |= bit(*i);
                        }
                    }
                }
                self.discard_chosen(you);
            }
            Op::Mill(sel, n) => {
                let n = amount(self, n).max(0) as usize;
                for p in players {
                    if named(self, sel, p) {
                        let mut these = All::default();
                        self.s.library[p as usize]
                            .iter()
                            .rev()
                            .take(n)
                            .for_each(|i| these.push(*i));
                        self.send(&these, Zone::Graveyard);
                    }
                }
            }
            Op::Gain(sel, n) => {
                let n = amount(self, n);
                for p in players {
                    if named(self, sel, p) {
                        self.gain(p, n);
                    }
                }
            }
            Op::Lose(sel, n) => {
                for p in players {
                    if named(self, sel, p) {
                        let n = self.each_amount(item, n, p);
                        self.lose(p, n);
                    }
                }
            }
            Op::Poison(sel, n) => {
                for p in players {
                    if named(self, sel, p) {
                        self.s.poison[p as usize] += n;
                        self.s.dirty = true;
                    }
                }
            }
            Op::Scry(n) | Op::Surveil(n) => {
                if self.s.stage == 0 {
                    let n = amount(self, n).max(0) as usize;
                    let n = n.min(self.s.library[you as usize].len()) as u8;
                    if n > 0 {
                        return self.ask(
                            you,
                            if matches!(op, Op::Scry(_)) {
                                Pending::Scry(0, n)
                            } else {
                                Pending::Surveil(0, n)
                            },
                        );
                    }
                }
                let these = slots(self.s.chosen);
                let any = amount(self, n) > 0;
                self.send(&these, Zone::Graveyard);
                // Rules 701.22d, 701.25d.
                if any {
                    let log = &mut self.s.log[you as usize];
                    if matches!(op, Op::Scry(_)) {
                        log.scries += 1;
                        self.fire(Event::Scries(you));
                    } else {
                        log.surveils += 1;
                        self.fire(Event::Surveils(you));
                    }
                }
            }
            Op::Pump(sel, p, t) => {
                let these = on(self, sel);
                let mut each = [(0, 0); OBJECTS];
                for (k, &i) in these.iter().enumerate() {
                    let asks = crate::look::Asks {
                        affected: i,
                        ..asks
                    };
                    each[k] = (self.change_by(p, &asks), self.change_by(t, &asks));
                }
                for (k, &i) in these.iter().enumerate() {
                    let o = self.s.at(i);
                    o.power += each[k].0;
                    o.toughness += each[k].1;
                }
                self.s.dirty = true;
            }
            Op::Change(sel, change, until) => {
                let mut set = 0;
                for &i in on(self, sel).iter() {
                    set |= bit(i);
                }
                self.last(Lasting {
                    on: set,
                    change,
                    controller: NONE,
                    until: match until {
                        End::YourTurn => End::TurnOf(you),
                        End::Cast => match item.paid {
                            Tgt::Object(i, g) => End::CastOf(i, g),
                            _ => End::Never,
                        },
                        until => until,
                    },
                    stamp: 0,
                    size: (0, 0),
                });
            }
            Op::Size(sel, p, t) => {
                let on = on(self, sel).iter().fold(0, |s, i| s | bit(*i));
                let side = |g: &Self, n| amount(g, n).clamp(-9999, 9999) as i16;
                self.last(Lasting {
                    on,
                    change: self.table.sizes,
                    controller: NONE,
                    until: End::Turn,
                    stamp: 0,
                    size: (side(self, p), side(self, t)),
                });
            }
            Op::Rules(sel, r) => {
                for &i in on(self, sel).iter() {
                    self.s.at(i).rules |= r;
                }
            }
            Op::MustBlockYours => self.s.must_block |= 1 << you,
            Op::NoMaxHand => self.s.no_max_hand |= 1 << you,
            Op::ItsCounters(sel) => {
                let Seen::Was(past) = self.seen(item, self.who_is(One::This, &asks)) else {
                    return Next;
                };
                let was = *self.past(past).1;
                for &i in on(self, sel).iter() {
                    for (kind, n) in [
                        (Counter::P1, was.counters),
                        (Counter::Stun, was.stun as i32),
                        (Counter::Own(was.own.0), was.own.1 as i32),
                    ] {
                        self.add_counters(i, kind, n, you);
                    }
                }
            }
            Op::Counters(sel, kind, n) => {
                let these = on(self, sel);
                let mut each = [0; OBJECTS];
                for (k, &i) in these.iter().enumerate() {
                    each[k] = self.num(
                        n,
                        &crate::look::Asks {
                            affected: i,
                            ..asks
                        },
                    );
                }
                for (k, &i) in these.iter().enumerate() {
                    self.add_counters(i, kind, each[k], you);
                }
            }
            Op::Uncounter(kind, n) => {
                if let Seen::Now(i) = self.seen(item, self.who_is(One::This, &asks)) {
                    self.uncounter(i, kind, n);
                }
            }
            Op::MoveCounters(sel, kind, n) => {
                if let Seen::Now(from) = self.seen(item, self.who_is(One::This, &asks))
                    && let Some(&to) = on(self, sel).first()
                    && [from, to].map(|i| self.s.obj(i).zone) == [Zone::Battlefield; 2]
                    && from != to
                {
                    let n = amount(self, n).min(self.counters(from, kind));
                    self.uncounter(from, kind, n.clamp(0, 255) as u8);
                    self.add_counters(to, kind, n, you);
                }
            }
            Op::Double(sel, every) => {
                for &i in on(self, sel).iter() {
                    let o = *self.s.obj(i);
                    self.add_counters(i, Counter::P1, o.counters, you);
                    if every {
                        self.add_counters(i, Counter::Own(o.own.0), o.own.1 as i32, you);
                        self.add_counters(i, Counter::Loyalty, o.loyalty as i32, you);
                        self.add_counters(i, Counter::Stun, o.stun as i32, you);
                    }
                }
            }
            Op::Tokens {
                card,
                n,
                of,
                tapped,
            } => {
                if self.s.stage == 0 {
                    self.s.stage = 1;
                    let n = amount(self, n);
                    for p in players {
                        if named(self, of, p) {
                            self.tokens(card, [0; 2], n, p, tapped);
                        }
                    }
                }
                if !self.arrive() {
                    return Wait;
                }
            }
            Op::TokenOn(card, to) => {
                if self.s.stage == 0 {
                    self.s.stage = 1;
                    // Rule 303.4i: it isn't made if it can't be on that.
                    for &to in on(self, to).iter() {
                        if self.s.obj(to).zone == Zone::Battlefield
                            && self.is_creature(to)
                            && self.rules(to) & rule::PROTECTED == 0
                        {
                            let before = self.s.entering.len();
                            self.tokens(card, [0; 2], 1, you, false);
                            for &i in &self.s.entering[before..] {
                                self.s.objects[i as usize].host = to;
                            }
                        }
                    }
                }
                if !self.arrive() {
                    return Wait;
                }
            }
            Op::Copies { of, n, except, by } => {
                if self.s.stage == 0 {
                    self.s.stage = 1;
                    let n = amount(self, n);
                    // One object as it last was; or all there are.
                    let one = match of {
                        Sel::Target(k) => item.targets[k as usize],
                        Sel::Triggering => item.triggering,
                        Sel::This => self.who_is(One::This, &asks),
                        _ => Tgt::None,
                    };
                    let mut all = on(self, of);
                    if let Tgt::Object(i, _) = one
                        && all.is_empty()
                        && self.seen(item, one) != Seen::Gone
                    {
                        all.push(i);
                    }
                    let Some(p) = self.first(item, by) else {
                        return Next;
                    };
                    for &i in all.iter() {
                        let o = *self.s.obj(i);
                        // Rule 707.2: what it was made as is copied too.
                        let mut made = o.except;
                        if except != 0 {
                            match made.iter().position(|x| *x == 0) {
                                Some(k) => made[k] = except,
                                None => self.s.full = true,
                            }
                        }
                        self.tokens(o.card, made, n, p, false);
                    }
                }
                if !self.arrive() {
                    return Wait;
                }
            }
            Op::Enter(sel, entry) => {
                if self.s.stage == 0 {
                    self.s.stage = 1;
                    let e = self.table.entries[entry as usize];
                    let own = e.own.map(|(k, n)| (k, amount(self, n)));
                    for &i in on(self, sel).iter() {
                        // Rule 304.4: only permanent cards.
                        if self.s.obj(i).zone != Zone::Battlefield
                            && self.s.is_permanent_card(self.table, i)
                        {
                            self.bring(
                                i,
                                if e.owner_controls {
                                    self.s.obj(i).owner
                                } else {
                                    you
                                },
                            );
                            let o = self.s.at(i);
                            o.tapped = e.tapped;
                            o.counters = e.p1 as i32;
                            o.own = own.map_or((0, 0), |(k, n)| (k, n.max(0) as u16));
                            o.enters_as = e.change.unwrap_or(0);
                        }
                    }
                }
                if !self.arrive() {
                    return Wait;
                }
            }
            Op::MayPlay {
                what,
                choose,
                until,
                cast_only,
                any_mana,
                exiled,
                owners,
            } => {
                let mut these = on(self, what);
                if choose {
                    if self.s.stage == 0 {
                        let set = these.iter().fold(0, |s, i| s | bit(*i));
                        if set == 0 {
                            return Next;
                        }
                        return self.pick(you, set, 1, 1, op);
                    }
                    these = slots(self.s.chosen);
                }
                for &i in these.iter() {
                    let who = if owners { self.s.obj(i).owner } else { you };
                    let through = match until {
                        Until::EndOfTurn => self.s.turn,
                        // Turns alternate.
                        Until::EndOfYourNextTurn if self.s.active == who => self.s.turn + 2,
                        Until::EndOfYourNextTurn => self.s.turn + 1,
                        Until::There => u16::MAX,
                    };
                    let o = self.s.at(i);
                    if o.zone == Zone::Graveyard {
                        self.s.undead[o.owner as usize] += (o.may_play == NONE && !o.flashback)
                            as u8
                            * !self.table.cards[o.card as usize].works_in_graveyard() as u8;
                    }
                    let o = self.s.at(i);
                    o.may_play = who;
                    o.through = through;
                    o.cast_only = cast_only;
                    self.s.any_mana = self.s.any_mana & !bit(i) | (any_mana as u128) << i;
                    self.s.exiled_after = self.s.exiled_after & !bit(i) | (exiled as u128) << i;
                }
            }
            Op::Flashback(sel) => {
                for &i in on(self, sel).iter() {
                    let o = *self.s.obj(i);
                    if o.zone == Zone::Graveyard {
                        self.s.undead[o.owner as usize] += (o.may_play == NONE && !o.flashback)
                            as u8
                            * !self.table.cards[o.card as usize].works_in_graveyard() as u8;
                        self.s.at(i).flashback = true;
                    }
                }
            }
            Op::Choose {
                from,
                what,
                min,
                max,
                to,
                rest,
            } => {
                if self.s.stage == 0 {
                    let mut looked = All::default();
                    match from {
                        From::Top(n) => {
                            let n = amount(self, n).max(0) as usize;
                            let library = &self.s.library[you as usize];
                            library.iter().rev().take(n).for_each(|i| looked.push(*i));
                        }
                        From::Graveyard => {
                            let g = &self.s.graveyard[you as usize];
                            g.iter().for_each(|i| looked.push(*i));
                        }
                        From::Named => {
                            for &i in on(self, Sel::Named).iter() {
                                looked.push(i);
                            }
                        }
                        From::Hand => {
                            let hand = &self.s.hand[you as usize];
                            hand.iter().for_each(|i| looked.push(*i));
                        }
                        From::HandOf(n) => {
                            if let Tgt::Player(p) = item.targets[n as usize] {
                                self.s.hand[p as usize].iter().for_each(|i| looked.push(*i));
                            }
                        }
                    }
                    let mut can = 0;
                    for &i in looked.iter() {
                        self.s.looked |= bit(i);
                        // Rule 303.4g: an Aura with nothing to enchant stays.
                        let stays = matches!(to, Place::Battlefield | Place::BattlefieldTapped)
                            && self.s.card(self.table, i).enchants.is_some()
                            && !(self.s.battlefield.iter()).any(|x| self.may_enchant(i, *x, you));
                        if !stays && self.fits(what, i, &asks) {
                            can |= bit(i);
                        }
                    }
                    let many = |n: u8| if n == AS_X { item.x } else { n };
                    if max == AS_X && can.count_ones() <= item.x as u32 {
                        self.s.chosen = can;
                    } else if can != 0 && many(max) > 0 {
                        return self.pick(you, can, many(min), many(max), op);
                    }
                }
                if self.s.stage < 2 {
                    self.s.stage = 2;
                    // In the order they lie.
                    let left = self.s.looked & !self.s.chosen;
                    self.place(self.s.chosen, to, item);
                    self.leave(left, rest, you);
                }
                if !self.arrive() {
                    return Wait;
                }
            }
            Op::Search {
                what,
                max,
                must,
                to,
                ..
            } => {
                let p = self.doer(item);
                if self.s.stage == 0 {
                    let max = amount(self, max).clamp(0, 99) as u8;
                    let asks = crate::look::Asks { you: p, ..asks };
                    let mut can = 0;
                    for &i in self.s.library[p as usize].iter() {
                        if self.fits(what, i, &asks) {
                            can |= bit(i);
                        }
                    }
                    if can != 0 && max > 0 {
                        return self.pick(p, can, if must { max } else { 0 }, max, op);
                    }
                }
                if self.s.stage < 2 {
                    self.s.stage = 2;
                    if to == Place::Top {
                        // Rule 701.24d.
                        self.s.shuffle(p);
                        for &i in slots(self.s.chosen).iter() {
                            self.s.library[p as usize].remove(i);
                            self.s.library[p as usize].push(i);
                            self.s.known[p as usize] |= bit(i);
                        }
                    } else {
                        for &i in slots(self.s.chosen).iter() {
                            self.s.at(i).under = p;
                        }
                        self.place(self.s.chosen, to, item);
                    }
                }
                if !self.arrive() {
                    return Wait;
                }
                if to != Place::Top {
                    self.s.shuffle(p);
                }
            }
            Op::RevealUntil { of, what, to, rest } => {
                for p in players {
                    if !named(self, of, p) {
                        continue;
                    }
                    let mut others = 0;
                    let mut hit = 0;
                    for &i in self.s.library[p as usize].iter().rev() {
                        if self.fits(what, i, &asks) {
                            hit = bit(i);
                            break;
                        }
                        others |= bit(i);
                    }
                    if to == Place::Graveyard && rest == Rest::Graveyard {
                        others |= hit;
                    } else {
                        // Under the control of who revealed it.
                        let that = std::mem::replace(&mut self.s.that, p);
                        self.place(hit, to, item);
                        self.s.that = that;
                    }
                    self.leave(others, rest, p);
                }
            }
            Op::Piles(n) => {
                if self.s.stage == 0 {
                    let mut from = 0;
                    let library = &self.s.library[you as usize];
                    for &i in library.iter().rev().take(n as usize) {
                        from |= bit(i);
                    }
                    self.s.looked = from;
                    if from != 0 {
                        return self.pick(you, from, 0, n, op);
                    }
                } else if self.s.stage == 1 {
                    return self.ask(1 - you, Pending::Pile);
                }
                let down = self.s.chosen;
                let up = self.s.looked & !down;
                let (hand, grave) = if self.s.answer == 1 {
                    (down, up)
                } else {
                    (up, down)
                };
                self.send(&self.down(hand), Zone::Hand);
                self.send(&self.down(grave), Zone::Graveyard);
            }
            Op::Attach(to) => {
                if let Seen::Now(i) = self.seen(item, self.who_is(One::This, &asks))
                    && let Seen::Now(to) = self.seen(item, self.who_is(to, &asks))
                    && self.s.obj(i).zone == Zone::Battlefield
                    && !self.is_creature(i)
                    // Rules 701.3a, 303.4.
                    && if self.s.card(self.table, i).enchants.is_some() {
                        self.may_enchant(i, to, self.s.obj(i).controller)
                    } else {
                        self.is_creature(to)
                    }
                    && self.rules(to) & rule::PROTECTED == 0
                {
                    self.attach(i, to);
                }
            }
            Op::Fight(a, b) => {
                // Rule 701.14b.
                if let Seen::Now(a) = self.seen(item, self.who_is(a, &asks))
                    && let Seen::Now(b) = self.seen(item, self.who_is(b, &asks))
                    && [a, b]
                        .iter()
                        .all(|i| self.s.obj(*i).zone == Zone::Battlefield && self.is_creature(*i))
                {
                    let (da, db) = (self.dealer_now(a), self.dealer_now(b));
                    let (na, nb) = (self.size(a).0, self.size(b).0);
                    // In the main engine's order, for what triggers on it.
                    self.damage(db, Ok(a), nb, false);
                    self.damage(da, Ok(b), na, false);
                    self.dealt_at_once();
                    self.was_dealt();
                }
            }
            Op::Sacrifice(sel, f, n) => {
                for p in players {
                    if self.s.asked & (1 << p) != 0 || !named(self, sel, p) {
                        continue;
                    }
                    self.s.asked |= 1 << p;
                    let n = self.each_amount(item, n, p).clamp(0, 99) as u8;
                    if n == 0 {
                        continue;
                    }
                    let from = self.of_theirs(p, f);
                    if from.count_ones() > n as u32 {
                        return self.pick(p, from, n, n, op);
                    }
                    self.s.chosen |= from;
                }
                // The active player's first.
                let all = slots(self.s.chosen);
                let mut these = All::default();
                for p in players {
                    let bf = self.s.battlefield;
                    for &i in bf.iter() {
                        if all.contains(&i) && self.s.obj(i).controller == p {
                            these.push(i);
                        }
                    }
                }
                self.sacrifice(&these);
            }
            Op::SacrificeThese(sel) => {
                let mut these = All::default();
                for &i in on(self, sel).iter() {
                    // Rule 701.21a.
                    if self.s.obj(i).zone == Zone::Battlefield && self.s.obj(i).controller == you {
                        these.push(i);
                    }
                }
                self.sacrifice(&these);
            }
            Op::Pick(what, n, up_to) => {
                if self.s.stage == 0 {
                    let mut from = 0;
                    self.each(what, &asks, |i| from |= bit(i));
                    let n = amount(self, n).clamp(0, 99) as u8;
                    if n > 0 && from != 0 && (up_to || from.count_ones() > n as u32) {
                        return self.pick(you, from, if up_to { 0 } else { n }, n, op);
                    }
                    if n > 0 {
                        self.s.chosen = from;
                    }
                }
                self.chose(self.s.chosen);
            }
            Op::PickBy(who, what, n) => {
                if self.s.stage == 0 {
                    let mut from = 0;
                    self.each(what, &asks, |i| from |= bit(i));
                    let n = amount(self, n).clamp(0, 99) as u8;
                    if from.count_ones() > n as u32
                        && let Some(p) = self.first(item, who)
                    {
                        return self.pick(p, from, n, n, op);
                    }
                    self.s.chosen = from;
                }
                self.chose(self.s.chosen);
            }
            Op::Prepare(sel) | Op::Unprepare(sel) => {
                for &i in on(self, sel).iter() {
                    if matches!(op, Op::Prepare(_)) {
                        self.s.prepare(self.table, i);
                    } else {
                        self.s.unprepare(i);
                    }
                }
            }
            Op::KeepOneOfEach => {
                let p = self.s.that;
                const EACH: [u8; 5] = [
                    ty::ARTIFACT,
                    ty::CREATURE,
                    ty::ENCHANTMENT,
                    ty::LAND,
                    ty::PLANESWALKER,
                ];
                while (self.s.stage as usize) < EACH.len() {
                    let t = EACH[self.s.stage as usize];
                    let mut from = 0;
                    for &i in self.s.battlefield.iter() {
                        if self.s.obj(i).controller == p && self.is_a(i, t) {
                            from |= bit(i);
                        }
                    }
                    if from.count_ones() > 1 {
                        return self.pick(p, from, 1, 1, op);
                    }
                    self.s.chosen |= from;
                    self.s.stage += 1;
                }
                let mut these = All::default();
                for &i in self.s.battlefield.iter() {
                    if self.s.obj(i).controller == p && self.s.chosen & bit(i) == 0 {
                        these.push(i);
                    }
                }
                self.sacrifice(&these);
            }
            Op::Shuffle(sel) => {
                let these = on(self, sel);
                let mut owners = [false; 2];
                for &i in these.iter() {
                    owners[self.s.obj(i).owner as usize] = true;
                }
                self.send(&these, Zone::Library);
                // Rules 701.24c-d.
                if owners == [false; 2] {
                    let p = match sel {
                        Sel::Target(n) => match item.targets[n as usize] {
                            Tgt::Object(i, _) => self.s.obj(i).owner,
                            _ => you,
                        },
                        Sel::This => self.s.obj(item.source).owner,
                        _ => you,
                    };
                    owners[p as usize] = true;
                }
                (0..2)
                    .filter(|p| owners[*p as usize])
                    .for_each(|p| self.s.shuffle(p));
            }
            Op::PutOnTop(sel) => self.send(&on(self, sel), Zone::Library),
            Op::PutOnTopInOrder(sel) => {
                let these = on(self, sel);
                if self.s.stage == 0 && these.len() > 1 {
                    let from = these.iter().fold(0, |s, i| s | bit(*i));
                    let n = these.len() as u8;
                    return self.pick(you, from, n, n, op);
                }
                // The first one ends on top.
                let mut order = these;
                if self.s.stage > 0 {
                    order.clear();
                    (self.s.pick.taken.iter()).for_each(|i| order.push(*i));
                }
                for &i in order.iter().rev() {
                    self.send(&[i], Zone::Library);
                }
            }
            Op::TopToBottom(n) => {
                let n = amount(self, n).max(0) as usize;
                let library = &mut self.s.library[you as usize];
                for _ in 0..n.min(library.len()) {
                    let i = library.pop().unwrap();
                    library.insert_first(i);
                }
            }
            Op::Unpreventable => self.s.unpreventable = true,
            Op::SetX(n) => {
                let n = amount(self, n).clamp(0, 255) as u8;
                if let Some((item, _)) = &mut self.s.resolving {
                    item.x = n;
                }
            }
            Op::PutOnBottomAtRandom(sel) => {
                let mut these = on(self, sel);
                for k in (1..these.len()).rev() {
                    let j = self.s.below(k + 1);
                    these.swap(k, j);
                }
                for &i in these.iter() {
                    let (owner, token) = (self.s.obj(i).owner as usize, self.s.obj(i).token);
                    self.send(&[i], Zone::Library);
                    if !token {
                        self.s.library[owner].remove(i);
                        self.s.library[owner].insert_first(i);
                        self.s.shuffled[owner] = true;
                        // In a random order.
                        self.s.known.iter_mut().for_each(|k| *k &= !bit(i));
                    }
                }
            }
            Op::PutOnBottom(sel) => {
                for &i in on(self, sel).iter() {
                    let (owner, token) = (self.s.obj(i).owner as usize, self.s.obj(i).token);
                    self.send(&[i], Zone::Library);
                    if !token {
                        self.s.library[owner].remove(i);
                        self.s.library[owner].insert_first(i);
                    }
                }
            }
            Op::AnotherLand => self.s.more_lands[you as usize] += 1,
            Op::LoyaltyAnyTime(f) => {
                let talks = &mut self.s.talks[you as usize];
                // One such permission at a time.
                self.s.full |= talks.is_some_and(|x| x != f);
                *talks = Some(f);
            }
            Op::NextUncounterable => self.s.sure[you as usize] = true,
            Op::EachMay(sel) => {
                if self.s.stage == 0 {
                    self.s.agreed = 0;
                } else if self.s.answer == 1 {
                    self.s.agreed |= 1 << self.s.player;
                }
                for p in players {
                    if self.s.asked & (1 << p) == 0 && named(self, sel, p) {
                        self.s.asked |= 1 << p;
                        return self.ask(p, Pending::May);
                    }
                }
            }
            Op::Branch(n, skips) => {
                if self.s.stage == 0 {
                    return self.ask(you, Pending::Branch(n));
                }
                return Skip(skips[self.s.answer as usize] as u16);
            }
            Op::ChooseType => {
                if self.s.obj(item.source).chosen == UNCHOSEN {
                    return self.ask(you, Pending::EnterChoice(item.source));
                }
            }
            Op::ChooseLandName => {
                let i = item.source;
                let there = self.s.target(i) == Tgt::Object(i, item.generation);
                if there && self.s.stage == 0 {
                    self.s.stage = 1;
                    return self.ask(you, Pending::EnterChoice(i));
                }
            }
            Op::UncounterAny(one, n) => {
                let Seen::Now(i) = self.seen(item, self.who_is(one, &asks)) else {
                    return Next;
                };
                if self.s.stage == 0 {
                    let most = self.how_many_counters(i).min(n as i32) as u8;
                    if most == 0 {
                        return Next;
                    }
                    let then = self.pick(you, bit(i), 0, 1, op);
                    self.s.pick.max = most;
                    return then;
                }
                for _ in 0..self.s.pick.taken.len() {
                    if let Some((kind, _)) = self.any_counters(i).iter().find(|k| k.1 > 0) {
                        self.uncounter(i, *kind, 1);
                    }
                }
            }
            Op::TopOrBottom(sel) => {
                if let Some(&i) = on(self, sel).first() {
                    if self.s.stage == 0 {
                        return self.ask(self.s.obj(i).owner, Pending::Top(i));
                    }
                    let (owner, token) = (self.s.obj(i).owner as usize, self.s.obj(i).token);
                    self.send(&[i], Zone::Library);
                    let alone = self.s.library[owner].len() == !token as usize;
                    self.s.next.on_top = self.s.answer == 1 || alone;
                    if self.s.answer == 0 && !token {
                        self.s.library[owner].remove(i);
                        self.s.library[owner].insert_first(i);
                    }
                }
            }
            Op::Control(sel, to, short) => {
                let Some(p) = self.first(item, to) else {
                    return Next;
                };
                let mut set = 0;
                for &i in on(self, sel).iter() {
                    if self.s.obj(i).zone == Zone::Battlefield {
                        set |= bit(i);
                    }
                }
                self.last(Lasting {
                    on: set,
                    change: 0,
                    controller: p,
                    until: if short { End::Turn } else { End::Never },
                    stamp: 0,
                    size: (0, 0),
                });
                self.s.swayed = true;
                self.settle_control();
            }
            Op::Emblem(card) => {
                if let Some(i) = self.s.new_object(card, you) {
                    self.s.put(self.table, i, Zone::Command);
                }
            }
            Op::Paradigm(k, card) => {
                self.finish_paradigm(item, k, card);
            }
            Op::Delay(text, _)
            | Op::DelayToMain(text)
            | Op::Watch(text)
            | Op::Reflexive(text, _) => {
                let mut later = *item;
                later.kind = Kind::Triggered;
                later.text = text;
                later.chosen = 0;
                if item.kind == Kind::Spell && matches!(op, Op::Reflexive(..)) {
                    // The card, once the spell has resolved.
                    later.generation = later.generation.wrapping_add(1);
                }
                // What it speaks of is what's there now (603.7c).
                for t in &mut later.targets {
                    if let Some(i) = self.found(item, *t) {
                        *t = self.s.target(i);
                    }
                }
                // Of one that has left the battlefield it may ask what it was.
                later.looks_back = false;
                if let Some(i) = self.found(item, later.triggering) {
                    let now = self.s.target(i);
                    later.looks_back = later.triggering != now
                        && later.triggering == Tgt::Object(i, self.s.obj(i).was.generation);
                    if !later.looks_back {
                        later.triggering = now;
                    }
                }
                if let Op::Delay(_, Some(about)) | Op::Reflexive(_, Some(about)) = op {
                    later.triggering = self.who_is(*about, &asks);
                    if let Tgt::Object(i, _) = later.triggering
                        && self.s.obj(i).zone == Zone::Exile
                    {
                        later.triggering = self.s.target(i);
                    }
                    later.looks_back = false;
                }
                match op {
                    Op::Delay(..) => {
                        if !self.s.delayed.push(later) {
                            self.s.full = true;
                        }
                    }
                    Op::DelayToMain(_) => {
                        if !self.s.mains.push(later) {
                            self.s.full = true;
                        }
                    }
                    Op::Watch(_) => {
                        if !self.s.watching.push(later) {
                            self.s.full = true;
                        }
                    }
                    _ => {
                        later.targets = [Tgt::None; TARGETS];
                        self.queue(later);
                    }
                }
            }
            Op::CopySpell(_) | Op::CopyTarget(..) => {
                let (n, of, same) = match *op {
                    Op::CopySpell(n) => (amount(self, n), item.triggering, false),
                    Op::CopyTarget(k, same) => (1, item.targets[k as usize], same),
                    _ => return Next,
                };
                if let (Tgt::Ability(id), 0) = (of, self.s.stage) {
                    let Some(x) = self.s.stack.iter().find(|x| x.id == id).copied() else {
                        return Next;
                    };
                    self.s.id += 1;
                    let copy = Item {
                        controller: you,
                        id: self.s.id,
                        ..x
                    };
                    if !self.s.stack.push(copy) {
                        self.s.full = true;
                        return Next;
                    }
                    let first = copy.chosen().iter().position(|t| *t != Tgt::None);
                    if let Some(n) = first {
                        let at = self.s.stack.len - 1;
                        return self.ask(you, Pending::Retarget(at, n as u8));
                    }
                    return Next;
                }
                let Tgt::Object(i, g) = of else {
                    return Next;
                };
                if self.rules(i) & rule::CANT_BE_COPIED != 0 {
                    return Next;
                }
                let on_it = |x: &&Item| x.kind == Kind::Spell && x.source == i && x.generation == g;
                let Some(spell) = self
                    .s
                    .stack
                    .iter()
                    .chain([&self.s.countered])
                    .find(on_it)
                    .copied()
                else {
                    return Next;
                };
                while (self.s.stage as i32) < n {
                    let Some(copy) = self.s.new_object(spell.card, you) else {
                        return Next;
                    };
                    self.s.put(self.table, copy, Zone::Stack);
                    if self.s.naming {
                        self.s.next.objects |= bit(copy);
                        self.s.next.n += 1;
                    }
                    let except = self.s.obj(i).except;
                    let o = self.s.at(copy);
                    o.except = except;
                    o.kicked = spell.kicked;
                    o.x = spell.x;
                    self.s.paid[copy as usize].x = spell.x;
                    self.s.id += 1;
                    let item = Item {
                        source: copy,
                        generation: self.s.obj(copy).generation,
                        controller: you,
                        id: self.s.id,
                        flashback: false,
                        ..spell
                    };
                    if !self.s.stack.push(item) {
                        self.s.full = true;
                        return Next;
                    }
                    let first = item.chosen().iter().position(|t| *t != Tgt::None);
                    if let (Some(n), false) = (first, same) {
                        let at = self.s.stack.len - 1;
                        return self.ask(you, Pending::Retarget(at, n as u8));
                    }
                    for t in item.chosen() {
                        if let Some(i) = self.s.found(*t) {
                            let by = self.s.target(copy);
                            self.fire_at(crate::events::Event::Targeted(i, by, you), i);
                        }
                    }
                    self.s.stage += 1;
                }
            }
            Op::CastNamed
            | Op::CastCopies(_)
            | Op::CastIt
            | Op::CastCopyOf
            | Op::CastOne(_)
            | Op::CastFor(_)
            | Op::CastTarget(..) => {
                // Until they say that's all.
                if let Op::CastCopyOf = op {
                    self.copy_without_card(item, you);
                }
                if self.s.stage == 0 {
                    let mut any = vec![];
                    self.s.pending = Pending::CastFree;
                    self.list_free(you, &mut any);
                    if !any.is_empty() {
                        return self.ask(you, Pending::CastFree);
                    }
                }
                if let Op::CastCopyOf = op {
                    self.drop_copy();
                }
                if let Op::CastIt = op {
                    // What it became is what was cast, if it was.
                    let cast = slots(self.s.named.objects)
                        .iter()
                        .any(|i| self.s.obj(*i).zone == Zone::Stack);
                    self.s.next = Named {
                        n: cast as i32,
                        excess: self.s.next.excess,
                        ..Named::default()
                    };
                }
            }
            Op::Retarget(n) => {
                if self.s.stage == 0 {
                    let t = item.targets[n as usize];
                    let at = self.s.stack.iter().position(|x| match t {
                        Tgt::Ability(id) => x.id == id && x.kind != Kind::Spell,
                        Tgt::Object(i, g) => {
                            x.kind == Kind::Spell && x.source == i && x.generation == g
                        }
                        _ => false,
                    });
                    if let Some(at) = at {
                        let x = &self.s.stack[at];
                        let n = x.chosen().iter().position(|t| *t != Tgt::None);
                        if let Some(n) = n {
                            // Rule 115.7a: only to another legal target.
                            let mut out = vec![];
                            self.list_retarget(at as u8, n as u8, &mut out);
                            if !out.is_empty() {
                                return self.ask(you, Pending::Retarget(at as u8, n as u8));
                            }
                        }
                    }
                }
            }
            Op::Mana(each, lasts) => {
                for (c, n) in each.into_iter().enumerate() {
                    self.s.pool[you as usize][c] += n;
                    if lasts {
                        self.s.lasting_pool[you as usize][c] += n;
                    }
                }
            }
            Op::ManaAny => {
                if self.s.stage == 0 {
                    return self.ask(you, Pending::Branch(5));
                }
                self.s.pool[you as usize][self.s.answer as usize] += 1;
            }
            Op::ManaOf(color, n) => {
                let n = amount(self, n).max(0);
                self.s.full |= n > MOST_X as i32;
                self.s.pool[you as usize][color as usize] += n.min(MOST_X as i32) as u8;
            }
            Op::ManaFor(each, f) | Op::TapsForMore(f, each) => {
                let kept = match op {
                    Op::ManaFor(..) => &mut self.s.kept[you as usize],
                    _ => &mut self.s.more[you as usize],
                };
                // One kind of them at a time.
                self.s.full |= kept.1 != [0; 6] && kept.0 != f;
                kept.0 = f;
                for (c, n) in each.into_iter().enumerate() {
                    kept.1[c] += n;
                }
            }
            Op::Proliferate(n) => {
                let n = amount(self, n).clamp(0, 99) as u8;
                if self.s.stage > 0 {
                    self.proliferate(you, self.s.chosen);
                    self.s.chosen = 0;
                }
                while self.s.stage < n {
                    let mut from = 0;
                    for &i in self.s.battlefield.iter() {
                        if self.how_many_counters(i) > 0 {
                            from |= bit(i);
                        }
                    }
                    if from != 0 {
                        return self.pick(you, from, 0, from.count_ones() as u8, op);
                    }
                    self.proliferate(you, 0);
                    self.s.stage += 1;
                }
            }
            Op::BecomeCopy(sel) => {
                if let Some(&of) = on(self, sel).first()
                    && let Seen::Now(i) = self.seen(item, self.who_is(One::This, &asks))
                    && self.s.obj(i).zone == Zone::Battlefield
                {
                    let of = *self.s.obj(of);
                    self.s.become_copy(self.table, i, of.card, of.except);
                }
            }
            Op::NoLegendRule => self.s.no_legends |= 1 << you,
            Op::AnotherCombat => self.s.more_combats += 1,
            Op::EndTurn => {
                self.end_the_turn();
                return Next;
            }
            Op::Win(sel) => {
                if let Some(p) = self.first(item, sel)
                    && !self.cant_lose(1 - p)
                {
                    self.end(p);
                }
            }
            Op::LoseGame(sel) => {
                if let Some(p) = self.first(item, sel)
                    && !self.cant_lose(p)
                {
                    self.end(1 - p);
                }
            }
        }
        Next
    }

    /// These are what the instruction chose.
    fn chose(&mut self, these: u128) {
        self.s.next.objects = these;
        self.s.next.n = these.count_ones() as i32;
        self.s.next.chosen = true;
    }

    /// Rule 702.192a: the spell is exiled, and the first time there's an
    /// ability about it from then on.
    fn finish_paradigm(&mut self, item: &Item, k: u8, card: u16) {
        let i = item.source;
        if self.s.target(i) != Tgt::Object(i, item.generation) {
            return;
        }
        let spell = self.s.obj(i).card;
        self.send(&[i], Zone::Exile);
        let resolved = &mut self.s.paradigms[item.controller as usize];
        let first = *resolved >> k & 1 == 0;
        *resolved |= 1 << k;
        if first && let Some(effect) = self.s.new_object(card, item.controller) {
            self.s.put(self.table, effect, Zone::Command);
            self.s.at(effect).chosen = spell;
            if self.s.obj(i).zone == Zone::Exile {
                self.s.at(effect).held = self.s.target(i);
            }
        }
    }

    /// The copy that an ability of paradigm makes where the card it's about
    /// isn't in exile: that spell was a copy itself, or the card has left. It's
    /// copied as it last existed (608.2h). `State::chosen` has the ability's
    /// source once this was done.
    fn copy_without_card(&mut self, item: &Item, you: u8) {
        let there = |i: u8| self.s.obj(i).zone == Zone::Exile;
        let done = self.s.chosen & bit(item.source) != 0;
        if done || self.s.found(item.held).is_some_and(there) {
            return;
        }
        self.s.chosen |= bit(item.source);
        let spell = self.s.obj(item.source).chosen;
        if let Some(copy) = self.s.new_object(spell, you) {
            self.s.at(copy).zone = Zone::Exile;
            let held = self.s.target(copy);
            if let Some((item, _)) = &mut self.s.resolving {
                item.held = held;
            }
        }
    }

    /// Rule 704.5e: such a copy that wasn't cast is gone.
    fn drop_copy(&mut self) {
        let Some((item, _)) = self.s.resolving else {
            return;
        };
        if let Some(i) = self.s.found(item.held)
            && self.s.obj(i).token
            && self.s.obj(i).zone == Zone::Exile
        {
            self.s.at(i).zone = Zone::Nowhere;
        }
    }

    /// Rule 701.34a, once.
    fn proliferate(&mut self, p: u8, these: u128) {
        for &i in slots(these).iter() {
            for (kind, n) in self.any_counters(i) {
                if n > 0 {
                    self.add_counters(i, kind, 1, p);
                }
            }
        }
        let poison = &mut self.s.poison[1 - p as usize];
        if *poison > 0 {
            *poison += 1;
            self.s.dirty = true;
        }
    }

    pub(crate) fn end(&mut self, winner: u8) {
        self.s.winner = winner;
        self.s.pending = Pending::Over;
    }

    fn may_pay(&mut self, p: u8, price: &'a Price, n: u16, op: &Op) -> Then {
        match self.s.stage {
            0 => return self.ask(p, Pending::Pay),
            1 if self.s.answer == 0 => return Skip(n),
            1 => {
                if let Some(f) = price.sacrifice {
                    let from = self.of_theirs(p, f);
                    return self.pick(p, from, price.sacrifices, price.sacrifices, op);
                }
                if price.discard > 0 {
                    let mut from = 0;
                    for i in self.s.hand[p as usize].iter() {
                        from |= bit(*i);
                    }
                    return self.pick(p, from, price.discard, price.discard, op);
                }
            }
            _ => {}
        }
        let x = if price.mana.x > 0 {
            self.s.answer as u8 - 1
        } else {
            0
        };
        self.pay(p, &price.mana.with_x(x), Spent::Other, Busy::default());
        if price.life > 0 {
            self.lose(p, price.life as i32);
        }
        if let Some((item, _)) = &mut self.s.resolving
            && price.mana.x > 0
        {
            item.x = x;
        }
        let these = slots(self.s.chosen);
        if price.sacrifice.is_some() {
            self.sacrifice(&these);
        }
        if price.discard > 0 {
            self.discard(p, &these, p);
        }
        if !these.is_empty() {
            self.s.named = Named {
                objects: self.s.chosen,
                n: these.len() as i32,
                players: self.s.named.players,
                ..Named::default()
            };
        }
        Next
    }

    /// Puts `i` among what enters next, under `p`'s control.
    pub(crate) fn bring(&mut self, i: u8, p: u8) {
        let o = self.s.at(i);
        o.under = p;
        o.host = NONE;
        // Whatever it had where it was stays there (400.7).
        o.counters = 0;
        o.own = (0, 0);
        self.s.entering.push(i);
    }

    fn tokens(&mut self, card: u16, except: [u16; 2], n: i32, p: u8, tapped: bool) {
        let twice = self
            .mods()
            .filter(|(src, m)| **m == Mod::DoubleTokens && self.s.obj(*src).controller == p)
            .count();
        let add = |x: u16| self.table.changes[x as usize].add_types;
        let types =
            except.map(add).iter().fold(0, |a, b| a | b) | self.table.cards[card as usize].types;
        let instead = self.mods().find_map(|(src, m)| match m {
            Mod::TokensInstead(of, card) if types & of != 0 && self.s.obj(src).controller == p => {
                Some(*card)
            }
            _ => None,
        });
        let (card, except) = instead.map_or((card, except), |card| (card, [0; 2]));
        for _ in 0..n.max(0) << twice {
            let Some(i) = self.s.new_object(card, p) else {
                return;
            };
            let o = self.s.at(i);
            o.except = except;
            o.tapped = tapped;
            self.s.entering.push(i);
        }
    }

    /// The cards of a set in the order they lie in the library, the top one
    /// first.
    fn down(&self, set: u128) -> All {
        let mut out = All::default();
        for l in &self.s.library {
            for &i in l.iter().rev() {
                if set & bit(i) != 0 {
                    out.push(i);
                }
            }
        }
        out
    }

    /// Those in each player's hand, and the others.
    fn held_and_not(&self, these: &[u8]) -> ([All; 2], All) {
        let (mut held, mut others) = ([All::default(); 2], All::default());
        for &i in these {
            let o = self.s.obj(i);
            if o.zone == Zone::Hand {
                held[o.owner as usize].push(i);
            } else {
                others.push(i);
            }
        }
        (held, others)
    }

    fn place(&mut self, set: u128, to: Place, item: &Item) {
        let mut these = self.down(set);
        for &i in slots(set).iter() {
            if !these.contains(&i) {
                these.push(i);
            }
        }
        match to {
            Place::Hand => self.send(&these, Zone::Hand),
            Place::Graveyard => {
                let (held, others) = self.held_and_not(&these);
                for p in 0..2 {
                    self.discard(p, &held[p as usize], item.controller);
                }
                self.send(&others, Zone::Graveyard);
            }
            Place::Exile => self.send(&these, Zone::Exile),
            Place::There => self.chose(set),
            Place::Top => {
                for &i in these.iter() {
                    if self.s.obj(i).zone != Zone::Library {
                        self.send(&[i], Zone::Library);
                        continue;
                    }
                    let owner = self.s.obj(i).owner as usize;
                    self.s.library[owner].remove(i);
                    self.s.library[owner].push(i);
                }
            }
            Place::Battlefield | Place::BattlefieldTapped => {
                for &i in these.iter() {
                    let p = match self.s.that {
                        NONE => item.controller,
                        p => p,
                    };
                    self.bring(i, p);
                    self.s.at(i).tapped = to == Place::BattlefieldTapped;
                }
            }
            Place::Held => {
                self.send(&these, Zone::Exile);
                if self.s.obj(item.source).generation == item.generation
                    && let Some(&i) = these.first()
                {
                    let t = self.s.target(i);
                    self.s.at(item.source).held = t;
                }
            }
        }
    }

    fn leave(&mut self, set: u128, rest: Rest, p: u8) {
        let these = self.down(set);
        match rest {
            Rest::Stay => {}
            Rest::Graveyard => self.send(&these, Zone::Graveyard),
            Rest::Bottom => {
                let mut these = these;
                for k in (1..these.len()).rev() {
                    let j = self.s.below(k + 1);
                    these.swap(k, j);
                }
                for &i in these.iter() {
                    self.s.library[p as usize].remove(i);
                    self.s.library[p as usize].insert_first(i);
                }
                self.s.shuffled[p as usize] |= !these.is_empty();
                // Which of them is where, nobody knows.
                for &i in these.iter() {
                    self.s.known.iter_mut().for_each(|k| *k &= !bit(i));
                }
            }
            Rest::BottomAsTheyLie => {
                for &i in these.iter() {
                    self.s.library[p as usize].remove(i);
                    self.s.library[p as usize].insert_first(i);
                }
            }
        }
    }

    fn discard_chosen(&mut self, by: u8) {
        for p in [self.s.active, 1 - self.s.active] {
            let mut these = All::default();
            for &i in self.s.hand[p as usize].iter() {
                if self.s.chosen & bit(i) != 0 {
                    these.push(i);
                }
            }
            self.discard(p, &these, by);
        }
    }

    /// Rule 608.2d: whether what may be done next can't be, so that nobody can
    /// choose to: more counters removed than there are (122.1), or more cards
    /// milled (701.17b).
    fn cant_begin(&self, item: &Item) -> bool {
        let Some((_, at)) = self.s.resolving else {
            return false;
        };
        let asks = self.asks(item);
        let mut next = self.text(item).ops[at as usize + 1..].iter();
        match next.find(|o| **o != Op::Name) {
            Some(Op::Uncounter(kind, n)) => {
                let there = match self.seen(item, self.who_is(One::This, &asks)) {
                    Seen::Now(i) => self.counters(i, *kind),
                    _ => 0,
                };
                there < *n as i32
            }
            Some(Op::Mill(who, n)) => {
                let n = self.num(*n, &asks);
                let fewer = |p: &u8| (self.s.library[*p as usize].len() as i32) < n;
                self.first(item, *who).iter().any(fewer)
            }
            _ => false,
        }
    }

    /// Rule 701.6a.
    fn counter(&mut self, t: Tgt) {
        let at = self.s.stack.iter().position(|x| match t {
            Tgt::Ability(id) => x.id == id,
            Tgt::Object(i, g) => x.kind == Kind::Spell && x.source == i && x.generation == g,
            _ => false,
        });
        let Some(at) = at else { return };
        let x = self.s.stack[at];
        if x.kind != Kind::Spell {
            self.s.stack.remove(at);
            return;
        }
        let i = x.source;
        if self.rules(i) & rule::UNCOUNTERABLE != 0
            || self.mods().any(
                |(src, m)| matches!(m, Mod::Uncounterable(f) if self.fits(*f, i, &self.says(src))),
            )
        {
            return;
        }
        self.send(&[i], Zone::Graveyard);
    }

    /// The spell `i` leaves the stack without resolving.
    pub(crate) fn off_the_stack(&mut self, i: u8) {
        let is = |x: &Item| x.kind == Kind::Spell && x.source == i;
        // One that resolves is off it already.
        let Some(at) = self.s.stack.iter().position(is) else {
            return;
        };
        let x = self.s.stack[at];
        self.s.stack.remove(at);
        // What triggered on it may copy it yet.
        let about = |t: &Item| t.triggering == Tgt::Object(i, x.generation);
        if self.s.stack.iter().any(about) {
            self.s.countered = x;
        }
    }

    /// An effect that lasts starts (611.2).
    pub(crate) fn last(&mut self, mut l: Lasting) {
        if l.on == 0 {
            return;
        }
        self.s.stamp += 1;
        l.stamp = self.s.stamp;
        self.s.dirty = true;
        let n = self.s.lasting_len as usize;
        let c = &self.table.changes[l.change as usize];
        // Keywords given again don't have to be told apart.
        let plain = l.change != 0
            && c.holder == 0
            && !c.of_kind()
            && !c.lose_abilities
            && c.size.is_none()
            && c.plus == (0, 0)
            && self.table.losers == 0;
        if plain
            && let Some(old) = self.s.lasting[..n]
                .iter_mut()
                .find(|x| x.change == l.change && x.until == l.until)
        {
            old.on |= l.on;
            return;
        }
        if n == self.s.lasting.len() {
            // Those about nothing any more make room.
            self.end_lasting(|x| x.on == 0);
            if self.s.lasting_len as usize == self.s.lasting.len() {
                self.s.full = true;
                return;
            }
        }
        self.s.count_change(self.table, l.change, 1);
        let n = self.s.lasting_len as usize;
        self.s.lasting[n] = l;
        self.s.lasting_len += 1;
    }

    pub(crate) fn end_lasting(&mut self, over: impl Fn(&Lasting) -> bool) {
        let mut kept = 0;
        for k in 0..self.s.lasting_len as usize {
            let l = self.s.lasting[k];
            if over(&l) {
                self.s.count_change(self.table, l.change, -1);
            } else {
                self.s.lasting[kept] = l;
                kept += 1;
            }
        }
        self.s.lasting_len = kept as u8;
    }

    /// Rule 613.1b: who controls each permanent, as the effects there are say.
    pub(crate) fn settle_control(&mut self) {
        if !self.s.swayed
            && !self.s.mods.iter().any(|i| {
                self.s
                    .card(self.table, *i)
                    .mods
                    .contains(&Mod::ControlsHost)
            })
        {
            return;
        }
        self.s.swayed = false;
        for k in 0..self.s.battlefield.len() {
            let i = self.s.battlefield[k];
            let o = *self.s.obj(i);
            let mut now = (0, o.under);
            for l in &self.s.lasting[..self.s.lasting_len as usize] {
                if l.change == 0 && l.on & bit(i) != 0 {
                    now = now.max((l.stamp, l.controller));
                    self.s.swayed = true;
                }
            }
            for (src, m) in self.mods() {
                let a = self.s.obj(src);
                if *m == Mod::ControlsHost && a.host == i {
                    now = now.max((a.stamp, a.controller));
                }
            }
            self.s.swayed |= now.1 != o.under;
            if now.1 != o.controller {
                self.s.absent(self.table, i);
                self.s.leave_combat(i);
                let o = self.s.at(i);
                o.controller = now.1;
                o.sick = true;
                self.s.present(self.table, i);
                self.s.dirty = true;
            }
        }
    }

    /// What `p` may cast without paying now.
    pub(crate) fn list_free(&self, p: u8, out: &mut Vec<Choice>) {
        // Those that are about one card.
        let one = match (self.s.resolving, self.instruction()) {
            (Some((item, _)), Some(Op::CastCopyOf)) => Some(
                self.s
                    .found(item.held)
                    .filter(|i| self.s.obj(*i).zone == Zone::Exile && self.s.chosen & bit(*i) == 0),
            ),
            (Some((item, _)), Some(Op::CastTarget(n, _))) => {
                Some(self.s.found(item.targets[*n as usize]))
            }
            (Some((item, _)), Some(Op::CastFor(_))) => {
                let held = |i: &u8| self.s.obj(*i).zone == Zone::Hand;
                Some(self.s.found(item.triggering).filter(held))
            }
            _ => None,
        };
        if let Some(one) = one {
            let way = match self.instruction() {
                Some(Op::CastFor(_)) => Way::Alternative,
                _ => Way::Free,
            };
            if let Some(i) = one
                && self.castable(i, p, way)
            {
                out.push(Choice::Cast(i, way));
            }
            return;
        }
        // No more than one of them.
        if let Some(Op::CastOne(_)) = self.instruction()
            && (slots(self.s.named.objects).iter()).any(|i| self.s.obj(*i).zone == Zone::Stack)
        {
            return;
        }
        for &i in self.s.exile.iter() {
            let card = self.s.card(self.table, i);
            if self.s.named.objects & bit(i) == 0 || card.is(ty::LAND) {
                continue;
            }
            match self.instruction() {
                Some(Op::CastIt) => {
                    if self.castable(i, p, Way::Cost) {
                        out.push(Choice::Cast(i, Way::Cost));
                    }
                    let asks = crate::look::Asks {
                        you: p,
                        ..self.says(i)
                    };
                    if (card.alternative).is_some_and(|(_, c)| self.holds(c, &asks))
                        && self.castable(i, p, Way::Alternative)
                    {
                        out.push(Choice::Cast(i, Way::Alternative));
                    }
                    continue;
                }
                Some(Op::CastOne(f)) => {
                    let (resolving, _) = self.s.resolving.unwrap();
                    if !self.fits(*f, i, &self.asks(&resolving)) {
                        continue;
                    }
                }
                // `State::answer`: what those cast already come to.
                Some(Op::CastCopies(most))
                    if self.s.chosen & bit(i) != 0
                        || self.mana_value(i) + self.s.answer as i32 > *most as i32 =>
                {
                    continue;
                }
                _ => {}
            }
            if self.castable(i, p, Way::Free) {
                out.push(Choice::Cast(i, Way::Free));
            }
        }
    }

    /// Rule 707.12: a copy of the card, there to be cast.
    pub(crate) fn copy_to_cast(&mut self, i: u8, p: u8) -> u8 {
        self.s.chosen |= bit(i);
        self.s.answer += self.mana_value(i) as u16;
        // It's one already (`copy_without_card`).
        if self.s.obj(i).token {
            self.s.exile.push(i);
            return i;
        }
        let Some(copy) = self.s.new_object(self.s.obj(i).card, p) else {
            return i;
        };
        self.s.at(copy).zone = Zone::Exile;
        self.s.exile.push(copy);
        copy
    }

    /// The new targets there may be for target `n` of what's at `at`.
    pub(crate) fn list_retarget(&self, at: u8, n: u8, out: &mut Vec<Choice>) {
        let x = self.s.stack[at as usize];
        let now = x.targets[n as usize];
        if self.copying() {
            out.push(Choice::Target(now));
        }
        let Some(spec) = self.spec(&x, n) else { return };
        self.each_legal(spec, &x, |t| {
            // Rule 115.5: nothing targets itself.
            let itself = match x.kind {
                Kind::Spell => t == Tgt::Object(x.source, x.generation),
                _ => t == Tgt::Ability(x.id),
            };
            if t != now && !itself && !x.chosen().contains(&t) {
                out.push(Choice::Target(t));
            }
            true
        });
    }

    /// Whether the new targets are for a copy, which targets those it keeps
    /// too, for the first time (707.10c).
    fn copying(&self) -> bool {
        matches!(
            self.instruction(),
            Some(Op::CopySpell(_) | Op::CopyTarget(..))
        )
    }

    pub(crate) fn retarget(&mut self, at: u8, n: u8, t: Tgt) {
        let new = self.copying();
        let divided = |g: &Self, x: &Item| g.spec(x, n).is_some_and(|s| s.divided > 0);
        let divided = divided(self, &self.s.stack[at as usize]);
        let x = &mut self.s.stack.at[at as usize];
        let was = std::mem::replace(&mut x.targets[n as usize], t);
        let changed = new || was != t;
        let mut last = n;
        // Rule 601.2d: what is divided stays as it was divided.
        while divided && last + 1 < x.chosen && x.targets[last as usize + 1] == was {
            last += 1;
            x.targets[last as usize] = t;
        }
        let x = *x;
        let by = match x.kind {
            Kind::Spell => self.s.target(x.source),
            _ => Tgt::Ability(x.id),
        };
        if changed && let Some(i) = self.s.found(t) {
            self.fire_at(crate::events::Event::Targeted(i, by, x.controller), i);
        }
        let next = (last + 1..x.chosen).find(|k| x.targets[*k as usize] != Tgt::None);
        match next {
            Some(k) => self.s.pending = Pending::Retarget(at, k),
            None => {
                self.s.stage += 1;
                self.go_on();
            }
        }
    }
}
