//! Attacking, blocking and combat damage (508-510).
use crate::cards::*;
use crate::events::Event;
use crate::play::{Choice, Game};
use crate::state::*;

impl<'a> Game<'a> {
    pub(crate) fn in_combat(&self, i: u8) -> bool {
        self.s.obj(i).attacking != NONE || self.s.obj(i).blocking != NONE
    }

    /// The creature after `after` on the battlefield that `can` says may.
    fn next(&self, after: Option<u8>, can: impl Fn(u8) -> bool) -> Option<u8> {
        let bf = &self.s.battlefield;
        let from = after.map_or(0, |a| bf.iter().position(|i| *i == a).unwrap() + 1);
        bf[from..].iter().copied().find(|i| can(*i))
    }

    /// Rules 508.1a, 508.1c.
    pub fn can_attack(&self, i: u8) -> bool {
        let o = self.s.obj(i);
        o.controller == self.s.active && !o.tapped && self.is_creature(i) && {
            let k = self.keywords(i);
            (k & kw::Defender == 0 || self.rules(i) & rule::IGNORES_DEFENDER != 0)
                && (!o.sick || k & kw::Haste != 0)
                && self.rules(i) & rule::CANT_ATTACK == 0
        }
    }

    pub(crate) fn list_attack(&self, i: u8, out: &mut Vec<Choice>) {
        // Rule 508.1d.
        if self.rules(i) & rule::MUST_ATTACK == 0 {
            out.push(Choice::No);
        }
        out.push(Choice::Attack(PLAYER));
        for &x in self.s.battlefield.iter() {
            if self.s.obj(x).controller != self.s.active
                && self.is_a(x, ty::PLANESWALKER)
                && !self.attacked_enough(x)
            {
                out.push(Choice::Attack(x));
            }
        }
    }

    /// No more creatures can attack this planeswalker.
    pub(crate) fn attacked_enough(&self, x: u8) -> bool {
        self.rules(x) & rule::ONE_ATTACKER != 0
            && (self.s.battlefield.iter()).any(|i| self.s.obj(*i).attacking == x)
    }

    pub(crate) fn ask_attack(&mut self, after: Option<u8>) {
        if let Some(i) = self.next(after, |i| self.can_attack(i)) {
            self.s.player = self.s.active;
            self.s.pending = Pending::Attack(i);
            return;
        }
        let mut attack = All::default();
        for &i in self.s.battlefield.iter() {
            if self.s.obj(i).attacking != NONE {
                attack.push(i);
            }
        }
        for &i in attack.iter() {
            // Rule 702.20b.
            if !self.has(i, kw::Vigilance) {
                self.tap(i, true);
            }
        }
        self.s.had_attackers = !attack.is_empty();
        if !attack.is_empty() {
            self.s.log[self.s.active as usize].attacked = true;
            for &i in attack.iter() {
                self.s.at(i).attacked = true;
            }
            let player = |i: &u8| self.s.obj(*i).attacking == PLAYER;
            let attacked = attack.iter().any(player);
            // Rules 508.1m / 603.2c.
            let all = Event::PlayerAttacks(self.s.active, attack.len() as u8);
            if self.s.listeners[1] + self.s.listeners[2] > 0 {
                let is_attacked = attacked.then_some(Event::IsAttacked(1 - self.s.active));
                let each = attack.iter().map(|i| Event::Attacks(*i));
                let all = std::iter::once(all).chain(is_attacked).chain(each);
                for &src in self.listening().iter() {
                    self.fire_on(all.clone(), src);
                }
            }
        }
        self.priority(self.s.active);
    }

    /// Rules 509.1a-b, 702.9b, 702.17b.
    pub fn can_block(&self, b: u8, a: u8) -> bool {
        self.s.obj(a).attacking != NONE
            && (!self.has(a, kw::Flying) || self.has(b, kw::Flying | kw::Reach))
            && self.rules(a) & (rule::CANT_BE_BLOCKED | rule::PROTECTED) == 0
            && self
                .s
                .card(self.table, a)
                .unblockable_by
                .is_none_or(|f| !self.fits(f, b, &self.says(a)) || self.lost(a).is_some())
    }

    /// Whether `i` could block something.
    pub fn may_block(&self, i: u8) -> bool {
        let o = self.s.obj(i);
        o.controller != self.s.active
            && !o.tapped
            && self.is_creature(i)
            && self.rules(i) & rule::CANT_BLOCK == 0
            && self.s.battlefield.iter().any(|a| self.can_block(i, *a))
    }

    pub(crate) fn list_block(&self, b: u8, out: &mut Vec<Choice>) {
        let all = |out: &mut Vec<Choice>| {
            out.push(Choice::No);
            for &a in self.s.battlefield.iter() {
                if self.can_block(b, a) {
                    out.push(Choice::Block(a));
                }
            }
        };
        if self.s.must_block & (1 << self.s.active) == 0 {
            return all(out);
        }
        // Rule 509.1c: as many of the requirements as can be met. Those with
        // blocks so far, and the most there can be with those to come.
        let mut can = vec![];
        all(&mut can);
        let score = |c: &Choice| {
            let mut g = self.clone_for_costs();
            if let Choice::Block(a) = c {
                g.s.at(b).blocking = *a;
            }
            g.most_blocked(b)
        };
        let scores: Vec<u32> = can.iter().map(score).collect();
        let best = scores.iter().max().copied().unwrap_or(0);
        out.extend(
            can.into_iter()
                .zip(scores)
                .filter(|x| x.1 == best)
                .map(|x| x.0),
        );
    }

    /// How many attackers that must be blocked can be, once `after` and those
    /// before it have chosen.
    fn most_blocked(&self, after: u8) -> u32 {
        let mut free = All::default();
        let mut next = self.next(Some(after), |i| self.may_block(i));
        while let Some(i) = next {
            free.push(i);
            next = self.next(Some(i), |i| self.may_block(i));
        }
        let mut wants = All::default();
        let mut done = 0;
        for &a in self.s.battlefield.iter() {
            if self.s.obj(a).attacking != NONE {
                let mut on = All::default();
                self.blockers(a, &mut on);
                let needs = if self.has(a, kw::Menace) { 2 } else { 1 };
                if on.len() >= needs {
                    done += 1;
                } else {
                    wants.push(a);
                }
            }
        }
        done + self.match_blocks(&wants, &free, 0)
    }

    fn match_blocks(&self, wants: &[u8], free: &[u8], used: u128) -> u32 {
        let Some((&a, rest)) = wants.split_first() else {
            return 0;
        };
        let all = wants.len() as u32;
        let mut on = All::default();
        self.blockers(a, &mut on);
        let needs = if self.has(a, kw::Menace) { 2 } else { 1 } - on.len();
        let mut best = 0;
        for (k, &b) in free.iter().enumerate() {
            if used >> b & 1 != 0 || !self.can_block(b, a) {
                continue;
            }
            if needs == 1 {
                best = best.max(1 + self.match_blocks(rest, free, used | 1 << b));
            } else {
                for &c in &free[k + 1..] {
                    if used >> c & 1 == 0 && self.can_block(c, a) {
                        let used = used | 1 << b | 1 << c;
                        best = best.max(1 + self.match_blocks(rest, free, used));
                    }
                }
            }
            if best == all {
                return best;
            }
        }
        best.max(self.match_blocks(rest, free, used))
    }

    pub(crate) fn ask_block(&mut self, after: Option<u8>) {
        if let Some(i) = self.next(after, |i| self.may_block(i)) {
            self.s.player = 1 - self.s.active;
            self.s.pending = Pending::Block(i);
            return;
        }
        for k in 0..self.s.battlefield.len() {
            let a = self.s.battlefield[k];
            if self.s.obj(a).attacking == NONE {
                continue;
            }
            let mut blockers = All::default();
            self.blockers(a, &mut blockers);
            // Rule 702.111b: one creature can't block it alone, so that block
            // isn't made.
            if blockers.len() == 1 && self.has(a, kw::Menace) {
                self.s.at(blockers[0]).blocking = NONE;
            } else {
                self.s.at(a).blocked = !blockers.is_empty();
            }
        }
        if self.s.listeners[24] > 0 {
            let there = self.s.battlefield;
            let mut blockers = All::default();
            for &b in there.iter() {
                if self.s.obj(b).blocking != NONE {
                    blockers.push(b);
                }
            }
            for &src in there.iter() {
                self.fire_on(blockers.iter().map(|b| Event::Blocks(*b)), src);
            }
        }
        self.priority(self.s.active);
    }

    pub fn blockers(&self, a: u8, out: &mut All) {
        for &b in self.s.battlefield.iter() {
            if self.s.obj(b).blocking == a && b != a {
                out.push(b);
            }
        }
    }

    /// How much combat damage it assigns (510.1a).
    fn strength(&self, i: u8) -> i32 {
        let (p, t) = self.size(i);
        let rules = self.rules(i);
        if rules & rule::BY_TOUGHNESS != 0 {
            t
        } else if rules & rule::AS_POSITIVE != 0 {
            p.abs()
        } else {
            p
        }
    }

    /// Rules 510.4, 702.4b, 702.7b.
    fn strikes_now(&self, i: u8) -> bool {
        if self.s.step == Step::FirstStrikeDamage {
            self.s.struck >> i & 1 != 0
        } else {
            self.s.struck >> i & 1 == 0 || self.has(i, kw::DoubleStrike)
        }
    }

    /// Rule 510.1: attackers blocked by several creatures divide their
    /// damage first.
    pub(crate) fn combat_damage(&mut self) {
        self.s.assigned_len = 0;
        self.ask_damage(None);
    }

    fn ask_damage(&mut self, after: Option<u8>) {
        let divides = |a: u8| {
            let o = self.s.obj(a);
            let mut blockers = All::default();
            o.attacking != NONE && o.blocked && self.strikes_now(a) && self.strength(a) > 0 && {
                self.blockers(a, &mut blockers);
                blockers.len() > 1
                    || self.divides == Some(self.s.active)
                        && blockers.len() == 1
                        && self.has(a, kw::Trample)
                        && self.strength(a) > self.lethal(blockers[0], self.keywords(a))
            }
        };
        match self.next(after, divides) {
            Some(a) => {
                self.s.player = self.s.active;
                self.s.pending = Pending::Damage(a, 0);
            }
            None => self.deal_combat_damage(),
        }
    }

    fn given(&self, a: u8, to: Option<u8>) -> i32 {
        self.s.assigned[..self.s.assigned_len as usize]
            .iter()
            .filter(|x| x.0 == a && to.is_none_or(|b| x.1 == b))
            .map(|x| x.2)
            .sum()
    }

    pub(crate) fn assign(&mut self, a: u8, n: u8, kill: bool) {
        let mut blockers = All::default();
        self.blockers(a, &mut blockers);
        let k = self.keywords(a);
        let b = blockers[n as usize];
        if kill {
            let left = self.strength(a) - self.given(a, None);
            self.give(a, b, self.lethal(b, k).min(left));
        }
        let left = self.strength(a) - self.given(a, None);
        if (n as usize) + 1 < blockers.len() && left > 0 {
            self.s.pending = Pending::Damage(a, n + 1);
            return;
        }
        if left > 0 {
            let open = |b: &u8| self.given(a, Some(*b)) < self.lethal(*b, k);
            let to = match blockers.iter().rev().find(|b| open(b)) {
                Some(b) => *b,
                None if k & kw::Trample != 0 => PLAYER,
                None => b,
            };
            self.give(a, to, left);
        }
        self.ask_damage(Some(a));
    }

    /// Answers `Pending::Damage` for one attacker: how much it deals to each
    /// blocker, and with `PLAYER` to what it attacks.
    pub fn divide(&mut self, a: u8, parts: &[(u8, i32)]) {
        for &(to, n) in parts {
            self.give(a, to, n);
        }
        self.ask_damage(Some(a));
        self.list();
    }

    fn give(&mut self, from: u8, to: u8, n: i32) {
        let len = self.s.assigned_len as usize;
        if let Some(x) = self.s.assigned[..len]
            .iter_mut()
            .find(|x| x.0 == from && x.1 == to)
        {
            x.2 += n;
        } else if n > 0 {
            if len == self.s.assigned.len() {
                self.s.full = true;
                return;
            }
            self.s.assigned[len] = (from, to, n);
            self.s.assigned_len += 1;
        }
    }

    /// Rule 510.2: all of it at once.
    fn deal_combat_damage(&mut self) {
        let mut events: [Assigned; OBJECTS] = [(0, 0, 0); OBJECTS];
        let mut len = 0;
        let mut add = |x: Assigned| {
            if x.2 > 0 && len < events.len() {
                events[len] = x;
                len += 1;
            } else if x.2 > 0 {
                self.no_room();
            }
        };
        let chosen = &self.s.assigned[..self.s.assigned_len as usize];
        for &a in self.s.battlefield.iter() {
            if self.s.obj(a).attacking == NONE || !self.strikes_now(a) {
                continue;
            }
            if chosen.iter().any(|x| x.0 == a) {
                chosen.iter().filter(|x| x.0 == a).for_each(|x| add(*x));
                continue;
            }
            let p = self.strength(a);
            if !self.s.obj(a).blocked {
                add((a, PLAYER, p));
                continue;
            }
            let mut blockers = All::default();
            self.blockers(a, &mut blockers);
            let k = self.keywords(a);
            let tramples = k & kw::Trample != 0;
            match blockers.first() {
                // Rules 510.1c / 702.19e.
                None if tramples => add((a, PLAYER, p)),
                None => {}
                Some(&b) if tramples => {
                    let n = self.lethal(b, k).min(p);
                    add((a, b, n));
                    add((a, PLAYER, p - n));
                }
                Some(&b) => add((a, b, p)),
            }
        }
        for &b in self.s.battlefield.iter() {
            let a = self.s.obj(b).blocking;
            if a != NONE && a != b && self.strikes_now(b) {
                add((b, a, self.strength(b)));
            }
        }
        // What each is as it's dealt.
        let mut dealers = [None; OBJECTS];
        for (k, x) in events[..len].iter().enumerate() {
            dealers[k] = Some(self.dealer_now(x.0));
        }
        let mut dealt = [0; OBJECTS];
        let mut hit = 0;
        for (k, &(from, to, n)) in events[..len].iter().enumerate() {
            let d = dealers[k].unwrap();
            let to = match to {
                PLAYER => match self.s.obj(from).attacking {
                    PLAYER => Err(1 - self.s.active),
                    // Rule 506.4c.
                    NONE | GONE => continue,
                    w => Ok(w),
                },
                i => Ok(i),
            };
            let n = self.damage(d, to, n, true);
            dealt[from as usize] += n;
            if to.is_err() {
                hit += n;
            }
        }
        self.dealt_at_once();
        if hit > 0 {
            self.fire(Event::CombatDamageTo(1 - self.s.active));
        }
        if self.s.listeners[15] > 0 {
            for &(from, ..) in &events[..len] {
                let n = std::mem::take(&mut dealt[from as usize]);
                if n > 0 {
                    self.fire(Event::CombatDamage(from, n));
                }
            }
        }
        self.was_dealt();
        self.priority(self.s.active);
    }
}
