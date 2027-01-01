//! What objects are now, which ones a filter is about, and how much.
use crate::cards::*;
use crate::play::Game;
use crate::state::*;

/// Who asks: the source of the ability, who controls it, and the spell or
/// ability itself.
#[derive(Copy, Clone)]
pub(crate) struct Asks<'b> {
    pub source: u8,
    pub you: u8,
    pub item: &'b Item,
    /// What the effect is being applied to.
    pub affected: u8,
}

/// An object as it is, as it last was on the battlefield, or neither.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) enum Seen {
    Now(u8),
    Was(Past),
    Gone,
}

/// Where what an object was is kept: with its slot, or in `State::older`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) enum Past {
    Slot(u8),
    Older(u8),
}

/// The changes effects make to an object, oldest first: timestamp, number,
/// and the object whose static ability it is.
type Changes = ([(u16, u16, u8); 24], usize);

impl<'a> Game<'a> {
    pub(crate) fn asks<'b>(&self, item: &'b Item) -> Asks<'b> {
        Asks {
            source: item.source,
            you: item.controller,
            item,
            affected: NONE,
        }
    }

    /// As a static ability of `source` asks.
    pub(crate) fn says(&self, source: u8) -> Asks<'static> {
        const NOTHING: &Item = &NO_ITEM;
        Asks {
            source,
            you: self.s.obj(source).controller,
            item: NOTHING,
            affected: NONE,
        }
    }

    // What objects are (613).

    /// The static abilities on the battlefield of the cards whose do any of
    /// `what`, with what has them.
    #[inline]
    fn statics(&self, what: u16) -> impl Iterator<Item = (u8, &'a Static)> {
        let all: &[u8] = if self.s.does & what != 0 {
            &self.s.statics
        } else {
            &[]
        };
        all.iter().flat_map(move |&src| {
            let card = self.s.card(self.table, src);
            let some: &'a [Static] = if card.does & what != 0 {
                &card.statics
            } else {
                &[]
            };
            some.iter().map(move |st| (src, st))
        })
    }

    /// `kinds`: those that change types, colours or the name, or the others.
    fn changes(&self, i: u8, kinds: bool) -> Changes {
        let mut out: Changes = ([(0, 0, NONE); 24], 0);
        let about = |c: &Change| c.of_kind() == kinds || !kinds && c.gives();
        let mut add = |stamp: u16, n: u16, by: u8| {
            if out.1 < out.0.len() {
                out.0[out.1] = (stamp, n, by);
                out.1 += 1;
            } else {
                self.no_room();
            }
        };
        let o = self.s.obj(i);
        let own = o.except.into_iter().map(|n| (0, n));
        let own = own.chain([(o.stamp, o.entered_as())]);
        let lasting = self.s.lasting[..self.s.lasting_len as usize].iter();
        let lasting = lasting.filter(|l| l.on & (1 << i) != 0);
        for (stamp, n) in own.chain(lasting.map(|l| (l.stamp, l.change))) {
            if n != 0 && about(&self.table.changes[n as usize]) {
                add(stamp, n, NONE);
            }
        }
        if o.zone == Zone::Battlefield {
            for (src, st) in self.statics(if kinds { does::KIND } else { does::GIVES }) {
                let Some(n) = st.change else { continue };
                let change = &self.table.changes[n as usize];
                // Rule 613.6: what changes types or colours has begun to apply
                // by the time its source loses its abilities.
                let may_be_lost = !change.lose_abilities && !change.of_kind();
                if about(change) && self.applies(st, src, i, may_be_lost) {
                    add(self.s.obj(src).stamp, n, src);
                }
            }
        }
        let n = out.1;
        out.0[..n].sort_by_key(|x| x.0);
        out
    }

    /// Whether the static ability `st` of `src` applies to `i`.
    fn applies(&self, st: &Static, src: u8, i: u8, may_be_lost: bool) -> bool {
        // Most often it's about the source itself, or what it's attached to.
        let f = &self.table.filters[st.filter as usize];
        if f.is & is::HOST != 0 && self.s.obj(src).host != i || f.is & is::ITSELF != 0 && src != i {
            return false;
        }
        let asks = self.says(src);
        (st.condition.is_none_or(|c| self.holds(c, &asks)))
            && self.matches(st.filter, i, &asks)
            && !(may_be_lost && self.lost(src).is_some())
    }

    /// Whether effects may make `i` something else than its card, those of
    /// static abilities that do any of `what`.
    fn changed(&self, i: u8, what: u16) -> bool {
        let o = self.s.obj(i);
        let own = o.except != [0; 2] || o.enters_as != 0;
        // Most of the time there's nothing to look at.
        if own || self.s.lasting_len == 0 && self.s.does & what == 0 {
            return own;
        }
        let lasting = &self.s.lasting[..self.s.lasting_len as usize];
        lasting.iter().any(|l| l.on & (1 << i) != 0)
            || o.zone == Zone::Battlefield
                && self.statics(what).any(|(src, st)| {
                    if st.change.is_none() && st.kw == 0 {
                        return false;
                    }
                    let f = &self.table.filters[st.filter as usize];
                    let by = self.s.obj(src);
                    (f.is & is::ITSELF == 0 || src == i)
                        && (f.is & is::HOST == 0 || by.host == i)
                        && match f.controller {
                            Who::You => o.controller == by.controller,
                            Who::Opponent => o.controller != by.controller,
                            _ => true,
                        }
                })
    }

    pub fn looks(&self, i: u8) -> Looks {
        let c = self.s.card(self.table, i);
        let mut k = Looks {
            subtypes: c.subtypes,
            name: c.name_id,
            types: c.types,
            supers: c.supers,
            colors: c.colors,
        };
        // Rule 702.73a.
        if c.kw & kw::Changeling != 0 {
            k.subtypes |= self.table.creature_types();
        }
        if self.changed(i, does::KIND) {
            self.looks_changed(i, k)
        } else {
            k
        }
    }

    /// `k` with what changes it.
    #[inline(never)]
    fn looks_changed(&self, i: u8, mut k: Looks) -> Looks {
        let creatures = self.table.creature_types();
        let (all, n) = self.changes(i, true);
        let had = k.subtypes;
        let mut fits = false;
        for &(_, n, by) in &all[..n] {
            let c = &self.table.changes[n as usize];
            k.types = c.set_types.unwrap_or(k.types) | c.add_types;
            if let Some(new) = c.set_subtypes {
                // Rule 205.1a: they replace those of the same kind.
                for of in self.table.subtypes_of {
                    if new & of != 0 {
                        k.subtypes &= !of;
                    }
                }
                k.subtypes |= new;
            }
            if c.all_creature_types {
                k.subtypes |= creatures;
            }
            k.subtypes |= c.add_subtypes;
            if c.chosen_type && by != NONE && self.s.obj(by).chosen != UNCHOSEN {
                k.subtypes |= 1 << self.s.obj(by).chosen;
            }
            fits |= c.set_types.is_some();
            k.colors = c.set_colors.unwrap_or(k.colors);
            k.name = c.set_name.unwrap_or(k.name);
        }
        if fits || k.subtypes & !had != 0 {
            // Rules 205.1a, 205.3d: a subtype goes with its card type, for as
            // long as it hasn't that type.
            let of = self.table.subtypes_of.iter().enumerate();
            let its = of.filter(|(bit, _)| k.types >> bit & 1 != 0);
            k.subtypes &= its.fold(0, |all, (_, of)| all | of);
        }
        k
    }

    pub fn is_a(&self, i: u8, types: u8) -> bool {
        self.looks(i).types & types != 0
    }

    pub fn is_creature(&self, i: u8) -> bool {
        self.is_a(i, ty::CREATURE)
    }

    /// The timestamp of what made `i` lose its abilities, if anything did.
    pub(crate) fn lost(&self, i: u8) -> Option<u16> {
        if self.table.losers == 0 || !self.changed(i, does::LOSES) {
            return None;
        }
        let mut lost = None;
        let mut by = |stamp: u16, n: u16| {
            if self.table.changes[n as usize].lose_abilities {
                lost = lost.max(Some(stamp));
            }
        };
        // As it was made or entered: what follows it gives it more.
        let o = self.s.obj(i);
        o.except.into_iter().for_each(|n| by(0, n));
        by(o.stamp, o.entered_as());
        for l in &self.s.lasting[..self.s.lasting_len as usize] {
            if l.on & (1 << i) != 0 {
                by(l.stamp, l.change);
            }
        }
        for (src, st) in self.statics(does::LOSES) {
            if let Some(n) = st.change
                && self.table.changes[n as usize].lose_abilities
                && self.applies(st, src, i, false)
            {
                by(self.s.obj(src).stamp, n);
            }
        }
        lost
    }

    pub fn keywords(&self, i: u8) -> u32 {
        let o = self.s.obj(i);
        let mut k = self.s.card(self.table, i).kw;
        if o.hasty {
            k |= kw::Haste;
        }
        if !self.changed(i, does::GIVES | does::KEYWORDS) {
            return k;
        }
        let lost = self.lost(i);
        if lost.is_some() {
            k = 0;
        }
        let since = lost.unwrap_or(0);
        let (all, n) = self.changes(i, false);
        for &(stamp, n, _) in &all[..n] {
            if stamp >= since {
                k |= self.table.changes[n as usize].kw;
            }
        }
        if o.zone == Zone::Battlefield {
            for (src, st) in self.statics(does::KEYWORDS) {
                if st.kw & !k != 0
                    && self.s.obj(src).stamp >= since
                    && self.applies(st, src, i, true)
                {
                    k |= st.kw;
                }
            }
        }
        k
    }

    pub fn has(&self, i: u8, k: u32) -> bool {
        self.keywords(i) & k != 0
    }

    /// What else holds of `i`: by its text, by static abilities, or this turn.
    pub fn rules(&self, i: u8) -> u32 {
        let o = self.s.obj(i);
        let own = self.s.card(self.table, i).rules;
        let mut r = o.rules;
        if own != 0 && self.lost(i).is_none() {
            r |= own;
        }
        if o.zone == Zone::Battlefield {
            for (src, st) in self.statics(does::RULES) {
                if st.rules & !r & !rule::NO_ACTIVATING != 0 && self.applies(st, src, i, true) {
                    r |= st.rules;
                }
            }
        }
        r
    }

    /// The cards whose abilities `i` has, itself or by what an effect gives
    /// it, each with the object that gives it: all of those that have some of
    /// `kind`, as `Card::has_any` takes it, and maybe others.
    pub fn holders(&self, i: u8, kind: u16, mut f: impl FnMut(u16, u8)) {
        let o = self.s.obj(i);
        let own = o.card;
        let has = |card: u16| self.table.cards[card as usize].has_any(kind);
        let given = |n: u16| has(self.table.changes[n as usize].holder);
        let lasting = &self.s.lasting[..self.s.lasting_len as usize];
        if !(self.s.does & kind != 0
            || o.except.into_iter().any(given)
            || given(o.entered_as())
            || lasting
                .iter()
                .any(|l| l.on & (1 << i) != 0 && given(l.change)))
        {
            // Nothing gives it any, which is so most of the time.
            if has(own) && self.lost(i).is_none() {
                f(own, NONE);
            }
            return;
        }
        if !self.changed(i, does::GIVES) {
            return f(own, NONE);
        }
        let lost = self.lost(i);
        if lost.is_none() {
            f(own, NONE);
        }
        let since = lost.unwrap_or(0);
        let (all, n) = self.changes(i, false);
        for &(stamp, n, by) in &all[..n] {
            let holder = self.table.changes[n as usize].holder;
            if holder != 0 && stamp >= since {
                f(holder, by);
            }
        }
    }

    /// Its power and toughness for what counts them: a permanent that's no
    /// creature has none (208.3).
    fn strength_of(&self, i: u8) -> (i32, i32) {
        if self.s.obj(i).zone == Zone::Battlefield && !self.is_creature(i) {
            return (0, 0);
        }
        self.size(i)
    }

    /// Rules 613.4a-c: power and toughness.
    pub fn size(&self, i: u8) -> (i32, i32) {
        let (o, c) = (self.s.obj(i), self.s.card(self.table, i));
        let (mut p, mut t) = (c.power, c.toughness);
        if let Some((a, b)) = c.sized
            && self.lost(i).is_none()
        {
            let asks = self.says(i);
            (p, t) = (self.num(a, &asks), self.num(b, &asks));
        }
        if self.changed(i, does::GIVES) {
            let (all, n) = self.changes(i, false);
            let mut plus = (0, 0);
            for &(stamp, n, _) in &all[..n] {
                let c = &self.table.changes[n as usize];
                (p, t) = c.size.unwrap_or((p, t));
                if n == self.table.sizes {
                    let l = &self.s.lasting[..self.s.lasting_len as usize];
                    let l = l.iter().find(|l| (l.stamp, l.change) == (stamp, n));
                    (p, t) = l.map_or((p, t), |l| (l.size.0 as i32, l.size.1 as i32));
                }
                plus = (plus.0 + c.plus.0, plus.1 + c.plus.1);
            }
            (p, t) = (p + plus.0, t + plus.1);
        }
        // Rule 122.1a.
        let fewer = if o.own.0 == MINUS { o.own.1 as i32 } else { 0 };
        p += o.counters - fewer + o.power + self.honed(i);
        t += o.counters - fewer + o.toughness;
        if o.zone == Zone::Battlefield {
            for (src, st) in self.statics(does::SIZE) {
                if (st.power, st.toughness) != (Num::Fixed(0), Num::Fixed(0))
                    && self.applies(st, src, i, true)
                {
                    let asks = Asks {
                        affected: i,
                        ..self.says(src)
                    };
                    p += self.num(st.power, &asks);
                    t += self.num(st.toughness, &asks);
                }
            }
        }
        (p, t)
    }

    /// Rule 122.1j: the hone counters on Equipment attached to `i`.
    fn honed(&self, i: u8) -> i32 {
        let Some(hone) = self.table.hone else {
            return 0;
        };
        let on = |e: &&u8| {
            let o = self.s.obj(**e);
            o.host == i && o.own.0 == hone && self.s.card(self.table, **e).enchants.is_none()
        };
        let all = self.s.battlefield.iter().filter(on);
        all.map(|e| self.s.obj(*e).own.1 as i32).sum()
    }

    /// Rules 202.3b, 202.3e.
    pub(crate) fn mana_value(&self, i: u8) -> i32 {
        let (o, c) = (self.s.obj(i), self.s.card(self.table, i));
        let x = if o.zone == Zone::Stack { o.x } else { 0 };
        c.cost.total as i32 + c.cost.x as i32 * x as i32
    }

    // Which objects.

    pub(crate) fn is_who(&self, w: Who, p: u8, asks: &Asks) -> bool {
        match w {
            Who::Any => true,
            Who::You => p == asks.you,
            Who::Opponent => p != asks.you,
            Who::Target(n) => asks.item.targets[n as usize] == Tgt::Player(p),
            Who::That => self.s.that == p,
            Who::Triggering => asks.item.about == p,
            Who::DealtDamage => self.s.dealt[..self.s.dealt_len as usize].contains(&(
                asks.source,
                self.s.obj(asks.source).generation,
                Tgt::Player(p),
            )),
        }
    }

    /// Whether `i` is what `f` is about.
    pub(crate) fn matches(&self, f: F, i: u8, asks: &Asks) -> bool {
        let zone = self.table.filters[f as usize].zone;
        let here = self.s.obj(i).zone;
        let same = match zone {
            In::Any => here != Zone::Nowhere,
            In::Battlefield => here == Zone::Battlefield,
            In::Stack => here == Zone::Stack,
            In::Graveyard => here == Zone::Graveyard,
            In::Hand => here == Zone::Hand,
            In::Library => here == Zone::Library,
            In::Exile => here == Zone::Exile,
        };
        same && self.fits(f, i, asks)
    }

    /// The same, whichever zone it's in.
    pub(crate) fn fits(&self, f: F, i: u8, asks: &Asks) -> bool {
        self.fits_as(f, i, asks, None)
    }

    /// The same of a spell being cast: `cast` has its targets and its {X}, as
    /// far as they're chosen (601.2f).
    pub(crate) fn fits_as(&self, f: F, i: u8, asks: &Asks, cast: Option<&Item>) -> bool {
        let f = &self.table.filters[f as usize];
        let o = self.s.obj(i);
        self.is_who(f.controller, o.controller, asks)
            && (f.owner == Who::Any || self.is_who(f.owner, o.owner, asks))
            && (f.is | f.isnt == 0 || {
                let known = self.relations(f.is | f.isnt, i, asks);
                known & f.is == f.is && known & f.isnt == 0
            })
            && f.own.is_none_or(|k| o.own.0 == k && o.own.1 > 0)
            && ((f.types | f.not_types | f.supers | f.not_supers | f.colors | f.not_colors) == 0
                && f.subtypes | f.not_subtypes == 0
                && f.name.is_none()
                || looks_like(f, &self.looks(i)))
            && (f.kw | f.not_kw == 0 || {
                let k = self.keywords(i);
                k & f.kw == f.kw && k & f.not_kw == 0
            })
            && f.attacks.is_none_or(|(w, theirs)| match o.attacking {
                PLAYER => self.is_who(w, 1 - self.s.active, asks),
                NONE | GONE => false,
                x => theirs && self.is_who(w, self.s.obj(x).controller, asks),
            })
            && (f.targets.is_none() && f.targets_player.is_none()
                || match cast {
                    Some(x) => self.is_aimed(f, x, asks),
                    None => (self.s.stack.iter())
                        .filter(|x| x.kind == Kind::Spell && x.source == i)
                        .any(|x| self.is_aimed(f, x, asks)),
                })
            && (f.power == SAME.power && f.toughness == SAME.toughness || {
                let (p, t) = self.size(i);
                (f.power.0..=f.power.1).contains(&p) && (f.toughness.0..=f.toughness.1).contains(&t)
            })
            && (f.mana_value == SAME.mana_value && f.mana_value_of == (None, None) || {
                let x = cast.map_or(0, |x| x.x as i32);
                let n = self.mana_value(i) + self.s.card(self.table, i).cost.x as i32 * x;
                (f.mana_value.0..=f.mana_value.1).contains(&n)
                    && f.mana_value_of.0.is_none_or(|m| n >= self.num(m, asks))
                    && f.mana_value_of.1.is_none_or(|m| n <= self.num(m, asks))
            })
            && (f.any_of.1 == 0
                || (0..f.any_of.1 as u16).any(|k| {
                    let k = f.any_of.0 + k;
                    // "Spell or creature": what tells them apart is the zone.
                    match f.zone {
                        In::Any => self.matches(k, i, asks),
                        _ => self.fits_as(k, i, asks, cast),
                    }
                }))
    }

    /// Whether a spell has targets such as `f` asks for.
    fn is_aimed(&self, f: &Filter, spell: &Item, asks: &Asks) -> bool {
        let one = |g: F| {
            (spell.chosen().iter())
                .any(|t| self.s.found(*t).is_some_and(|i| self.matches(g, i, asks)))
        };
        let player = |w: Who| {
            (spell.chosen().iter()).any(|t| matches!(*t, Tgt::Player(p) if self.is_who(w, p, asks)))
        };
        f.targets.is_none_or(one) && f.targets_player.is_none_or(player)
    }

    /// Which of these are true of `i` (`cards::is`).
    fn relations(&self, asked: u32, i: u8, asks: &Asks) -> u32 {
        let o = self.s.obj(i);
        let source = self.s.obj(asks.source);
        let mut out = 0;
        let mut bits = asked;
        while bits != 0 {
            let bit = bits.isolate_lowest_one();
            bits &= !bit;
            let yes = match bit {
                is::ITSELF => {
                    i == asks.source
                        && (asks.item.source == NONE
                            || self
                                .found(asks.item, Tgt::Object(i, asks.item.generation))
                                .is_some())
                }
                is::TAPPED => o.tapped,
                is::ATTACKING => o.attacking != NONE,
                is::IN_COMBAT => o.attacking != NONE || o.blocking != NONE,
                is::TOKEN => o.token,
                is::HOST => self.host(asks) == self.s.target(i),
                is::CHOSEN_TYPE => {
                    let k = self.chosen(asks);
                    k != UNCHOSEN && self.looks(i).subtypes >> k & 1 != 0
                }
                is::CHOSEN_COLOR => {
                    let k = self.chosen(asks);
                    k != UNCHOSEN && self.looks(i).colors >> k & 1 != 0
                }
                is::CHOSEN_NAME => self.looks(i).name == self.chosen(asks),
                is::NAMED => self.s.named.objects >> i & 1 != 0,
                is::AFFECTED => i == asks.affected,
                is::TARGETS_IT => self
                    .s
                    .stack
                    .iter()
                    .filter(|x| x.kind == Kind::Spell && x.source == i)
                    .any(|x| x.chosen().contains(&self.s.target(asks.source))),
                is::DAMAGED_BY_IT => self.s.dealt[..self.s.dealt_len as usize].contains(&(
                    asks.source,
                    source.generation,
                    self.s.target(i),
                )),
                is::SINGLE_TARGET => self
                    .s
                    .stack
                    .iter()
                    .any(|x| x.kind == Kind::Spell && x.source == i && self.single_target(x)),
                is::NEW_HERE => o.since == self.s.turn,
                is::GRANTER => i == asks.item.granter,
                is::P1_COUNTER => o.counters > 0,
                is::FROM_HAND => match o.zone {
                    Zone::Stack | Zone::Battlefield => o.from_hand,
                    zone => zone == Zone::Hand,
                },
                // Rules 723.3a, 723.3d.
                is::PREPARED => match o.zone {
                    Zone::Battlefield => o.prepared != NONE,
                    _ => self.s.card(self.table, i).prepare_spell,
                },
                is::DEALT_COMBAT_DAMAGE => o.dealt_combat_damage,
                is::HELD => source.held == self.s.target(i) || o.held == self.s.target(asks.source),
                is::TOUGHER => {
                    let (p, t) = self.size(i);
                    t > p
                }
                is::ATTACKED => o.attacked,
                is::HAS_X => self.s.card(self.table, i).cost.x > 0,
                is::ANY_COUNTER => self.how_many_counters(i) > 0,
                is::MULTICOLORED => self.looks(i).colors.count_ones() > 1,
                is::TRIGGERING => self.found(asks.item, asks.item.triggering) == Some(i),
                is::TARGET => self.found(asks.item, asks.item.targets[0]) == Some(i),
                is::NAMED_AS_TARGET => match self.seen(asks.item, asks.item.targets[0]) {
                    Seen::Now(t) => self.looks(t).name == self.looks(i).name,
                    Seen::Was(t) => self.past(t).1.looks.name == self.looks(i).name,
                    Seen::Gone => false,
                },
                _ => self.s.library[o.owner as usize].last() == Some(&i),
            };
            if yes {
                out |= bit;
            }
        }
        out
    }

    /// Whether what has left was what `f` is about, where it was (608.2h).
    pub(crate) fn was(&self, f: F, past: Past, asks: &Asks) -> bool {
        let f = &self.table.filters[f as usize];
        let (i, w) = self.past(past);
        let chosen = match f.is | f.isnt {
            x if x & (is::CHOSEN_TYPE | is::CHOSEN_COLOR) != 0 => self.chosen(asks),
            _ => UNCHOSEN,
        };
        let state = [
            (is::ITSELF, i == asks.source),
            (is::HAS_X, self.s.card(self.table, i).cost.x > 0),
            (is::ANY_COUNTER, w.counters > 0 || w.own.1 > 0 || w.stun > 0),
            (is::MULTICOLORED, w.looks.colors.count_ones() > 1),
            (
                is::CHOSEN_TYPE,
                chosen != UNCHOSEN && w.looks.subtypes >> chosen & 1 != 0,
            ),
            (
                is::CHOSEN_COLOR,
                chosen != UNCHOSEN && w.looks.colors >> chosen & 1 != 0,
            ),
        ];
        let state = state
            .iter()
            .fold(w.is, |m, x| m | if x.1 { x.0 } else { 0 });
        let n = w.mana_value as i32;
        let there = match f.zone {
            In::Any => true,
            In::Battlefield => w.zone == Zone::Battlefield,
            In::Stack => w.zone == Zone::Stack,
            _ => false,
        };
        there
            && self.is_who(f.controller, w.controller, asks)
            && self.is_who(f.owner, self.s.obj(i).owner, asks)
            && state & f.is == f.is
            && state & f.isnt == 0
            && f.attacks.is_none()
            && f.own.is_none_or(|k| w.own.0 == k && w.own.1 > 0)
            && looks_like(f, &w.looks)
            && w.kw & f.kw == f.kw
            && w.kw & f.not_kw == 0
            && (f.power.0..=f.power.1).contains(&w.power)
            && (f.toughness.0..=f.toughness.1).contains(&w.toughness)
            && (f.mana_value.0..=f.mana_value.1).contains(&n)
            && f.mana_value_of.0.is_none_or(|m| n >= self.num(m, asks))
            && f.mana_value_of.1.is_none_or(|m| n <= self.num(m, asks))
            && (f.any_of.1 == 0
                || (0..f.any_of.1 as u16).any(|k| self.was(f.any_of.0 + k, past, asks)))
    }

    /// Each object `f` is about, in their order.
    pub(crate) fn each(&self, f: F, asks: &Asks, mut out: impl FnMut(u8)) {
        let s = &self.s;
        let mut on = |list: &[u8]| {
            for &i in list {
                if self.fits(f, i, asks) {
                    out(i);
                }
            }
        };
        let filter = &self.table.filters[f as usize];
        match filter.zone {
            In::Battlefield => on(&s.battlefield),
            In::Graveyard => s.graveyard.iter().for_each(|l| on(l)),
            In::Hand => s.hand.iter().for_each(|l| on(l)),
            In::Library => s.library.iter().for_each(|l| on(l)),
            In::Exile => on(&s.exile),
            In::Stack => {
                for x in s.stack.iter().filter(|x| x.kind == Kind::Spell) {
                    on(&[x.source]);
                }
            }
            // Wherever it went.
            In::Any if filter.is & is::NAMED != 0 => {
                (0..OBJECTS as u8).for_each(|i| on(&[i]));
            }
            In::Any => {
                on(&s.battlefield);
                s.graveyard.iter().for_each(|l| on(l));
                let parts = &self.table.filters[filter.any_of.0 as usize..];
                let library = |f: &Filter| f.zone == In::Library;
                if parts[..filter.any_of.1 as usize].iter().any(library) {
                    s.library.iter().for_each(|l| on(l));
                }
            }
        }
    }

    /// The object `t` names, if it's still that one, or where it went: one
    /// that an ability triggered on as it left the battlefield, or that this
    /// effect moved (400.7).
    pub(crate) fn found(&self, item: &Item, t: Tgt) -> Option<u8> {
        match t {
            Tgt::Object(i, g) => {
                let now = self.s.obj(i).generation;
                // Chosen as two targets, it's gone from where the other one is.
                let once = || item.chosen().iter().filter(|x| **x == t).count() < 2;
                let moved = self.s.moved >> i & 1 != 0 && once();
                // It may have died, and come back by this very effect.
                let follows = item.looks_back as u8 + moved as u8;
                // Rule 111.7: a token goes nowhere.
                let gone = self.s.obj(i).zone == Zone::Nowhere;
                (!gone && now.wrapping_sub(g) <= follows).then_some(i)
            }
            _ => None,
        }
    }

    /// Rule 608.2h.
    pub(crate) fn seen(&self, item: &Item, t: Tgt) -> Seen {
        let Tgt::Object(i, g) = t else {
            return Seen::Gone;
        };
        let o = self.s.obj(i);
        if o.generation == g {
            Seen::Now(i)
        } else if o.was.generation == g {
            Seen::Was(Past::Slot(i))
        } else if self.found(item, t).is_some() {
            Seen::Now(i)
        } else {
            let older = |x: &(u8, Was)| x.0 == i && x.1.generation == g;
            match self.s.older.iter().position(older) {
                Some(k) => Seen::Was(Past::Older(k as u8)),
                None => Seen::Gone,
            }
        }
    }

    pub(crate) fn past(&self, at: Past) -> (u8, &Was) {
        match at {
            Past::Slot(i) => (i, &self.s.obj(i).was),
            Past::Older(k) => {
                let (i, w) = &self.s.older[k as usize];
                (*i, w)
            }
        }
    }

    /// How the source was cast, whether or not it's still there (608.2h).
    fn came(&self, asks: &Asks) -> Came {
        match self.seen(asks.item, self.who_is(One::This, asks)) {
            Seen::Was(t) => self.past(t).1.came,
            _ => self.s.obj(asks.source).came(),
        }
    }

    /// What it took to cast `one`, wherever it is now.
    fn paid(&self, one: One, asks: &Asks) -> Paid {
        let Tgt::Object(i, g) = self.who_is(one, asks) else {
            return Paid::default();
        };
        let o = self.s.obj(i);
        let there = matches!(o.zone, Zone::Stack | Zone::Battlefield);
        if o.generation == g && there || o.generation == g.wrapping_add(1) {
            self.s.paid[i as usize]
        } else {
            Paid::default()
        }
    }

    /// What was chosen for the source as it entered, whether or not it's still
    /// there (608.2h).
    fn chosen(&self, asks: &Asks) -> u16 {
        match self.seen(asks.item, self.who_is(One::This, asks)) {
            Seen::Was(t) => self.past(t).1.chosen,
            _ => self.s.obj(asks.source).chosen,
        }
    }

    /// What the source is attached to, or was as it left the battlefield
    /// (608.2h).
    fn host(&self, asks: &Asks) -> Tgt {
        let host = match self.seen(asks.item, self.who_is(One::This, asks)) {
            Seen::Was(t) => return self.past(t).1.host,
            _ => self.s.obj(asks.source).host,
        };
        match host {
            NONE => Tgt::None,
            i => self.s.target(i),
        }
    }

    pub(crate) fn who_is(&self, one: One, asks: &Asks) -> Tgt {
        let item = asks.item;
        match one {
            One::This if item.source == NONE => self.s.target(asks.source),
            One::This => Tgt::Object(item.source, item.generation),
            One::Target(n) => item.targets[n as usize],
            One::Triggering => item.triggering,
            One::Paid => item.paid,
            One::Affected => match asks.affected {
                NONE => Tgt::None,
                i => self.s.target(i),
            },
            One::Named => match self.s.named.objects {
                0 => Tgt::None,
                set => {
                    let i = set.trailing_zeros() as u8;
                    let o = self.s.obj(i);
                    // As it last was, if it left the battlefield.
                    let left = o.was.generation;
                    let left = left != 0 && left.wrapping_add(1) == o.generation;
                    if left && !self.s.named.chosen {
                        Tgt::Object(i, o.was.generation)
                    } else {
                        self.s.target(i)
                    }
                }
            },
        }
    }

    // How much.

    /// How much "+X" or "-X" changes a power or toughness: an X read off what
    /// there is, a power, is 0 when it's negative (107.1b), unless that
    /// doubles what it's added to.
    pub(crate) fn change_by(&self, n: Num, asks: &Asks) -> i32 {
        match n {
            Num::Times(x, times) => self.change_by(self.table.nums[x as usize], asks) * times,
            Num::Power(One::Affected) | Num::Toughness(One::Affected) => self.num(n, asks),
            Num::Power(_) | Num::Toughness(_) | Num::TotalPower(_) => self.num(n, asks).max(0),
            _ => self.num(n, asks),
        }
    }

    pub(crate) fn num(&self, n: Num, asks: &Asks) -> i32 {
        let of = |one: One| self.seen(asks.item, self.who_is(one, asks));
        match n {
            Num::Fixed(n) => n,
            Num::X => asks.item.x as i32,
            Num::Event => asks.item.amount,
            Num::Listings => {
                let t = self.s.target(asks.affected);
                asks.item.chosen().iter().filter(|x| **x == t).count() as i32
            }
            Num::Count(f) => {
                let mut n = 0;
                self.each(f, asks, |_| n += 1);
                n
            }
            Num::TotalPower(f) => {
                let mut n = 0;
                self.each(f, asks, |i| n += self.strength_of(i).0);
                n
            }
            Num::TotalToughness(f) => {
                let mut n = 0;
                self.each(f, asks, |i| n += self.size(i).1);
                n
            }
            Num::GreatestPower(f) => {
                let mut n = 0;
                self.each(f, asks, |i| n = n.max(self.strength_of(i).0));
                n
            }
            Num::GreatestToughness(f) => {
                let mut n = 0;
                self.each(f, asks, |i| n = n.max(self.strength_of(i).1));
                n
            }
            Num::GreatestManaValue(f) => {
                let mut n = 0;
                self.each(f, asks, |i| n = n.max(self.mana_value(i)));
                n
            }
            Num::DistinctPowers(f) => {
                let mut seen = 0u128;
                self.each(f, asks, |i| {
                    seen |= 1 << (self.size(i).0 + 32).clamp(0, 127);
                });
                seen.count_ones() as i32
            }
            Num::BasicLandTypes(f) => {
                let mut all = 0;
                self.each(f, asks, |i| all |= self.looks(i).subtypes);
                (all & self.table.basic_types).count_ones() as i32
            }
            Num::CardTypes(f) => {
                let mut all = 0;
                self.each(f, asks, |i| all |= self.looks(i).types);
                all.count_ones() as i32
            }
            Num::DistinctColors(f) => {
                let mut all = 0;
                self.each(f, asks, |i| all |= self.looks(i).colors);
                all.count_ones() as i32
            }
            Num::PlaneswalkerTypes(f) => {
                let mut all = 0;
                self.each(f, asks, |i| all |= self.looks(i).subtypes);
                let of = self.table.subtypes_of[ty::PLANESWALKER.trailing_zeros() as usize];
                (all & of).count_ones() as i32
            }
            Num::Exiled => self.s.exiled as i32,
            Num::TotalCounters(f, kind) => {
                let mut n = 0;
                self.each(f, asks, |i| n += self.counters(i, kind));
                n
            }
            Num::DistinctNames(f) => {
                let mut seen = [0u16; 64];
                let mut n = 0;
                self.each(f, asks, |i| {
                    let name = self.looks(i).name;
                    if seen[..n].contains(&name) {
                    } else if n < seen.len() {
                        seen[n] = name;
                        n += 1;
                    } else {
                        self.no_room();
                    }
                });
                n as i32
            }
            Num::DistinctManaValues(f) => {
                let mut seen = 0u64;
                self.each(f, asks, |i| seen |= 1 << self.mana_value(i).min(63));
                seen.count_ones() as i32
            }
            Num::Power(one) => match of(one) {
                Seen::Now(i) => self.strength_of(i).0,
                Seen::Was(i) => self.past(i).1.power,
                Seen::Gone => 0,
            },
            Num::Toughness(one) => match of(one) {
                Seen::Now(i) => self.strength_of(i).1,
                Seen::Was(i) => self.past(i).1.toughness,
                Seen::Gone => 0,
            },
            Num::ManaValue(one) => match (of(one), self.who_is(one, asks)) {
                (Seen::Now(i), _) => self.mana_value(i),
                (Seen::Was(i), _) => self.past(i).1.mana_value as i32,
                (_, Tgt::Object(i, _)) => self.s.card(self.table, i).cost.total as i32,
                _ => 0,
            },
            Num::CardManaValue(one) => match self.who_is(one, asks) {
                Tgt::Object(i, _) => self.s.card(self.table, i).cost.total as i32,
                _ => 0,
            },
            Num::Spent(one) => self.paid(one, asks).mana as i32,
            Num::Hues(one) => self.paid(one, asks).hues.count_ones() as i32,
            Num::CastBefore(one) => self.paid(one, asks).nth as i32,
            Num::XOf(one) => self.paid(one, asks).x as i32,
            Num::Colors(one) => match (of(one), self.who_is(one, asks)) {
                (Seen::Now(i), _) => self.looks(i).colors.count_ones() as i32,
                (_, Tgt::Object(i, _)) => self.s.card(self.table, i).colors.count_ones() as i32,
                _ => 0,
            },
            Num::Counters(one, kind) => {
                let (p1, own, loyalty) = match of(one) {
                    Seen::Now(i) => {
                        let o = self.s.obj(i);
                        (o.counters, o.own, o.loyalty)
                    }
                    Seen::Was(i) => {
                        let w = self.past(i).1;
                        (w.counters, w.own, 0)
                    }
                    Seen::Gone => (0, (0, 0), 0),
                };
                match kind {
                    Counter::P1 => p1,
                    Counter::Own(k) if own.0 == k => own.1 as i32,
                    Counter::Loyalty => loyalty as i32,
                    Counter::Own(_) | Counter::Stun => 0,
                }
            }
            Num::Life(sel) => (0..2)
                .find(|p| self.names(sel, *p, asks))
                .map_or(0, |p| self.s.life[p as usize]),
            Num::LifeOverStart => self.s.life[asks.you as usize] - 20,
            Num::ThisTurn(Log::Died, _) => self.s.died as i32,
            Num::ThisTurn(what, w) | Num::LastTurn(what, w) => (0..2)
                .filter(|p| self.is_who(w, *p, asks))
                .map(|p| {
                    let turns = match n {
                        Num::ThisTurn(..) => &self.s.log,
                        _ => &self.s.before,
                    };
                    turns[p as usize].of(what)
                })
                .sum(),
            Num::Named => self.s.named.n,
            Num::Excess => self.s.named.excess,
            Num::Resolutions => match of(One::This) {
                Seen::Now(i) => self.s.obj(i).resolved as i32,
                Seen::Was(i) => self.past(i).1.resolved as i32,
                Seen::Gone => 0,
            },
            Num::Times(n, k) => self.num(self.table.nums[n as usize], asks) * k,
            Num::Plus(n, k) => self.num(self.table.nums[n as usize], asks) + k,
            Num::Over(n, k) => self.num(self.table.nums[n as usize], asks).div_euclid(k),
            Num::Minus(a, b) => {
                let n = |n: N| self.num(self.table.nums[n as usize], asks);
                n(a) - n(b)
            }
            Num::Power2(n) => 1 << self.num(self.table.nums[n as usize], asks).clamp(0, 16),
            Num::IfElse(c, a, b) => {
                let n = if self.holds(self.table.conds[c as usize], asks) {
                    a
                } else {
                    b
                };
                self.num(self.table.nums[n as usize], asks)
            }
        }
    }

    pub(crate) fn holds(&self, c: Cond, asks: &Asks) -> bool {
        match c {
            Cond::AtLeast(n, k) => self.num(n, asks) >= k,
            Cond::Equals(n, k) => self.num(n, asks) == k,
            Cond::YourTurn => self.s.active == asks.you,
            Cond::InCombat => (Step::BeginningOfCombat..=Step::EndOfCombat).contains(&self.s.step),
            Cond::Kicked => asks.item.kicked || self.came(asks).kicked,
            Cond::YouCastIt => self.came(asks).cast,
            Cond::CastFromHand => self.came(asks).from_hand,
            Cond::CastFromGraveyard => self.came(asks).from_graveyard,
            Cond::Matches(one, f) => match self.seen(asks.item, self.who_is(one, asks)) {
                Seen::Now(i) => self.matches(f, i, asks),
                Seen::Was(i) => self.was(f, i, asks),
                Seen::Gone => false,
            },
            Cond::Grew => match self.seen(asks.item, self.who_is(One::This, asks)) {
                Seen::Now(i) => self.s.grew[asks.you as usize] >> i & 1 != 0,
                _ => false,
            },
            Cond::DrewNow => self.s.drew >> asks.you & 1 != 0,
            Cond::Sacrificed => self.s.named.players & (1 << asks.you) != 0,
            Cond::OnTop => self.s.named.on_top,
            Cond::Not(c) => !self.holds(self.table.conds[c as usize], asks),
            Cond::Both(a, b) => [a, b]
                .iter()
                .all(|c| self.holds(self.table.conds[*c as usize], asks)),
            Cond::Either(a, b) => [a, b]
                .iter()
                .any(|c| self.holds(self.table.conds[*c as usize], asks)),
        }
    }

    /// Whether `sel` names player `p`.
    pub(crate) fn names(&self, sel: Sel, p: u8, asks: &Asks) -> bool {
        match sel {
            Sel::You => p == asks.you,
            Sel::EachOpponent => p != asks.you,
            Sel::EachPlayer => true,
            Sel::That => p == self.s.that,
            Sel::WhoDoes => self.s.agreed >> p & 1 != 0,
            Sel::OwnerOf(n) => match asks.item.targets[n as usize] {
                Tgt::Object(i, _) => p == self.s.obj(i).owner,
                _ => false,
            },
            Sel::TriggeringPlayer => p == asks.item.about,
            Sel::Target(n) => asks.item.targets[n as usize] == Tgt::Player(p),
            Sel::EachTarget => asks.item.chosen().contains(&Tgt::Player(p)),
            Sel::ControllerOf(_) | Sel::ControllerOfTriggering => match match sel {
                Sel::ControllerOf(n) => asks.item.targets[n as usize],
                _ => asks.item.triggering,
            } {
                t @ Tgt::Object(i, _) => {
                    p == match self.seen(asks.item, t) {
                        Seen::Was(i) => self.past(i).1.controller,
                        _ => self.s.obj(i).controller,
                    }
                }
                Tgt::Ability(id) => self.s.stack.iter().any(|x| x.id == id && x.controller == p),
                _ => false,
            },
            _ => false,
        }
    }

    /// The objects `sel` names.
    pub(crate) fn objects(&self, sel: Sel, asks: &Asks, out: &mut All) {
        let mut add = |t: Tgt| {
            if let Some(i) = self.found(asks.item, t)
                && !out.contains(&i)
            {
                out.push(i);
            }
        };
        match sel {
            Sel::This => add(self.who_is(One::This, asks)),
            Sel::Target(n) => add(asks.item.targets[n as usize]),
            Sel::EachTarget => asks.item.chosen().iter().for_each(|t| add(*t)),
            Sel::Triggering => add(asks.item.triggering),
            Sel::Each(f) => self.each(f, asks, |i| out.push(i)),
            Sel::Named => {
                // Those in exile lie as they were put there.
                let named = |i: &u8| self.s.named.objects >> *i & 1 != 0;
                let exiled = self.s.exile.iter().copied().filter(named);
                exiled.for_each(|i| out.push(i));
                let elsewhere = |i: &u8| !out.contains(i) && self.s.obj(*i).zone != Zone::Nowhere;
                let others = (0..OBJECTS as u8).filter(|i| named(i) && elsewhere(i));
                let others: Vec<u8> = others.collect();
                others.into_iter().for_each(|i| out.push(i));
            }
            Sel::Host => add(self.host(asks)),
            Sel::Held => add(asks.item.held),
            Sel::Paid => add(asks.item.paid),
            Sel::You
            | Sel::EachOpponent
            | Sel::EachPlayer
            | Sel::ControllerOf(_)
            | Sel::ControllerOfTriggering
            | Sel::OwnerOf(_)
            | Sel::That
            | Sel::WhoDoes
            | Sel::TriggeringPlayer
            | Sel::Nothing => {}
        }
    }

    /// Remembers what `i` is, as it leaves the battlefield, or as an ability
    /// of its own costs it.
    pub(crate) fn remember(&mut self, i: u8) {
        let o = *self.s.obj(i);
        let asked = |s: &State, i: u8, g: u8| {
            let t = Tgt::Object(i, g);
            let asks = |x: &Item| {
                Tgt::Object(x.source, x.generation) == t
                    || [x.triggering, x.paid].contains(&t)
                    || x.chosen().contains(&t)
            };
            (s.stack.iter().chain(s.triggers.iter()))
                .chain(s.delayed.iter())
                .chain(s.mains.iter())
                .chain(s.resolving.iter().map(|x| &x.0))
                .any(asks)
        };
        if asked(&self.s, i, o.was.generation) {
            let at = self.s.older_at as usize;
            let (of, was) = self.s.older[at];
            self.s.full |= of != NONE && asked(&self.s, of, was.generation);
            self.s.older[at] = (i, o.was);
            self.s.older_at = ((at + 1) % self.s.older.len()) as u8;
        }
        let (power, toughness) = self.strength_of(i);
        let is = self.relations(is::BY_ITSELF, i, &self.says(i));
        self.s.at(i).was = Was {
            zone: o.zone,
            looks: self.looks(i),
            power,
            toughness,
            counters: o.counters,
            kw: self.keywords(i),
            own: o.own,
            generation: o.generation,
            controller: o.controller,
            is,
            stun: o.stun,
            mana_value: self.mana_value(i) as u8,
            resolved: o.resolved,
            chosen: o.chosen,
            came: o.came(),
            host: match o.host {
                NONE => Tgt::None,
                h => self.s.target(h),
            },
        };
    }
}

/// Whether what `f` says of types, colours and the name is true.
fn looks_like(f: &Filter, k: &Looks) -> bool {
    (f.types == 0 || k.types & f.types != 0)
        && k.types & f.not_types == 0
        && k.supers & f.supers == f.supers
        && k.supers & f.not_supers == 0
        && (f.colors == 0 || k.colors & f.colors != 0)
        && k.colors & f.not_colors == 0
        && (f.subtypes == 0 || k.subtypes & f.subtypes != 0)
        && k.subtypes & f.not_subtypes == 0
        && f.name.is_none_or(|n| n == k.name)
}
