//! What happens to objects and players, and the abilities that trigger on it.
use crate::cards::*;
use crate::look::{Asks, Past};
use crate::play::Game;
use crate::state::*;

/// Something that happened, as abilities may trigger on it (603.2).
#[derive(Copy, Clone, Debug)]
pub(crate) enum Event {
    Enters(u8),
    Attacks(u8),
    PlayerAttacks(u8, u8),
    IsAttacked(u8),
    Dies(u8),
    Casts(u8, u8),
    /// The player, how much, and which time this turn it is.
    Gains(u8, i32, u8),
    Loses(u8, i32),
    Draws(u8, u8),
    Discards(u8, u8),
    /// This permanent became the target of that, controlled by the player.
    Targeted(u8, Tgt, u8),
    Step(Step, u8),
    Hits {
        by: Dealer,
        player: u8,
        combat: bool,
        n: i32,
    },
    CombatDamage(u8, i32),
    Taps(u8),
    Untaps(u8),
    Sacrificed(u8),
    Counters(u8, Counter, u8, i32),
    Scries(u8),
    Surveils(u8),
    /// The player, whose ability, and how many counters it took.
    Loyalty(u8, u8, i32),
    CombatDamageTo(u8),
    Blocks(u8),
    /// This permanent was dealt so much, by all there was at once.
    IsDealtDamage(u8, i32),
    /// This card leaves its graveyard.
    LeavesGraveyard(u8),
}

impl Event {
    /// As `When::kind`.
    fn kind(self) -> usize {
        match self {
            Event::Enters(_) => 0,
            Event::Attacks(_) => 1,
            Event::PlayerAttacks(..) | Event::IsAttacked(_) => 2,
            Event::Dies(_) => 3,
            Event::Casts(..) => 4,
            Event::Gains(..) => 5,
            Event::Loses(..) => 6,
            Event::Draws(..) => 7,
            Event::Discards(..) => 8,
            Event::Targeted(..) => 9,
            Event::Step(step, p) => When::Step(step, Who::Target(p)).kind(),
            Event::Hits { .. } => 14,
            Event::CombatDamage(..) => 15,
            Event::Taps(_) => 16,
            Event::Untaps(_) => 17,
            Event::Sacrificed(_) => 18,
            Event::Counters(..) => 19,
            Event::Scries(_) => 20,
            Event::Surveils(_) => 21,
            Event::Loyalty(..) => 22,
            Event::CombatDamageTo(_) => 23,
            Event::Blocks(_) => 24,
            Event::IsDealtDamage(..) => 25,
            Event::LeavesGraveyard(_) => 27,
        }
    }
}

/// What deals damage: as it is, or as it last was.
#[derive(Copy, Clone, Debug)]
pub(crate) struct Dealer {
    pub slot: u8,
    /// What it was, if it has left.
    pub was: Option<Past>,
    pub kw: u32,
    pub you: u8,
}

impl<'a> Game<'a> {
    // Triggers.

    /// Rule 603.2: every ability that triggers on `e` does.
    pub(crate) fn fire(&mut self, e: Event) {
        if self.s.listeners[e.kind()] == 0 {
            return;
        }
        for i in self.listening().iter() {
            self.fire_at(e, *i);
        }
        for p in 0..2 {
            if self.s.undead[p] > 0 {
                for k in 0..self.s.graveyard[p].len() {
                    self.fire_at(e, self.s.graveyard[p][k]);
                }
            }
        }
    }

    /// What has abilities that trigger, but for cards in graveyards: effects
    /// that last a while, permanents, and emblems.
    pub(crate) fn listening(&self) -> All {
        let mut out = All::default();
        let fades = |i: &&u8| {
            let card = self.s.card(self.table, **i);
            card.fades || card.effect
        };
        let command = &self.s.command;
        command.iter().filter(fades).for_each(|i| out.push(*i));
        self.s.battlefield.iter().for_each(|i| out.push(*i));
        command
            .iter()
            .filter(|i| !fades(i))
            .for_each(|i| out.push(*i));
        out
    }

    /// The abilities of `src` that trigger on `e`.
    pub(crate) fn fire_at(&mut self, e: Event, src: u8) {
        let o = self.s.obj(src);
        let there = o.zone == Zone::Graveyard;
        // Most have none of the kind.
        if self.s.card(self.table, src).triggered.is_empty()
            && self.s.lasting_len == 0
            && self.s.statics.is_empty()
            && o.except == [0; 2]
        {
            return;
        }
        let mut found = [(0u16, 0u8, 0u8, NONE); 8];
        let mut len = 0;
        let mut number = 0;
        self.holders(src, does::TRIGGERED, |card, granter| {
            for (n, t) in self.table.cards[card as usize].triggered.iter().enumerate() {
                let on = |w: When| w.kind() == e.kind();
                if (on(t.when) || t.or.is_some_and(on))
                    && t.from_graveyard == there
                    && len < found.len()
                {
                    found[len] = (card, n as u8, number, granter);
                    len += 1;
                }
                number += 1;
            }
        });
        for &(card, n, number, granter) in &found[..len] {
            let t = &self.table.cards[card as usize].triggered[n as usize];
            if t.once_per_turn && self.s.obj(src).fired >> (number & 7) & 1 != 0 {
                continue;
            }
            let mut item = self.about(e);
            let o = self.s.obj(src);
            item.kind = Kind::Triggered;
            item.card = card;
            item.text = t.modes[0];
            item.source = src;
            item.generation = o.generation;
            item.controller = o.controller;
            item.kicked = o.kicked;
            item.x = o.x;
            item.number = n;
            item.granter = granter;
            item.held = o.held;
            let asks = Asks {
                source: src,
                you: o.controller,
                item: &item,
                affected: NONE,
            };
            if !(self.hits(t.when, e, &asks) || t.or.is_some_and(|w| self.hits(w, e, &asks)))
                || !t.condition.is_none_or(|c| self.holds(c, &asks))
                || !self.table.texts[t.modes[0] as usize]
                    .condition
                    .is_none_or(|c| self.holds(c, &asks))
            {
                continue;
            }
            if t.once_per_turn {
                self.s.at(src).fired |= 1 << (number & 7);
            }
            if t.some {
                let s = &mut self.s;
                let had = s.had_len as usize;
                if s.had[..had].contains(&(src, number)) {
                    continue;
                }
                if had == s.had.len() {
                    s.full = true;
                    continue;
                }
                s.had[had] = (src, number);
                s.had_len += 1;
            }
            self.queue(item);
        }
    }

    pub(crate) fn queue(&mut self, mut item: Item) {
        self.s.id += 1;
        item.id = self.s.id;
        if !self.s.triggers.push(item) {
            self.s.full = true;
        }
    }

    /// The ability of `card` triggers, which `i` has now and is about.
    pub(crate) fn trigger_by_hand(&mut self, card: u16, i: u8, p: u8) {
        self.queue(Item {
            kind: Kind::Triggered,
            card,
            text: self.table.cards[card as usize].triggered[0].modes[0],
            source: i,
            generation: self.s.obj(i).generation,
            controller: p,
            triggering: self.s.target(i),
            about: p,
            ..NO_ITEM
        });
    }

    /// An ability's view of what it triggered on.
    fn about(&self, e: Event) -> Item {
        let mut item = NO_ITEM;
        let of = |i: u8| (self.s.target(i), self.s.obj(i).controller);
        match e {
            Event::Enters(i)
            | Event::Attacks(i)
            | Event::Taps(i)
            | Event::Untaps(i)
            | Event::Blocks(i)
            | Event::Sacrificed(i) => (item.triggering, item.about) = of(i),
            Event::Dies(i) | Event::LeavesGraveyard(i) => {
                (item.triggering, item.about) = of(i);
                item.looks_back = true;
            }
            Event::Casts(p, i) => {
                item.triggering = self.s.target(i);
                item.about = p;
                // How many instants and sorceries came before.
                let is = self.is_a(i, ty::INSTANT | ty::SORCERY) as i32;
                item.amount = self.s.log[p as usize].spells as i32 - is;
            }
            Event::PlayerAttacks(p, n) => {
                item.about = p;
                item.amount = n as i32;
            }
            Event::Gains(p, n, _) | Event::Loses(p, n) => {
                item.about = p;
                item.amount = n;
            }
            Event::Draws(p, _)
            | Event::IsAttacked(p)
            | Event::Step(_, p)
            | Event::Scries(p)
            | Event::Surveils(p)
            | Event::CombatDamageTo(p) => item.about = p,
            Event::Loyalty(p, i, n) => {
                item.triggering = self.s.target(i);
                item.about = p;
                item.amount = n;
            }
            Event::Discards(p, i) => {
                item.about = p;
                item.triggering = self.s.target(i);
            }
            Event::Targeted(_, by, p) => {
                item.triggering = by;
                item.about = p;
            }
            Event::Hits { by, player, n, .. } => {
                item.triggering = match by.was {
                    None => self.s.target(by.slot),
                    Some(past) => Tgt::Object(by.slot, self.past(past).1.generation),
                };
                item.about = player;
                item.amount = n;
            }
            Event::CombatDamage(i, n) | Event::IsDealtDamage(i, n) => {
                (item.triggering, item.about) = of(i);
                item.amount = n;
            }
            Event::Counters(i, _, p, n) => {
                item.triggering = self.s.target(i);
                item.about = p;
                item.amount = n;
            }
        }
        item
    }

    /// Whether `e` is what `w` waits for.
    fn hits(&self, w: When, e: Event, asks: &Asks) -> bool {
        match (w, e) {
            (When::Enters(f), Event::Enters(i))
            | (When::Attacks(f), Event::Attacks(i))
            | (When::Dies(f), Event::Dies(i))
            | (When::LeavesGraveyard(f), Event::LeavesGraveyard(i))
            | (When::Taps(f), Event::Taps(i))
            | (When::Untaps(f), Event::Untaps(i))
            | (When::Sacrificed(f), Event::Sacrificed(i))
            | (When::Blocks(f), Event::Blocks(i))
            | (When::IsDealtDamage(f), Event::IsDealtDamage(i, _))
            | (When::DealsCombatDamage(f), Event::CombatDamage(i, _)) => self.fits(f, i, asks),
            (When::AttacksAlone(f), Event::Attacks(i)) => {
                // Rule 506.6.
                let others = |x: &u8| *x != i && self.s.obj(*x).attacking == PLAYER;
                self.s.obj(i).attacking == PLAYER
                    && !self.s.battlefield.iter().any(others)
                    && self.fits(f, i, asks)
            }
            (When::IsAttacked(w), Event::IsAttacked(p)) => self.is_who(w, p, asks),
            (When::IsDiscarded, Event::Discards(_, i)) => i == asks.source,
            (When::PlayerAttacks(w, least), Event::PlayerAttacks(p, n)) => {
                n >= least && self.is_who(w, p, asks)
            }
            (When::Casts(w, f, nth), Event::Casts(p, i)) => {
                self.is_who(w, p, asks)
                    && self.fits(f, i, asks)
                    && nth.is_none_or(|(of, n)| self.s.log[p as usize].of(of) == n as i32)
            }
            (When::GainsLife(w, nth), Event::Gains(p, _, n))
            | (When::Draws(w, nth), Event::Draws(p, n)) => {
                (nth == 0 || nth == n) && self.is_who(w, p, asks)
            }
            (When::LosesLife(w), Event::Loses(p, _))
            | (When::Discards(w), Event::Discards(p, _))
            | (When::Scries(w), Event::Scries(p))
            | (When::Surveils(w), Event::Surveils(p))
            | (When::CombatDamageTo(w), Event::CombatDamageTo(p))
            | (When::Loyalty(w), Event::Loyalty(p, ..)) => self.is_who(w, p, asks),
            (When::DiscardsSome(w), Event::Discards(p, _)) => {
                let it = asks.item;
                let waits = |x: &Item| {
                    (x.source, x.generation, x.card, x.number, x.about)
                        == (it.source, it.generation, it.card, it.number, p)
                };
                self.is_who(w, p, asks) && !self.s.triggers.iter().any(waits)
            }
            (When::Targeted, Event::Targeted(i, _, p)) => i == asks.source && p != asks.you,
            (When::Step(_, w), Event::Step(_, p)) => self.is_who(w, p, asks),
            (
                When::HitsPlayer(f, only, w),
                Event::Hits {
                    by, player, combat, ..
                },
            ) => {
                only.is_none_or(|c| c == combat)
                    && self.is_who(w, player, asks)
                    && self.by(f, by, asks)
            }
            (When::Counters(f, kind, w), Event::Counters(i, k, p, _)) => {
                kind == k && self.is_who(w, p, asks) && self.fits(f, i, asks)
            }
            _ => false,
        }
    }

    /// Rule 707.10: what the mana of `by` does to the spell `i`.
    pub(crate) fn copied_by(&mut self, by: u8, text: u16, i: u8) {
        let o = self.s.obj(by);
        self.queue(Item {
            kind: Kind::Triggered,
            card: o.card,
            text,
            source: by,
            generation: o.generation,
            controller: o.controller,
            // The spell as it will be on the stack.
            triggering: Tgt::Object(i, self.s.obj(i).generation),
            ..NO_ITEM
        });
    }

    // Moving.

    /// Every other static ability there is: whose, and what it says.
    pub(crate) fn mods(&self) -> impl Iterator<Item = (u8, &'a Mod)> + '_ {
        self.s
            .mods
            .iter()
            .filter(|i| self.lost(**i).is_none())
            .flat_map(|&i| self.s.card(self.table, i).mods.iter().map(move |m| (i, m)))
    }

    /// Where `i` goes when it would be put into a graveyard (614.6).
    fn instead(&self, i: u8, to: Zone) -> Zone {
        let o = self.s.obj(i);
        // Rule 702.34a.
        if o.flashback && o.zone == Zone::Stack && to != Zone::Battlefield {
            return Zone::Exile;
        }
        if to != Zone::Graveyard {
            return to;
        }
        let r = self.rules(i);
        if r & rule::SHUFFLED_INSTEAD != 0 {
            return Zone::Library;
        }
        let finality = o.own.1 > 0 && o.own.0 == FINALITY;
        if (r & rule::EXILED_INSTEAD != 0 || finality) && o.zone == Zone::Battlefield
            || self
                .mods()
                .any(|(src, m)| matches!(m, Mod::ExileInstead(f) if self.matches(*f, i, &self.says(src))))
        {
            return Zone::Exile;
        }
        to
    }

    /// These cards, still in graveyards, leave them at once (603.10a).
    pub(crate) fn leave_graveyards(&mut self, these: &[u8]) {
        for &i in these {
            let o = self.s.obj(i);
            if o.zone == Zone::Graveyard {
                let owner = o.owner as usize;
                self.s.log[owner].left = self.s.log[owner].left.saturating_add(1);
                self.fire(Event::LeavesGraveyard(i));
            }
        }
    }

    /// Moves these to `to` at once. Abilities that trigger on dying look back
    /// at the battlefield as it was (603.10a).
    pub(crate) fn send(&mut self, these: &[u8], to: Zone) {
        let mut going = [(0u8, Zone::Nowhere); OBJECTS];
        let mut dying = All::default();
        self.leave_graveyards(these);
        for (n, &i) in these.iter().enumerate() {
            let to = self.instead(i, to);
            going[n] = (i, to);
            let o = self.s.obj(i);
            if to == Zone::Exile && !o.token {
                let log = &mut self.s.log[o.owner as usize];
                log.exiled = log.exiled.saturating_add(1);
            }
            let o = self.s.obj(i);
            if o.zone == Zone::Battlefield {
                if to == Zone::Graveyard {
                    dying.push(i);
                    let you = o.controller as usize;
                    let dies = self.is_creature(i) as u8;
                    self.s.died += dies;
                    self.s.log[you].deaths += dies;
                }
                self.remember(i);
            } else if o.zone == Zone::Stack {
                self.off_the_stack(i);
            }
        }
        if self.s.listeners[3] > 0 {
            // For each: the ones that stay, those gone before it, then its
            // own.
            for (n, &i) in dying.iter().enumerate() {
                let e = Event::Dies(i);
                for k in 0..self.s.battlefield.len() {
                    let src = self.s.battlefield[k];
                    if !dying[..=n].contains(&src) {
                        self.fire_at(e, src);
                    }
                }
                for k in 0..self.s.command.len() {
                    self.fire_at(e, self.s.command[k]);
                }
                for &src in &dying[..=n] {
                    self.fire_at(e, src);
                }
            }
        }
        let mut shuffles = [false; 2];
        for &(i, went) in &going[..these.len()] {
            let o = *self.s.obj(i);
            self.s.put(self.table, i, went);
            if o.zone == Zone::Library && went == Zone::Graveyard {
                self.s.log[o.owner as usize].milled += 1;
            }
            self.s.exiled += (o.zone == Zone::Battlefield && went == Zone::Exile) as u8;
            self.s.moved |= 1 << i;
            if self.s.naming {
                self.s.next.objects |= 1 << i;
                self.s.next.n += 1;
            }
            shuffles[o.owner as usize] |= went == Zone::Library && to == Zone::Graveyard;
            // Rule 610.3c.
            if o.holds
                && let Some(x) = self.s.found(o.held)
            {
                self.s.at(x).under = self.s.obj(x).owner;
                self.s.entering.push(x);
            }
        }
        for p in 0..2 {
            if shuffles[p as usize] {
                self.s.shuffle(p);
            }
        }
    }

    pub(crate) fn sacrifice(&mut self, these: &[u8]) {
        for &i in these {
            self.s.named.players |= 1 << self.s.obj(i).controller;
        }
        if self.s.listeners[18] > 0 {
            for &i in these {
                self.fire(Event::Sacrificed(i));
            }
        }
        self.send(these, Zone::Graveyard);
    }

    /// Rule 701.8b.
    pub(crate) fn destroy(&mut self, these: &[u8]) {
        let mut dying = All::default();
        for &i in these {
            if self.s.obj(i).zone == Zone::Battlefield && !self.has(i, kw::Indestructible) {
                dying.push(i);
            }
        }
        self.send(&dying, Zone::Graveyard);
    }

    /// Puts what is on its way onto the battlefield there, all at once;
    /// `false` if a player has to choose something for one first (614.12).
    pub(crate) fn arrive(&mut self) -> bool {
        for k in 0..self.s.entering.len() {
            let Some(&i) = self.s.entering.get(k) else {
                break;
            };
            let card = self.s.card(self.table, i);
            let (o, you) = (self.s.obj(i), self.s.obj(i).under);
            let asks = |x: AsEnters| match x {
                AsEnters::Behold(f) => self.beheld(f, you, i),
                _ => true,
            };
            if card.as_enters.is_some_and(asks) && o.chosen == UNCHOSEN {
                self.s.player = you;
                self.s.pending = Pending::EnterChoice(i);
                return false;
            }
            if card.enchants.is_some() && o.host == NONE {
                let any = self
                    .s
                    .battlefield
                    .iter()
                    .any(|x| self.may_enchant(i, *x, you));
                if any {
                    self.s.player = you;
                    self.s.pending = Pending::Enchant(i);
                    return false;
                }
                // Rule 303.4g.
                self.s.entering.remove(i);
                return self.arrive();
            }
        }
        if self.s.entering.is_empty() {
            return true;
        }
        let these = std::mem::take(&mut self.s.entering);
        let mut put = [(0u8, 0i32, (0u8, 0i32), 0i32); OBJECTS];
        for (n, &i) in these.iter().enumerate() {
            put[n] = self.enters_with(i);
        }
        self.leave_graveyards(&these);
        for (n, &i) in these.iter().enumerate() {
            let (_, p1, own, loyalty) = put[n];
            self.s.put(self.table, i, Zone::Battlefield);
            self.s.moved |= 1 << i;
            let o = self.s.at(i);
            o.counters = p1;
            o.own = (own.0, own.1 as u16);
            o.loyalty = loyalty as u16;
            if p1 > 0 || own.1 > 0 || loyalty > 0 || o.stun > 0 {
                let by = o.controller as usize;
                self.s.grew[by] |= 1 << i;
            }
            if self.s.card(self.table, i).enters_prepared {
                self.s.prepare(self.table, i);
            }
            if self.s.naming {
                self.s.next.objects |= 1 << i;
                self.s.next.n += 1;
            }
        }
        // Rule 603.3b leaves the order of what triggers to its controller.
        // Here what a choice was made for as it entered comes last.
        let asked = |g: &Self, i: u8| g.s.card(g.table, i).as_enters.is_some();
        let all = [false, true].into_iter();
        for (last, &i) in all.flat_map(|last| these.iter().map(move |i| (last, i))) {
            if asked(self, i) != last {
                continue;
            }
            let you = self.s.obj(i).controller;
            if self.s.listeners[19] > 0 {
                let o = self.s.obj(i);
                let (p1, own, loyalty) = (o.counters, o.own, o.loyalty);
                if p1 > 0 {
                    self.fire(Event::Counters(i, Counter::P1, you, p1));
                }
                if own.1 > 0 {
                    self.fire(Event::Counters(i, Counter::Own(own.0), you, own.1 as i32));
                }
                if loyalty > 0 {
                    self.fire(Event::Counters(i, Counter::Loyalty, you, loyalty as i32));
                }
            }
            let quietly = |(src, m): (u8, &Mod)| matches!(m, Mod::EntersQuietly(f) if self.fits(*f, i, &self.says(src)));
            if !self.mods().any(quietly) {
                self.fire(Event::Enters(i));
            }
        }
        true
    }

    /// The counters `i` enters with (122.6a), as it's about to; taps it if
    /// it enters tapped.
    fn enters_with(&mut self, i: u8) -> (u8, i32, (u8, i32), i32) {
        let card = self.s.card(self.table, i);
        let o = *self.s.obj(i);
        let mut asks = self.says(i);
        asks.you = o.under;
        let own_item = Item { x: o.x, ..NO_ITEM };
        asks.item = &own_item;
        let mut p1 = o.counters;
        let mut own = (o.own.0, o.own.1 as i32);
        let mut stun = o.stun as i32;
        // What it says itself, and what an effect has it say.
        let lasting = self.s.lasting[..self.s.lasting_len as usize].iter();
        let given = lasting
            .filter(|l| l.on & (1 << i) != 0)
            .map(|l| self.table.changes[l.change as usize].holder);
        for holder in given.chain([o.card]) {
            for &(kind, n, condition) in &self.table.cards[holder as usize].enters_with {
                if condition.is_none_or(|c| self.holds(c, &asks)) {
                    let n = self.num(n, &asks).max(0);
                    match kind {
                        Counter::P1 => p1 += n,
                        Counter::Own(k) => own = (k, own.1 + n),
                        Counter::Stun => stun += n,
                        Counter::Loyalty => {}
                    }
                }
            }
        }
        let mut tapped = o.tapped
            || card.enters_tapped
            || matches!(card.as_enters, Some(AsEnters::Behold(_))) && o.chosen != 1
            || card.enters_tapped_if.is_some_and(|c| self.holds(c, &asks));
        // As it will be there.
        let before = o.controller;
        self.s.at(i).controller = o.under;
        for (src, m) in self.mods() {
            let asks = Asks {
                affected: i,
                ..self.says(src)
            };
            match m {
                Mod::EntersTapped(f) if self.fits(*f, i, &asks) => tapped = true,
                Mod::EntersWith(f, kind, n) if self.fits(*f, i, &asks) => {
                    let n = self.num(*n, &asks);
                    match kind {
                        Counter::P1 => p1 += n,
                        Counter::Own(k) => own = (*k, own.1 + n),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        let twice = self.doubled(i, false);
        if p1 > 0 {
            p1 += self.more_counters(i, Counter::P1);
        }
        self.s.at(i).controller = before;
        self.s.at(i).tapped = tapped;
        self.s.at(i).stun = (stun << twice) as u8;
        (
            i,
            p1 << twice,
            (own.0, own.1 << twice),
            (card.loyalty as i32) << twice,
        )
    }

    /// Whether `p` can behold one of these (701.4a), other than `not`.
    pub(crate) fn beheld(&self, f: F, p: u8, not: u8) -> bool {
        self.to_behold(f, p, not).is_some()
    }

    pub(crate) fn to_behold(&self, f: F, p: u8, not: u8) -> Option<u8> {
        let asks = Asks {
            you: p,
            ..self.says(not)
        };
        let there = |i: &&u8| self.s.obj(**i).controller == p;
        (self.s.hand[p as usize].iter())
            .chain(self.s.battlefield.iter().filter(there))
            .copied()
            .find(|i| *i != not && self.fits(f, *i, &asks))
    }

    /// How many more counters of the kind are put on `i`, when any are.
    fn more_counters(&self, i: u8, kind: Counter) -> i32 {
        self.mods()
            .filter_map(|(src, m)| match m {
                Mod::MoreCounters(f, k, n) if *k == kind && self.fits(*f, i, &self.says(src)) => {
                    Some(*n)
                }
                _ => None,
            })
            .sum()
    }

    /// How often counters put on `i`, as a cost or by an effect, are doubled.
    fn doubled(&self, i: u8, as_cost: bool) -> u32 {
        self.mods()
            .filter(|(src, m)| {
                matches!(m, Mod::DoubleCounters { on, by_effect }
                    if !(as_cost && *by_effect) && self.fits(*on, i, &self.says(*src)))
            })
            .count() as u32
    }

    /// Rules 303.4c, 702.16c: whether the Aura `a`, controlled by `you`, may
    /// be attached to `x`.
    pub(crate) fn may_enchant(&self, a: u8, x: u8, you: u8) -> bool {
        let Some(f) = self.s.card(self.table, a).enchants else {
            return false;
        };
        let asks = Asks {
            you,
            ..self.says(a)
        };
        x != a && self.matches(f, x, &asks) && self.rules(x) & rule::PROTECTED == 0
    }

    pub(crate) fn attach(&mut self, i: u8, to: u8) {
        if self.s.obj(i).host == to {
            return;
        }
        self.s.stamp += 1;
        let stamp = self.s.stamp;
        let o = self.s.at(i);
        o.host = to;
        o.stamp = stamp;
        self.s.dirty = true;
    }

    // Doing things to permanents and players.

    pub(crate) fn tap(&mut self, i: u8, tapped: bool) {
        let o = self.s.at(i);
        if o.tapped == tapped || o.zone != Zone::Battlefield {
            return;
        }
        // Rule 122.1d.
        if !tapped && o.stun > 0 {
            o.stun -= 1;
            return;
        }
        o.tapped = tapped;
        self.fire(if tapped {
            Event::Taps(i)
        } else {
            Event::Untaps(i)
        });
    }

    pub(crate) fn counters(&self, i: u8, kind: Counter) -> i32 {
        let o = self.s.obj(i);
        match kind {
            Counter::P1 => o.counters,
            Counter::Stun => o.stun as i32,
            Counter::Loyalty => o.loyalty as i32,
            Counter::Own(k) if o.own.0 == k => o.own.1 as i32,
            Counter::Own(_) => 0,
        }
    }

    /// The kinds of counters on `i`, in the order a cost takes them when it
    /// may take any, and how many of each.
    pub fn any_counters(&self, i: u8) -> [(Counter, i32); 4] {
        let own = Counter::Own(self.s.obj(i).own.0);
        [Counter::Stun, Counter::P1, own, Counter::Loyalty].map(|k| (k, self.counters(i, k)))
    }

    pub(crate) fn how_many_counters(&self, i: u8) -> i32 {
        self.any_counters(i).iter().map(|x| x.1).sum()
    }

    /// Rule 122.6: an effect of `by`'s puts so many counters on `i`.
    pub(crate) fn add_counters(&mut self, i: u8, kind: Counter, n: i32, by: u8) {
        self.put_counters(i, kind, n, by, false);
    }

    /// Rules 118.1, 606.4: `by` puts them there to pay a cost.
    pub(crate) fn pay_counters(&mut self, i: u8, kind: Counter, n: i32, by: u8) {
        self.put_counters(i, kind, n, by, true);
    }

    fn put_counters(&mut self, i: u8, kind: Counter, n: i32, by: u8, as_cost: bool) {
        if n <= 0 || self.s.obj(i).zone == Zone::Nowhere {
            return;
        }
        let n = if self.s.obj(i).zone == Zone::Battlefield {
            (n + self.more_counters(i, kind)) << self.doubled(i, as_cost)
        } else {
            n
        };
        self.count(i, kind, n);
        self.s.dirty = true;
        if self.s.obj(i).zone == Zone::Battlefield {
            self.s.grew[by as usize] |= 1 << i;
            self.fire(Event::Counters(i, kind, by, n));
        }
    }

    pub(crate) fn uncounter(&mut self, i: u8, kind: Counter, n: u8) {
        let n = self.counters(i, kind).min(n as i32);
        self.count(i, kind, -n);
        self.s.dirty = true;
    }

    fn count(&mut self, i: u8, kind: Counter, n: i32) {
        let o = self.s.at(i);
        match kind {
            Counter::P1 => o.counters += n,
            Counter::Stun => o.stun = (o.stun as i32 + n) as u8,
            Counter::Loyalty => o.loyalty = (o.loyalty as i32 + n) as u16,
            Counter::Own(k) => {
                let room = o.own.1 == 0 || o.own.0 == k;
                if !room {
                    self.s.full = true;
                    return;
                }
                o.own = (k, (o.own.1 as i32 + n) as u16);
            }
        }
    }

    pub(crate) fn dealer(&self, item: &Item, t: Tgt) -> Option<Dealer> {
        use crate::look::Seen;
        match self.seen(item, t) {
            Seen::Now(i) => Some(self.dealer_now(i)),
            Seen::Was(i) => {
                let (slot, w) = self.past(i);
                Some(Dealer {
                    slot,
                    was: Some(i),
                    kw: w.kw,
                    you: w.controller,
                })
            }
            Seen::Gone => None,
        }
    }

    pub(crate) fn dealer_now(&self, i: u8) -> Dealer {
        Dealer {
            slot: i,
            was: None,
            kw: self.keywords(i),
            you: self.s.obj(i).controller,
        }
    }

    /// Rule 614 / 615: what the damage would be after what replaces or
    /// prevents it. `to`: a permanent, or a player.
    fn amount(&self, d: Dealer, to: Result<u8, u8>, n: i32, combat: bool) -> i32 {
        let sure = self.s.unpreventable;
        if let Ok(i) = to
            && !sure
        {
            let r = self.rules(i);
            let no = if combat {
                rule::NO_COMBAT_DAMAGE_TO
            } else {
                rule::NO_OTHER_DAMAGE_TO
            };
            if r & (no | rule::PROTECTED) != 0 {
                return 0;
            }
        }
        if combat && !sure && d.was.is_none() && self.rules(d.slot) & rule::NO_COMBAT_DAMAGE_BY != 0
        {
            return 0;
        }
        let (mut n, mut twice) = (n, 0);
        for (src, m) in self.mods() {
            if let Mod::DoubleDamage { by, to_opponents }
            | Mod::MoreDamage {
                by, to_opponents, ..
            } = m
            {
                let you = self.s.obj(src).controller;
                let whose = match to {
                    Ok(i) => self.s.obj(i).controller,
                    Err(p) => p,
                };
                let item = NO_ITEM;
                let asks = Asks {
                    source: src,
                    you,
                    item: &item,
                    affected: NONE,
                };
                if (!to_opponents || whose != you) && self.by(*by, d, &asks) {
                    match m {
                        Mod::MoreDamage {
                            combat: Some(c), ..
                        } if *c != combat => {}
                        Mod::MoreDamage { n: more, .. } => n += more,
                        _ => twice += 1,
                    }
                }
            }
        }
        n << twice
    }

    /// Whether `f` is about what deals the damage.
    fn by(&self, f: F, d: Dealer, asks: &Asks) -> bool {
        match d.was {
            None => self.fits(f, d.slot, asks),
            Some(past) => self.was(f, past, asks),
        }
    }

    /// Rule 120.3: damage to a permanent or a player.
    pub(crate) fn damage(&mut self, d: Dealer, to: Result<u8, u8>, n: i32, combat: bool) -> i32 {
        if n <= 0 {
            return 0;
        }
        let n = self.amount(d, to, n, combat);
        if n <= 0 {
            return 0;
        }
        self.s.dirty = true;
        if combat && d.was.is_none() {
            self.s.at(d.slot).dealt_combat_damage = true;
        }
        let what = match to {
            Ok(i) => self.s.target(i),
            Err(p) => Tgt::Player(p),
        };
        if self.s.card(self.table, d.slot).remembers_damage && (combat || to.is_ok()) {
            let x = (d.slot, self.s.obj(d.slot).generation, what);
            let len = self.s.dealt_len as usize;
            if !self.s.dealt[..len].contains(&x) {
                if len == self.s.dealt.len() {
                    self.s.full = true;
                } else {
                    self.s.dealt[len] = x;
                    self.s.dealt_len += 1;
                }
            }
        }
        match to {
            Ok(i) => {
                let types = self.looks(i).types;
                if self.s.naming {
                    // Rules 120.4a, 120.10.
                    let mut enough = i32::MAX;
                    if types & ty::CREATURE != 0 {
                        enough = self.lethal(i, d.kw);
                    }
                    if types & ty::PLANESWALKER != 0 {
                        enough = enough.min(self.s.obj(i).loyalty as i32);
                    }
                    self.s.next.excess += (n - enough).max(0);
                    self.s.next.n += n;
                }
                if self.s.listeners[25] > 0 {
                    match self.received.iter_mut().find(|x| x.0 == i) {
                        Some(x) => x.1 += n,
                        None => self.received.push((i, n)),
                    }
                }
                if types & ty::CREATURE != 0 {
                    let o = self.s.at(i);
                    o.damage += n;
                    o.deathtouched |= d.kw & kw::Deathtouch != 0;
                }
                if types & ty::PLANESWALKER != 0 {
                    let o = self.s.at(i);
                    o.loyalty = (o.loyalty as i32 - n).max(0) as u16;
                }
            }
            Err(p) => {
                self.life_down(p, n);
                self.lost[p as usize] += n;
                if !combat {
                    self.s.log[p as usize].burned += n;
                }
                self.fire(Event::Hits {
                    by: d,
                    player: p,
                    combat,
                    n,
                });
            }
        }
        if d.kw & kw::Lifelink != 0 {
            match self.linked.iter_mut().find(|x| x.0 == d.slot) {
                Some(x) => x.2 += n,
                None => self.linked.push((d.slot, d.you, n)),
            }
        }
        n
    }

    /// Follows damage dealt at the same time: a player loses life to it once
    /// (603.2c), and a source's lifelink gains life once (120.3f).
    pub(crate) fn dealt_at_once(&mut self) {
        for p in 0..2 {
            let n = std::mem::take(&mut self.lost[p as usize]);
            if n > 0 {
                self.fire(Event::Loses(p, n));
            }
        }
        for k in 0..self.linked.len() {
            let (_, p, n) = self.linked[k];
            self.gain(p, n);
        }
        self.linked.clear();
    }

    /// Then what it was dealt to triggers.
    pub(crate) fn was_dealt(&mut self) {
        for k in 0..self.received.len() {
            let (i, n) = self.received[k];
            self.fire(Event::IsDealtDamage(i, n));
        }
        self.received.clear();
    }

    /// The damage left that is lethal to `i` from a source with these
    /// keywords (702.19b, 702.2c).
    pub(crate) fn lethal(&self, i: u8, kw: u32) -> i32 {
        let left = (self.size(i).1 - self.s.obj(i).damage).max(0);
        if kw & kw::Deathtouch != 0 {
            left.min(1)
        } else {
            left
        }
    }

    /// Rule 119.9.
    pub(crate) fn gain(&mut self, p: u8, n: i32) {
        let mut n = n;
        if n <= 0 {
            return;
        }
        if !self.s.mods.is_empty() {
            let mut none = false;
            let mut more = 0;
            for (src, m) in self.mods() {
                match m {
                    Mod::NoLifeGain => none = true,
                    Mod::MoreLife(k) if self.s.obj(src).controller == p => more += k,
                    _ => {}
                }
            }
            if none {
                return;
            }
            n += more;
        }
        self.s.life[p as usize] += n;
        let log = &mut self.s.log[p as usize];
        log.gained += n;
        log.gains += 1;
        let nth = log.gains;
        self.s.dirty |= !self.s.statics.is_empty();
        self.fire(Event::Gains(p, n, nth));
    }

    pub(crate) fn lose(&mut self, p: u8, n: i32) {
        if n > 0 {
            self.life_down(p, n);
            self.fire(Event::Loses(p, n));
        }
    }

    fn life_down(&mut self, p: u8, n: i32) {
        self.s.life[p as usize] -= n;
        self.s.log[p as usize].lost += n;
        self.s.dirty = true;
        if self.s.naming {
            self.s.next.n += n;
        }
    }

    pub(crate) fn draw(&mut self, p: u8) {
        let Some(&i) = self.s.library[p as usize].last() else {
            // Rule 704.5b.
            self.s.drew_from_empty[p as usize] = true;
            self.s.dirty = true;
            return;
        };
        self.s.put(self.table, i, Zone::Hand);
        if self.s.naming {
            self.s.next.objects |= 1 << i;
            self.s.next.n += 1;
        }
        self.s.log[p as usize].draws += 1;
        self.s.drew |= 1 << p;
        if self.s.log[p as usize].draws == 1 && !self.s.mods.is_empty() {
            // Rule 702.94a: here they always reveal it.
            let miracle = self.mods().find_map(|(src, m)| match m {
                Mod::Miracle(f, card)
                    if self.s.obj(src).controller == p && self.fits(*f, i, &self.says(src)) =>
                {
                    Some(*card)
                }
                _ => None,
            });
            if let Some(card) = miracle {
                self.trigger_by_hand(card, i, p);
            }
        }
        self.fire(Event::Draws(p, self.s.log[p as usize].draws));
    }

    /// Discards these cards of `p`'s, because of something `by` controls.
    pub(crate) fn discard(&mut self, p: u8, these: &[u8], by: u8) {
        for &i in these {
            if by != p && self.s.card(self.table, i).rules & rule::ENTERS_IF_DISCARDED != 0 {
                self.s.entering.push(i);
            } else {
                self.send(&[i], Zone::Graveyard);
            }
            self.s.log[p as usize].discards += 1;
            self.fire(Event::Discards(p, i));
            // Its ability is only looked for in a graveyard.
            let card = self.s.card(self.table, i);
            self.s.full |= self.s.obj(i).zone != Zone::Graveyard
                && card.triggered.iter().any(|t| t.when == When::IsDiscarded);
        }
    }

    /// Whether player `p` can't be the target of `by`'s spells and abilities
    /// (702.11c).
    pub(crate) fn player_hexproof(&self, p: u8, by: u8) -> bool {
        p != by
            && self
                .mods()
                .any(|(src, m)| *m == Mod::PlayerHexproof && self.s.obj(src).controller == p)
    }
}
