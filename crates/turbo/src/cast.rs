//! Casting spells and activating abilities (601, 602), and their targets.
use crate::cards::*;
use crate::events::Event;
use crate::look::{Asks, Seen};
use crate::mana::{Busy, Spent};
use crate::play::{Choice, Game};
use crate::state::*;

/// The largest {X} there is room for.
pub(crate) const MOST_X: u8 = 60;

/// The steps of casting: where `State::casting_stage` starts each.
mod stage {
    pub const KICK: u8 = 0;
    pub const X: u8 = 1;
    pub const MODE: u8 = 2;
    pub const ADDITIONAL: u8 = 3;
    pub const TARGETS: u8 = 4;
    pub const CASUALTY: u8 = 5;
    pub const SACRIFICE: u8 = 6;
    pub const EXILE: u8 = 7;
    pub const DISCARD: u8 = 8;
    pub const TAP: u8 = 9;
    pub const CREW: u8 = 10;
    pub const COUNTERS: u8 = 11;
}

impl<'a> Game<'a> {
    // Targets.

    pub(crate) fn text(&self, item: &Item) -> &'a Text {
        let texts = &self.table.texts;
        texts.get(item.text as usize).unwrap_or(&self.table.blank)
    }

    /// Rule 601.2c: what `item` asks for as targets, as it was kicked or not.
    fn specs(&self, item: &Item) -> impl DoubleEndedIterator<Item = &'a Spec> + Clone + use<'a> {
        let kicked = item.kicked;
        let specs = self.text(item).targets.iter();
        specs.filter(move |x| x.kicked.is_none_or(|k| k == kicked))
    }

    /// What target `n` of `item` must be, if it has one: the last thing it
    /// says may be about any number of them.
    pub(crate) fn spec(&self, item: &Item, n: u8) -> Option<&'a Spec> {
        let mut specs = self.specs(item);
        let (count, n) = (specs.clone().count(), n as usize);
        let last = specs.clone().next_back()?;
        let most = if last.divided > 0 {
            last.divided as usize
        } else if last.up_to_x {
            item.x as usize
        } else {
            TARGETS
        };
        specs
            .nth(n)
            .filter(|x| !x.up_to_x || most > 0)
            .or((last.any_number && n - (count - 1) < most && n < TARGETS).then_some(last))
    }

    /// Whether it has just one target, chosen once (115.7a). What's divided
    /// has it chosen again for each part, and it's one target all the same.
    pub(crate) fn single_target(&self, item: &Item) -> bool {
        let chosen = (item.chosen().iter().zip(0..)).filter(|(t, _)| **t != Tgt::None);
        let divided = |n| self.spec(item, n).is_some_and(|s| s.divided > 0);
        let mut chosen = chosen.map(|(t, n)| (t, divided(n)));
        chosen
            .next()
            .is_some_and(|(first, _)| chosen.all(|(t, divided)| divided && t == first))
    }

    /// Rule 115: whether `t` may be the target `spec` of `item`.
    pub(crate) fn legal(&self, spec: &Spec, t: Tgt, item: &Item) -> bool {
        let asks = self.asks(item);
        let permanent =
            |i: u8, types: u8| self.s.obj(i).zone == Zone::Battlefield && self.is_a(i, types);
        let still = |t: Tgt| match t {
            Tgt::Object(i, g) if self.s.obj(i).generation == g => Some(i),
            _ => None,
        };
        (match (spec.what, t) {
            (Target::Any | Target::PlayerOrPlaneswalker, Tgt::Player(p)) => {
                !self.player_hexproof(p, item.controller)
            }
            (Target::Player(w), Tgt::Player(p)) => {
                self.is_who(w, p, &asks) && !self.player_hexproof(p, item.controller)
            }
            (Target::Any, _) => {
                still(t).is_some_and(|i| permanent(i, ty::CREATURE | ty::PLANESWALKER))
            }
            (Target::PlayerOrPlaneswalker, _) => {
                still(t).is_some_and(|i| permanent(i, ty::PLANESWALKER))
            }
            (Target::Ability | Target::SpellOrAbility(_), Tgt::Ability(id)) => {
                self.s.stack.iter().any(|x| x.id == id)
            }
            (Target::Object(f) | Target::SpellOrAbility(f), _) => {
                still(t).is_some_and(|i| self.matches(f, i, &asks))
            }
            (Target::OneTarget, Tgt::Ability(id)) => {
                let on = |x: &Item| x.id == id && self.single_target(x);
                self.s.stack.iter().any(on)
            }
            (Target::OneTarget, _) => still(t).is_some_and(|i| {
                let on = |x: &&Item| x.kind == Kind::Spell && x.source == i;
                self.still_there()
                    .find(on)
                    .is_some_and(|x| self.single_target(x))
            }),
            _ => false,
        }) && match t {
            Tgt::Object(i, _) => self.may_target(i, item),
            _ => true,
        } && self.goes_with_first(spec, t, item)
    }

    /// The stack, and the spell that is resolving, which hasn't left it yet
    /// (608.2n).
    fn still_there(&self) -> impl Iterator<Item = &Item> {
        let resolving = self.s.resolving.iter().map(|x| &x.0);
        (self.s.stack.iter()).chain(resolving.filter(|x| x.kind == Kind::Spell))
    }

    /// What `spec` says of it and the first target.
    fn goes_with_first(&self, spec: &Spec, t: Tgt, item: &Item) -> bool {
        if !spec.other_controller && !spec.same_zone && !spec.attached {
            return true;
        }
        let (Tgt::Object(i, _), Tgt::Object(a, g)) = (t, item.targets[0]) else {
            return false;
        };
        let o = self.s.obj(i);
        let gone = self.s.obj(a).generation != g;
        (!spec.other_controller || self.apart(t, item))
            && (!spec.same_zone || gone || o.owner == self.s.obj(a).owner)
            && (!spec.attached || !gone && o.host == a)
    }

    /// Whether different players control it and the first target. One that's
    /// gone counts by its last known controller (608.2h).
    pub(crate) fn apart(&self, t: Tgt, item: &Item) -> bool {
        let controller = |t: Tgt| match (self.seen(item, t), t) {
            (Seen::Was(i), _) => self.past(i).1.controller,
            (_, Tgt::Object(i, _)) => self.s.obj(i).controller,
            _ => NONE,
        };
        controller(t) != controller(item.targets[0])
    }

    /// Rules 702.11b, 702.11d, 702.16b.
    fn may_target(&self, i: u8, item: &Item) -> bool {
        let o = self.s.obj(i);
        if o.zone != Zone::Battlefield {
            return true;
        }
        let theirs = o.controller != item.controller;
        let (colors, types) = self.s.card(self.table, i).hexproof_from;
        !(theirs && self.has(i, kw::Hexproof)) && self.rules(i) & rule::PROTECTED == 0 && {
            colors | types == 0 || !theirs || self.lost(i).is_some() || {
                let by = self.looks(item.source);
                by.colors & colors == 0 && by.types & types == 0
            }
        }
    }

    /// Everything that may be the target `spec`, until `f` says to stop.
    pub(crate) fn each_legal(&self, spec: &Spec, item: &Item, mut f: impl FnMut(Tgt) -> bool) {
        if matches!(
            spec.what,
            Target::Any | Target::Player(_) | Target::PlayerOrPlaneswalker
        ) {
            for p in 0..2 {
                let t = Tgt::Player(p);
                if self.legal(spec, t, item) && !f(t) {
                    return;
                }
            }
        }
        let on = |list: &[u8], f: &mut dyn FnMut(Tgt) -> bool| {
            list.iter().all(|&i| {
                let t = self.s.target(i);
                !self.legal(spec, t, item) || f(t)
            })
        };
        let zone = match spec.what {
            Target::Player(_) => return,
            Target::Any | Target::PlayerOrPlaneswalker => In::Battlefield,
            Target::Object(g) => self.table.filters[g as usize].zone,
            Target::OneTarget | Target::Ability | Target::SpellOrAbility(_) => {
                for x in self.still_there() {
                    let t = match x.kind {
                        Kind::Spell => self.s.target(x.source),
                        _ => Tgt::Ability(x.id),
                    };
                    if self.legal(spec, t, item) && !f(t) {
                        return;
                    }
                }
                return;
            }
        };
        match zone {
            In::Graveyard => {
                let _ = on(&self.s.graveyard[0], &mut f) && on(&self.s.graveyard[1], &mut f);
            }
            In::Stack => {
                for x in self.still_there().filter(|x| x.kind == Kind::Spell) {
                    if !on(&[x.source], &mut f) {
                        return;
                    }
                }
            }
            In::Exile => {
                on(&self.s.exile, &mut f);
            }
            _ => {
                if on(&self.s.battlefield, &mut f) && zone == In::Any {
                    let _ = self
                        .still_there()
                        .filter(|x| x.kind == Kind::Spell)
                        .all(|x| on(&[x.source], &mut f))
                        && on(&self.s.graveyard[0], &mut f)
                        && on(&self.s.graveyard[1], &mut f);
                }
            }
        }
    }

    /// Rule 115.3: whether `t` was taken by the same instance of "target".
    fn taken(&self, item: &Item, n: u8, spec: &Spec, t: Tgt) -> bool {
        let same = || {
            let specs = &self.text(item).targets;
            let last = specs.len().saturating_sub(1).min(n as usize);
            let from = (0..=last).rev().find(|k| !specs[*k].same_word);
            &item.targets[from.unwrap_or(0)..n as usize]
        };
        spec.divided == 0 && (spec.same_word || spec.any_number) && same().contains(&t)
            || spec.per_type && !self.of_different_types(same(), t)
    }

    /// Whether each of them can be there for a card type of its own.
    fn of_different_types(&self, others: &[Tgt], t: Tgt) -> bool {
        /// Whether each has one that isn't in `used`.
        fn each(of: &[u8], used: u8) -> bool {
            let Some((first, rest)) = of.split_first() else {
                return true;
            };
            let mut left = first & !used;
            while left != 0 {
                let one = left.isolate_lowest_one();
                if each(rest, used | one) {
                    return true;
                }
                left &= !one;
            }
            false
        }
        let mut of = [0; TARGETS + 1];
        let mut n = 0;
        for t in others.iter().chain([&t]) {
            if let Some(i) = self.s.found(*t) {
                of[n] = self.looks(i).types;
                n += 1;
            }
        }
        each(&of[..n], 0)
    }

    /// Whether targets `n` and on can all be chosen, with those before.
    fn rest_can(&self, item: &Item, n: u8) -> bool {
        let Some(spec) = self.spec(item, n) else {
            return true;
        };
        if spec.optional || spec.divided > 0 && n > 0 {
            return true;
        }
        // Only what's compared with this one makes a difference to it.
        let mut later = self.specs(item).skip(n as usize + 1);
        let alone = !later.any(|x| {
            x.same_word || x.other_controller || x.same_zone || x.attached || self.by_first(x)
        });
        let mut any = false;
        self.each_legal(spec, item, |t| {
            any = !self.taken(item, n, spec, t)
                && (alone || {
                    let mut item = *item;
                    item.targets[n as usize] = t;
                    self.rest_can(&item, n + 1)
                });
            !any
        });
        any && (!alone || self.rest_can(item, n + 1))
    }

    /// Whether what it can be depends on what the first target is.
    fn by_first(&self, spec: &Spec) -> bool {
        let Target::Object(f) = spec.what else {
            return false;
        };
        let f = &self.table.filters[f as usize];
        (f.is | f.isnt) & (is::TARGET | is::NAMED_AS_TARGET) != 0
    }

    /// Rule 601.2c: there is something to choose for each required target.
    pub(crate) fn can_target(&self, item: &Item) -> bool {
        self.text(item).targets.is_empty() || self.rest_can(item, 0)
    }

    /// Whether it can be `paid` for and has targets, with some {X} if that's
    /// part of what they can be.
    fn can_be(&self, item: &Item, paid: impl Fn(&Item) -> bool) -> bool {
        if !self.text(item).aims_by_x {
            return self.can_target(item) && paid(item);
        }
        // Rule 107.3b.
        let most = if item.way == Way::Free { 1 } else { MOST_X };
        (0..most)
            .map(|x| Item { x, ..*item })
            .take_while(|x| paid(x))
            .any(|x| self.can_target(&x))
    }

    /// The spell being cast, kicked or not.
    pub(crate) fn if_kicked(&self, kicked: bool) -> Item {
        let item = self.s.casting;
        Item { kicked, ..item }
    }

    /// Whether the spell being cast can go on so, in some mode; or whether it
    /// has targets then, at least.
    pub(crate) fn can_go_on(&self, item: &Item, unpaid: bool) -> bool {
        let card = &self.table.cards[item.card as usize];
        let texts: &[u16] = if item.kind == Kind::Spell && card.modal {
            &card.modes
        } else {
            &[item.text]
        };
        texts.iter().any(|t| {
            let item = Item { text: *t, ..*item };
            match unpaid {
                true => self.can_target(&item),
                false => self.can_be(&item, |x| self.affordable_somehow(x)),
            }
        })
    }

    /// Whether the spell or ability asks for target `n`.
    pub(crate) fn wants(&self, item: &Item, n: u8) -> bool {
        // Of any number of them there may be more.
        let last = self.text(item).targets.last();
        if n as usize == TARGETS
            && last.is_some_and(|x| x.any_number && x.divided == 0)
            && item.targets[TARGETS - 1] != Tgt::None
        {
            self.no_room();
        }
        self.spec(item, n).is_some()
            // "Any number": the last one was the last.
            && !(n as usize >= self.specs(item).count()
                && item.targets[n as usize - 1] == Tgt::None)
    }

    pub(crate) fn list_targets(&self, item: &Item, n: u8, out: &mut Vec<Choice>) {
        let Some(spec) = self.spec(item, n) else {
            return;
        };
        let count = self.specs(item).count();
        let first = n as usize + 1 == count;
        // All of what is divided has to be.
        let may_stop = match spec.divided {
            0 => spec.optional || spec.any_number && n as usize >= count,
            _ => spec.optional && first,
        };
        if may_stop && self.affordable_somehow(&item.aimed_at(n, Tgt::None)) {
            out.push(Choice::Target(Tgt::None));
        }
        let last = if spec.divided > 0 && !first {
            item.targets[n as usize - 1]
        } else {
            Tgt::None
        };
        let mut from_here = last == Tgt::None;
        self.each_legal(spec, item, |t| {
            // In their order: any other gives the same division.
            from_here |= t == last;
            if from_here && !self.taken(item, n, spec, t) {
                let next = item.aimed_at(n, t);
                if (first || self.rest_can(&next, n + 1)) && self.affordable_somehow(&next) {
                    out.push(Choice::Target(t));
                }
            }
            true
        });
    }

    // What there is to cast.

    /// Rules 601.2f, 118.7: what it costs `item` to be cast, but for {X}.
    pub(crate) fn cost(&self, item: &Item) -> Cost {
        let i = item.source;
        if item.kind != Kind::Spell {
            return self.activated(i, item.number).map_or(Cost::default(), |a| {
                let less = a.0.less.map_or(0, |n| self.num(n, &self.asks(item)).max(0));
                a.0.price.mana.with(item.x, |c| c.less(less))
            });
        }
        let card = &self.table.cards[item.card as usize];
        let mut c = match item.way {
            Way::Cost | Way::Graveyard | Way::GivenFlashback => card.cost,
            Way::Flashback => card.flashback.unwrap_or(card.cost),
            Way::Alternative => match self.instruction() {
                Some(Op::CastFor(price)) => self.table.prices[*price as usize].mana,
                _ => card.alternative.unwrap().0,
            },
            Way::Flash => card.cost.plus(&card.flash_for.unwrap()),
            // Rule 107.3b.
            Way::Free => Cost::default(),
        };
        if item.kicked {
            c = c.plus(&card.kicker.unwrap());
        }
        if let Some(price) = self.mode_price(item) {
            c = match card.mode_kind {
                Modes::Life => c.less_mana(&price.mana),
                _ => c.plus(&price.mana),
            };
        }
        if let Some(more) = card.or_pay
            && !self.s.sacrifices
        {
            c = c.plus(&more);
        }
        c.with(item.x, |c| {
            let asks = self.asks(item);
            let mut less = 0;
            for x in &card.less {
                less += match *x {
                    Extra::LessPer(n, f) => n as i32 * self.num(Num::Count(f), &asks),
                    Extra::LessIf(n, cond) if self.holds(cond, &asks) => n as i32,
                    Extra::LessIf(..) => 0,
                    Extra::LessBy(n) => self.num(n, &asks).max(0),
                    Extra::LessMana(..) => 0,
                };
            }
            let mut c = c;
            for x in &card.less {
                if let Extra::LessMana(of, n) = x {
                    for _ in 0..self.num(*n, &asks) {
                        c = c.less_mana(of);
                    }
                }
            }
            let o = self.s.obj(i);
            let mut any = self.s.any_mana >> i & 1 != 0 && o.may_play == item.controller;
            let mut more = 0;
            for (src, m) in self.mods() {
                if self.s.obj(src).controller == item.controller {
                    match m {
                        Mod::CostsLess(f, n)
                            if self.fits_as(*f, i, &self.says(src), Some(item)) =>
                        {
                            less += *n as i32
                        }
                        Mod::CostsLessBy(f, n) if self.fits(*f, i, &self.says(src)) => {
                            less += self.num(*n, &self.says(src)).max(0)
                        }
                        Mod::AnyMana(f, c)
                            if self.fits_as(*f, i, &self.says(src), Some(item))
                                && c.is_none_or(|c| self.holds(c, &self.says(src))) =>
                        {
                            any = true
                        }
                        _ => {}
                    }
                }
                if let Mod::CostsMore(f, n) = m
                    && self.fits_as(*f, i, &self.says(src), Some(item))
                {
                    more += *n;
                }
            }
            let c = Cost {
                generic: c.generic + more,
                total: c.total + more,
                ..c
            };
            let c = c.less(less);
            if any { c.any() } else { c }
        })
    }

    fn spent(&self, item: &Item) -> Spent {
        if item.kind == Kind::Spell {
            Spent::Spell(item.source)
        } else {
            Spent::AbilityOf(item.source)
        }
    }

    /// What can't make all its mana for it, as it pays otherwise.
    fn busy(&self, item: &Item, price: Option<&Price>) -> Busy {
        let Some(price) = price else {
            return Busy {
                tapped: 0,
                gone: self.s.paying,
            };
        };
        let mut busy = Busy::default();
        if item.kind == Kind::Activated {
            let its = 1 << (item.source & 127);
            busy.tapped = if price.tap { its } else { 0 };
            busy.gone = if price.is_paid_by_this() { its } else { 0 };
        }
        if price.tap_others.is_some() || price.crew > 0 {
            busy.tapped |= self.s.paying;
        } else {
            busy.gone |= self.s.paying;
        }
        busy
    }

    /// Whether what `item` costs so far can be paid.
    fn affordable(&self, item: &Item) -> bool {
        // Triggered abilities cost nothing.
        item.kind == Kind::Triggered || {
            let cost = self.cost(item);
            cost.total == 0 || {
                let price = self.price(item);
                let busy = self.busy(item, price);
                self.known.owing(life_due(item, price), || {
                    self.payable(item.controller, &cost, self.spent(item), busy)
                })
            }
        }
    }

    /// Whether it can be paid for with the targets chosen so far and some of
    /// those still to choose.
    fn affordable_somehow(&self, item: &Item) -> bool {
        if self.affordable(item) {
            return true;
        }
        // One of them is enough for all that makes something cheaper.
        let to_choose = item.chosen..self.specs(item).count() as u8;
        self.cheaper_by_target(item)
            && to_choose.into_iter().any(|n| {
                let Some(spec) = self.spec(item, n) else {
                    return false;
                };
                let mut any = false;
                self.each_legal(spec, item, |t| {
                    any = self.affordable(&item.aimed_at(n, t));
                    !any
                });
                any
            })
    }

    /// Whether what it costs can depend on what it targets.
    pub(crate) fn cheaper_by_target(&self, item: &Item) -> bool {
        let depends = |x: &Extra| {
            matches!(
                x,
                Extra::LessIf(_, Cond::Matches(One::Target(_), _)) | Extra::LessMana(..)
            )
        };
        let aimed = |m: &Mod| matches!(m, Mod::CostsLess(f, _) if self.table.aims(*f));
        match item.kind {
            Kind::Spell => {
                (self.table.cards[item.card as usize].less.iter()).any(depends)
                    || self.mods().any(|(_, m)| aimed(m))
            }
            _ => (self.activated(item.source, item.number)).is_some_and(|a| a.0.less.is_some()),
        }
    }

    /// Those of `price` that take choosing, beside mana: whether there's
    /// enough to pay them with.
    fn other_costs(&self, item: &Item, price: &Price) -> bool {
        let p = item.controller;
        let i = item.source;
        price
            .sacrifice
            .is_none_or(|f| self.to_sacrifice(item, f).count_ones() >= price.sacrifices as u32)
            && (price.exile).is_none_or(|f| {
                self.to_exile(item, f, price.returns).count_ones() >= price.exiles as u32
            })
            && price.behold.is_none_or(|f| self.beheld(f, p, i))
            && (price.discard == 0 || {
                self.to_discard(item, price).count_ones() >= price.discard as u32
            })
            && price
                .tap_others
                .is_none_or(|(f, n)| self.to_tap(item, f).count_ones() >= n as u32)
            && (price.crew == 0 || self.crew_power(self.crew(item)).1 >= price.crew as i32)
            && price.remove_from.is_none_or(|(f, n)| {
                let mut all = 0;
                self.each(f, &self.asks(item), |x| all += self.how_many_counters(x));
                all >= n as i32
            })
            && (price.life == 0 || self.s.life[p as usize] >= price.life as i32)
    }

    /// What may be sacrificed for it so that the rest can still be paid.
    fn to_sacrifice(&self, item: &Item, f: F) -> u128 {
        let asks = self.asks(item);
        let mut set = 0;
        self.each(f, &asks, |x| {
            if self.s.obj(x).controller == item.controller && self.spare(item, x) {
                set |= 1 << x;
            }
        });
        set
    }

    /// What may be exiled for it, or returned.
    fn to_exile(&self, item: &Item, f: F, returns: bool) -> u128 {
        let mut set = 0;
        self.each(f, &self.asks(item), |x| {
            // The card being cast is on the stack by then (601.2a), wherever
            // it was. A card in a graveyard whose ability it is stays there.
            let gone = item.kind == Kind::Spell || self.s.obj(x).zone == Zone::Hand;
            if x != item.source || !gone {
                set |= 1 << x;
            }
        });
        if returns {
            for &x in &*self.s.battlefield {
                if set >> x & 1 != 0 && !self.spare(item, x) {
                    set &= !(1 << x);
                }
            }
        }
        set
    }

    fn to_discard(&self, item: &Item, price: &Price) -> u128 {
        let mut set = 0;
        for &i in self.s.hand[item.controller as usize].iter() {
            let such = |f: F| self.fits(f, i, &self.asks(item));
            if i != item.source && price.discard_of.is_none_or(such) {
                set |= 1 << i;
            }
        }
        set
    }

    /// Whether the mana can be paid without what is lost with `x`: mana it
    /// makes by being tapped is made first (601.2g).
    fn spare(&self, item: &Item, x: u8) -> bool {
        !self.is_mana_once(x) || {
            let cost = self.cost(item);
            let mut busy = self.busy(item, self.price(item));
            busy.gone |= 1 << x;
            self.payable(item.controller, &cost, self.spent(item), busy)
        }
    }

    /// Whether it can be sacrificed for mana.
    fn is_mana_once(&self, i: u8) -> bool {
        let mut once = false;
        self.holders(i, does::MANA, |card, _| {
            let mana = &self.table.cards[card as usize].mana;
            once |= mana.iter().any(|a| a.price.sacrifice_this);
        });
        once
    }

    fn to_tap(&self, item: &Item, f: F) -> u128 {
        let asks = self.asks(item);
        let itself = self.price(item).is_none_or(|x| !x.tap);
        let mut set = 0;
        self.each(f, &asks, |x| {
            let o = self.s.obj(x);
            if o.controller == item.controller && !o.tapped && (itself || x != item.source) {
                let cost = self.cost(item);
                let mut busy = self.busy(item, self.price(item));
                busy.tapped |= 1 << x;
                if self.payable(item.controller, &cost, self.spent(item), busy) {
                    set |= 1 << x;
                }
            }
        });
        set
    }

    /// Rule 702.122a.
    fn crew(&self, item: &Item) -> u128 {
        let mut set = 0;
        for &x in self.s.battlefield.iter() {
            let o = self.s.obj(x);
            if o.controller == item.controller
                && !o.tapped
                && x != item.source
                && self.is_creature(x)
            {
                set |= 1 << x;
            }
        }
        set
    }

    /// The total power of these creatures (107.1b), and that of those which
    /// add to it.
    pub(crate) fn crew_power(&self, set: u128) -> (i32, i32) {
        let (mut all, mut most) = (0, 0);
        let mut left = set;
        while left != 0 {
            let n = self.size(left.trailing_zeros() as u8).0;
            (all, most) = (all + n, most + n.max(0));
            left &= left - 1;
        }
        (all, most)
    }

    /// The `k`-th activated ability of `i`: which, and where from.
    pub fn activated(&self, i: u8, k: u8) -> Option<(&'a Activated, u16, u8)> {
        let mut n = 0;
        let mut out = None;
        self.holders(i, does::ACTIVATED, |card, granter| {
            for a in &self.table.cards[card as usize].activated {
                if n == k {
                    out = Some((a, card, granter));
                }
                n += 1;
            }
        });
        out
    }

    /// Rules 117.1a, 304.1, 307.1, 702.8a: whether now is the time.
    fn timely(&self, i: u8, p: u8, main: bool, way: Way) -> bool {
        main || way == Way::Flash
            || self.s.card(self.table, i).instant_speed()
            || self
                .mods()
                .any(|(src, m)| *m == Mod::Flash && self.s.obj(src).controller == p)
    }

    /// Whether `p` may cast `i` that way, all in all.
    pub(crate) fn castable(&self, i: u8, p: u8, way: Way) -> bool {
        if self.silenced(true) {
            return false;
        }
        let card = self.s.card(self.table, i);
        let o = self.s.obj(i);
        let item = Item {
            card: o.card,
            source: i,
            generation: o.generation,
            controller: p,
            way,
            ..NO_ITEM
        };
        if let Some(c) = card.cast_only_if {
            let asks = Asks {
                you: p,
                ..self.says(i)
            };
            if !self.holds(c, &asks) {
                return false;
            }
        }
        // Rule 205.4e.
        if card.supers & sup::LEGENDARY != 0 && card.is(ty::INSTANT | ty::SORCERY) {
            let legend = |x: &u8| {
                let k = self.looks(*x);
                self.s.obj(*x).controller == p
                    && k.supers & sup::LEGENDARY != 0
                    && k.types & (ty::CREATURE | ty::PLANESWALKER) != 0
            };
            if !self.s.battlefield.iter().any(legend) {
                return false;
            }
        }
        let extra = match way {
            Way::Flashback => card.flashback_price.as_ref().or(card.additional.as_ref()),
            Way::Alternative if card.alternative_price.is_some() => {
                card.alternative_price.as_deref()
            }
            _ => card.additional.as_ref(),
        };
        if way == Way::Graveyard
            && !self.other_costs(&item, card.from_graveyard_for.as_ref().unwrap())
        {
            return false;
        }
        // A sacrifice, or mana instead of it.
        let paid = |item: &Item| match extra {
            Some(price) if card.or_pay.is_none() => {
                self.affordable_somehow(item) && self.other_costs(item, price)
            }
            Some(price) => {
                self.affordable_somehow(item) || {
                    let mut g = self.clone_for_costs();
                    g.s.sacrifices = true;
                    g.affordable_somehow(item) && g.other_costs(item, price)
                }
            }
            None => self.affordable_somehow(item),
        };
        if card.modes.is_empty() {
            return paid(&item);
        }
        let some_mode = |kicked: bool| {
            card.modes.iter().any(|text| {
                let item = Item {
                    text: *text,
                    kicked,
                    ..item
                };
                self.can_be(&item, paid) && self.mode_can_be_paid(&item)
            })
        };
        some_mode(false) || self.kicked_instead(item.card) && some_mode(true)
    }

    /// Whether the card has targets only if it isn't kicked: kicked, it may
    /// find others where there are none of those.
    fn kicked_instead(&self, card: u16) -> bool {
        let card = &self.table.cards[card as usize];
        card.kicker.is_some()
            && card.modes.iter().any(|text| {
                let specs = &self.table.texts[*text as usize].targets;
                specs.iter().any(|x| x.kicked == Some(false))
            })
    }

    /// Itself, to ask what would be if its state were a little different.
    pub(crate) fn clone_for_costs(&self) -> Game<'a> {
        Game {
            table: self.table,
            s: self.s,
            options: vec![],
            every_stop: self.every_stop,
            by_hand: None,
            divides: None,
            paid: vec![],
            lost: [0; 2],
            linked: vec![],
            received: vec![],
            known: Default::default(),
            had: None,
            passes: self.passes,
        }
    }

    /// The ways `p` may cast `i` from where it is, if it's time for it.
    fn ways(&self, i: u8, p: u8, main: bool, mut f: impl FnMut(Way)) {
        let (o, card) = (self.s.obj(i), self.s.card(self.table, i));
        let mut add = |way: Way| {
            if self.timely(i, p, main, way) && self.castable(i, p, way) {
                f(way);
            }
        };
        let hand = o.zone == Zone::Hand;
        if hand || self.permitted(i, p, false) == Some(false) {
            add(Way::Cost);
            if let Some((_, condition)) = card.alternative {
                let asks = Asks {
                    you: p,
                    ..self.says(i)
                };
                if self.holds(condition, &asks) {
                    add(Way::Alternative);
                }
            }
            if card.flash_for.is_some() && !main && !self.timely(i, p, main, Way::Cost) {
                add(Way::Flash);
            }
            if hand && self.permits(i, p, false).is_some_and(|x| x.1) {
                add(Way::Free);
            }
        } else if self.permitted(i, p, false) == Some(true) {
            add(Way::Free);
        }
        if o.zone == Zone::Graveyard && o.owner == p {
            if card.flashback.is_some() {
                add(Way::Flashback);
            }
            if o.flashback {
                // Rule 118.9a: for either, if it has its own too.
                add(match card.flashback {
                    Some(_) => Way::GivenFlashback,
                    None => Way::Flashback,
                });
            }
            if card.from_graveyard_for.is_some() {
                add(Way::Graveyard);
            }
        }
    }

    /// Whether some effect lets `p` play `i` from where it is, and for free.
    fn permitted(&self, i: u8, p: u8, land: bool) -> Option<bool> {
        let o = self.s.obj(i);
        if o.zone == Zone::Hand || o.zone == Zone::Battlefield {
            return None;
        }
        // Rule 723.3c.
        if o.zone == Zone::Exile && o.host != NONE {
            return (self.s.obj(o.host).controller == p).then_some(false);
        }
        if o.may_play == p && o.through >= self.s.turn && !(land && o.cast_only) {
            return Some(false);
        }
        self.permits(i, p, land).map(|(_, free, _)| free)
    }

    /// The static ability that does: whose, whether for free, and the type
    /// it's played as, if it's one card of each type.
    fn permits(&self, i: u8, p: u8, land: bool) -> Option<(u8, bool, u8)> {
        self.mods().find_map(|(src, m)| {
            let Mod::MayPlay {
                what,
                condition,
                cast_only,
                free,
                once_per_type,
                once,
            } = m
            else {
                return None;
            };
            let asks = self.says(src);
            if self.s.obj(src).controller != p
                || *cast_only && land
                || !condition.is_none_or(|c| self.holds(c, &asks))
                || !self.matches(*what, i, &asks)
            {
                return None;
            }
            // Which one it was is of no matter then.
            let mut of = *once as u8;
            if *once && self.s.obj(src).played != 0 {
                return None;
            }
            if *once_per_type {
                let types = self.looks(i).types & ty::PERMANENT;
                let types = if land { ty::LAND } else { types & !ty::LAND };
                let left = types & !self.s.obj(src).played;
                if left == 0 {
                    return None;
                }
                of = left.isolate_lowest_one();
            }
            Some((src, *free, of))
        })
    }

    /// Rules 117.1a-c, 305.1, 601.3, 602.1: what `p` may do with priority.
    /// Whether it's a main phase of `p`'s with nothing going on.
    fn main(&self, p: u8) -> bool {
        let s = &self.s;
        s.active == p
            && s.stack.is_empty()
            && matches!(s.step, Step::PrecombatMain | Step::PostcombatMain)
    }

    /// `false` if it's plain that `p` can't do anything now but pass.
    pub(crate) fn may_play(&self, p: u8) -> bool {
        let s = &self.s;
        let q = p as usize;
        self.main(p)
            || s.quick[q] | s.undead[0] | s.undead[1] != 0
            || !s.mods.is_empty()
            || !s.exile.is_empty()
            || s.talks[q].is_some()
            || !s.statics.is_empty()
            || s.lasting_len != 0
    }

    pub(crate) fn list_plays(&self, p: u8, out: &mut Vec<Choice>) {
        let s = &self.s;
        let main = self.main(p);
        let q = p as usize;
        let lands = main && {
            let more = self
                .mods()
                .filter(|(src, m)| **m == Mod::AnotherLand && s.obj(*src).controller == p)
                .count();
            (s.lands_played as usize) < 1 + more + s.more_lands[q] as usize
        };
        let mut held = List::<96>::default();
        let mut play = |i: u8| {
            let card = s.card(self.table, i);
            if card.is(ty::LAND) {
                if lands && (s.obj(i).zone == Zone::Hand || self.permitted(i, p, true).is_some()) {
                    out.push(Choice::Land(i));
                }
            } else {
                self.ways(i, p, main, |way| out.push(Choice::Cast(i, way)));
            }
        };
        s.hand[q].iter().for_each(|i| play(*i));
        for &i in s.hand[q].iter() {
            if s.card(self.table, i).activated.iter().any(|a| a.from_hand) {
                held.push(i);
            }
        }
        let anywhere = s.mods.iter().any(|i| {
            let mods = &s.card(self.table, *i).mods;
            mods.iter().any(|m| matches!(m, Mod::MayPlay { .. }))
        });
        for o in 0..2 {
            if anywhere || s.undead[o] > 0 {
                s.graveyard[o].iter().for_each(|i| play(*i));
            }
        }
        for &i in s.exile.iter() {
            if anywhere || s.obj(i).may_play != NONE || s.obj(i).host != NONE {
                play(i);
            }
        }
        if anywhere && let Some(&i) = s.library[q].last() {
            play(i);
        }
        for &i in s.battlefield.iter() {
            if s.obj(i).controller == p {
                self.list_abilities(i, p, main, out);
            }
        }
        if s.undead[q] > 0 {
            for &i in s.graveyard[q].iter() {
                self.list_abilities(i, p, main, out);
            }
        }
        for &i in held.iter() {
            self.list_abilities(i, p, main, out);
        }
    }

    fn list_abilities(&self, i: u8, p: u8, main: bool, out: &mut Vec<Choice>) {
        let o = self.s.obj(i);
        if self.s.card(self.table, i).activated.is_empty()
            && self.s.statics.is_empty()
            && self.s.lasting_len == 0
            && o.except == [0; 2]
        {
            return;
        }
        let any_time = self.s.talks[p as usize].is_some_and(|f| {
            let asks = Asks {
                you: p,
                ..self.says(i)
            };
            self.fits(f, i, &asks)
        });
        let mut k = 0;
        self.holders(i, does::ACTIVATED, |card, granter| {
            for a in &self.table.cards[card as usize].activated {
                let n = k;
                k += 1;
                if a.from_graveyard == (o.zone == Zone::Graveyard)
                    && a.from_hand == (o.zone == Zone::Hand)
                    && (main || !a.sorcery_speed || any_time && a.price.loyalty.is_some())
                    && !(a.once_per_turn && o.used >> n & 1 != 0)
                    && !(a.once_ever && o.ever >> n & 1 != 0)
                    && self.may_activate(i, p, n, a, card, granter)
                {
                    out.push(Choice::Activate(i, n));
                }
            }
        });
    }

    fn may_activate(&self, i: u8, p: u8, n: u8, a: &Activated, card: u16, granter: u8) -> bool {
        let o = self.s.obj(i);
        let price = &a.price;
        if price.tap && (o.tapped || !self.can_tap(i)) {
            return false;
        }
        if let Some(l) = price.loyalty
            && (o.spoke || (o.loyalty as i32) < -(l as i32))
        {
            return false;
        }
        if let Some((kind, n)) = price.remove
            && self.counters(i, kind) < n as i32
        {
            return false;
        }
        let item = self.activation(i, p, n, a, card, granter);
        a.condition.is_none_or(|c| self.holds(c, &self.asks(&item)))
            && (a.mana || !self.silenced(false) && !self.stopped(i))
            && self.can_be(&item, |x| self.affordable_somehow(x))
            && self.other_costs(&item, price)
    }

    fn activation(&self, i: u8, p: u8, n: u8, a: &Activated, card: u16, granter: u8) -> Item {
        let o = self.s.obj(i);
        Item {
            kind: Kind::Activated,
            card,
            text: a.text,
            source: i,
            generation: o.generation,
            controller: p,
            number: n,
            granter,
            ..NO_ITEM
        }
    }

    /// Whether nobody can cast spells, or activate abilities but for mana.
    fn silenced(&self, casting: bool) -> bool {
        !self.s.mods.is_empty()
            && self.mods().any(|(src, m)| match m {
                Mod::NoCasting(c) if casting => c.is_none_or(|c| self.holds(c, &self.says(src))),
                Mod::NoActivating(c) if !casting => {
                    c.is_none_or(|c| self.holds(c, &self.says(src)))
                }
                // Rule 702.61a.
                Mod::SplitSecond(f) => (self.s.stack.iter())
                    .any(|x| x.kind == Kind::Spell && self.fits(*f, x.source, &self.says(src))),
                _ => false,
            })
    }

    /// Whether abilities of `i` can't be activated, but for mana.
    fn stopped(&self, i: u8) -> bool {
        self.s.statics.iter().any(|&src| {
            self.s.card(self.table, src).statics.iter().any(|st| {
                st.rules & rule::NO_ACTIVATING != 0
                    && self.fits(st.filter, i, &self.says(src))
                    && self.lost(src).is_none()
            })
        })
    }

    // Doing it.

    pub(crate) fn play_land(&mut self, i: u8, p: u8) {
        if self.s.obj(i).zone != Zone::Hand && self.s.obj(i).may_play != p {
            self.permit_used(i, p, true);
        }
        self.s.lands_played += 1;
        self.bring(i, p);
        self.s.receives = p;
        // Nothing but a mana ability of the other's, after they passed, has a
        // land played with a pass counted (117.4).
        self.s.passes = 0;
        self.resume();
    }

    fn permit_used(&mut self, i: u8, p: u8, land: bool) {
        if let Some((src, _, of)) = self.permits(i, p, land) {
            self.s.at(src).played |= of;
        }
    }

    pub(crate) fn begin_cast(&mut self, i: u8, p: u8, way: Way) {
        let o = *self.s.obj(i);
        let card = self.s.card(self.table, i);
        let zone = o.zone;
        self.s.casting = Item {
            kind: Kind::Spell,
            card: o.card,
            text: card.modes.first().copied().unwrap_or(0),
            source: i,
            generation: o.generation,
            controller: p,
            way,
            flashback: matches!(way, Way::Flashback | Way::GivenFlashback),
            ..NO_ITEM
        };
        if (zone != Zone::Hand || way == Way::Free)
            && matches!(way, Way::Cost | Way::Free | Way::Alternative)
            && o.may_play != p
            && o.host == NONE
            && self.s.resolving.is_none()
        {
            self.permit_used(i, p, false);
        }
        self.start();
    }

    pub(crate) fn begin_activate(&mut self, i: u8, k: u8, p: u8) {
        let (a, card, granter) = self.activated(i, k).unwrap();
        self.s.casting = self.activation(i, p, k, a, card, granter);
        self.start();
    }

    fn start(&mut self) {
        self.s.casting_stage = stage::KICK;
        self.s.paying = 0;
        self.s.sacrifices = false;
        self.s.casualty = NONE;
        self.proceed();
    }

    /// What the modes chosen for a spell cost.
    fn mode_price(&self, item: &Item) -> Option<&'a Price> {
        let card = &self.table.cards[item.card as usize];
        if card.mode_prices.is_empty() || item.kind != Kind::Spell {
            return None;
        }
        let k = card.modes.iter().position(|t| *t == item.text)?;
        Some(&card.mode_prices[k])
    }

    /// Whether it can be cast that way with the modes chosen: life for some of
    /// its mana, or overload, is only for its mana cost (118.9a).
    fn mode_can_be_paid(&self, item: &Item) -> bool {
        let Some(price) = self.mode_price(item) else {
            return true;
        };
        let card = &self.table.cards[item.card as usize];
        let instead = matches!(card.mode_kind, Modes::Life | Modes::Overload);
        (!instead || item.way == Way::Cost || item.text == card.modes[0])
            && self.other_costs(item, price)
    }

    /// What it costs beside mana.
    fn price(&self, item: &Item) -> Option<&'a Price> {
        let card = &self.table.cards[item.card as usize];
        match (item.kind, item.way) {
            (Kind::Activated, _) => Some(&self.activated(item.source, item.number)?.0.price),
            (_, Way::Graveyard) => card.from_graveyard_for.as_ref(),
            (_, Way::Flashback) if card.flashback_price.is_some() => card.flashback_price.as_ref(),
            (_, Way::Alternative) if card.alternative_price.is_some() => {
                card.alternative_price.as_deref()
            }
            _ if !card.mode_prices.is_empty() => self.mode_price(item),
            _ if card.or_pay.is_some() && !self.s.sacrifices => None,
            _ => card.additional.as_ref(),
        }
    }

    /// The next thing to choose for the spell or ability being cast (601.2b-h),
    /// or else it's paid for.
    pub(crate) fn proceed(&mut self) {
        let item = self.s.casting;
        let p = item.controller;
        let card = &self.table.cards[item.card as usize];
        self.s.player = p;
        loop {
            let now = self.s.casting_stage;
            self.s.casting_stage += 1;
            let item = self.s.casting;
            let ask = |g: &mut Self, from: u128, n: u8, why: For| {
                g.s.pick = Pick {
                    from,
                    min: n,
                    max: n,
                    taken: List::default(),
                    why,
                };
                g.s.pending = Pending::Pick;
            };
            match now {
                stage::KICK => {
                    if item.kind == Kind::Spell
                        && card.kicker.is_some()
                        && self.can_go_on(&self.if_kicked(true), false)
                    {
                        self.s.pending = Pending::Kick;
                        return;
                    }
                }
                stage::X => {
                    if self.price(&item).is_some_and(|x| x.life_x) {
                        let mut most = Item {
                            x: self.s.life[p as usize].clamp(0, 60) as u8,
                            ..item
                        };
                        while most.x > 0 && !self.affordable(&most) {
                            most.x -= 1;
                        }
                        self.s.pending = Pending::X(most.x);
                        return;
                    }
                    if self.price(&item).is_some_and(|x| x.minus_x) {
                        let loyalty = self.s.obj(item.source).loyalty;
                        self.s.full |= loyalty > MOST_X as u16;
                        self.s.pending = Pending::X(loyalty.min(MOST_X as u16) as u8);
                        return;
                    }
                    if self.cost(&item).x > 0 {
                        let mut most = item;
                        while most.x < MOST_X && {
                            most.x += 1;
                            self.affordable_somehow(&most)
                        } {}
                        self.s.full |= most.x == MOST_X;
                        self.s.pending = Pending::X(most.x - 1);
                        return;
                    }
                }
                stage::MODE => {
                    if item.kind == Kind::Spell && card.modal {
                        self.s.pending = Pending::Mode;
                        return;
                    }
                }
                stage::ADDITIONAL => {
                    if item.kind == Kind::Spell && card.or_pay.is_some() {
                        self.s.pending = Pending::SacrificeOrPay;
                        return;
                    }
                }
                stage::TARGETS => {
                    if self.wants(&item, 0) {
                        self.s.pending = Pending::Target(0);
                        return;
                    }
                }
                stage::CASUALTY => {
                    if let Some((creature, _)) = self.casualty(&item) {
                        let from = self.to_sacrifice(&item, creature);
                        if from != 0 {
                            ask(self, from, 0, For::SacrificeCost);
                            self.s.pick.max = 1;
                            return;
                        }
                    }
                }
                stage::SACRIFICE => {
                    if let Some(price) = self.price(&item)
                        && let Some(f) = price.sacrifice
                    {
                        let from = self.to_sacrifice(&item, f);
                        return ask(self, from, price.sacrifices, For::SacrificeCost);
                    }
                }
                stage::EXILE => {
                    if let Some(price) = self.price(&item)
                        && let Some(f) = price.exile
                    {
                        let from = self.to_exile(&item, f, price.returns);
                        return ask(self, from, price.exiles, For::ExileCost);
                    }
                }
                stage::DISCARD => {
                    if let Some(price) = self.price(&item).filter(|x| x.discard > 0) {
                        let from = self.to_discard(&item, price);
                        return ask(self, from, price.discard, For::DiscardCost);
                    }
                }
                stage::TAP => {
                    if let Some((f, n)) = self.price(&item).and_then(|x| x.tap_others) {
                        let from = self.to_tap(&item, f);
                        return ask(self, from, n, For::TapCost);
                    }
                }
                stage::CREW => {
                    if self.price(&item).is_some_and(|x| x.crew > 0) {
                        let from = self.crew(&item);
                        ask(self, from, 0, For::CrewCost);
                        self.s.pick.max = from.count_ones() as u8;
                        return;
                    }
                }
                stage::COUNTERS => {
                    if let Some((f, n)) = self.price(&item).and_then(|x| x.remove_from) {
                        let mut from = 0;
                        self.each(f, &self.asks(&item), |x| {
                            from |= ((self.how_many_counters(x) > 0) as u128) << x;
                        });
                        return ask(self, from, n, For::CounterCost);
                    }
                }
                _ => return self.pay_for_it(),
            }
        }
    }

    /// Rule 702.153a: what may be sacrificed as `item` is cast, and the card
    /// with what that triggers.
    fn casualty(&self, item: &Item) -> Option<(F, u16)> {
        (item.kind == Kind::Spell)
            .then(|| {
                self.mods().find_map(|(src, m)| match m {
                    Mod::Casualty(f, creature, card)
                        if self.s.obj(src).controller == item.controller
                            && self.fits(*f, item.source, &self.says(src)) =>
                    {
                        Some((*creature, *card))
                    }
                    _ => None,
                })
            })
            .flatten()
    }

    /// Whether what the spell being cast costs is returned, not exiled.
    pub fn returned_for_cost(&self) -> bool {
        self.price(&self.s.casting).is_some_and(|x| x.returns)
    }

    /// Whether what is sacrificed for casualty is being picked.
    pub fn picks_casualty(&self) -> bool {
        self.s.casting_stage == stage::CASUALTY + 1
    }

    /// The modes of the spell being cast that may be chosen.
    pub(crate) fn list_modes(&self, out: &mut Vec<Choice>) {
        let mut item = self.s.casting;
        for (k, text) in self.table.cards[item.card as usize]
            .modes
            .iter()
            .enumerate()
        {
            item.text = *text;
            if self.can_target(&item)
                && self.affordable_somehow(&item)
                && self.mode_can_be_paid(&item)
            {
                out.push(Choice::Number(k as u16));
            }
        }
    }

    pub(crate) fn list_sacrifice_or_pay(&self, out: &mut Vec<Choice>) {
        let item = self.s.casting;
        if self.affordable_somehow(&item) {
            out.push(Choice::No);
        }
        let mut g = self.clone_for_costs();
        g.s.sacrifices = true;
        let price = self.table.cards[item.card as usize].additional.as_ref();
        if g.affordable_somehow(&item) && g.other_costs(&item, price.unwrap()) {
            out.push(Choice::Yes);
        }
    }

    pub(crate) fn chose_target(&mut self, n: u8, t: Tgt) {
        let item = &mut self.s.casting;
        item.targets[n as usize] = t;
        item.chosen = n + 1;
        let item = *item;
        if self.wants(&item, n + 1) {
            self.s.pending = Pending::Target(n + 1);
        } else {
            self.proceed();
        }
    }

    /// Rules 601.2f-i / 602.2b: all chosen, it is paid for and goes on the
    /// stack.
    fn pay_for_it(&mut self) {
        let mut item = self.s.casting;
        let (i, p) = (item.source, item.controller);
        let cost = self.cost(&item);
        let price = self.price(&item).copied();
        let (on, busy) = (self.spent(&item), self.busy(&item, price.as_ref()));
        self.s.had_len = 0;
        *self.known.due() = life_due(&item, price.as_ref());
        if item.kind == Kind::Spell {
            self.s.paid[i as usize] = Paid::default();
        }
        let cost = if self.table.asks_paid && item.kind == Kind::Spell && {
            let asks = |i: u8| self.s.card(self.table, i).asks_hues;
            let theirs = |i: &&u8| self.s.obj(**i).controller == p && asks(**i).1;
            asks(i).0 || self.s.battlefield.iter().any(|i| theirs(&i))
        } {
            self.colorful(p, &cost, on, busy)
        } else {
            cost
        };
        // It may be gone once it's cast.
        let casualty = match self.s.casualty {
            NONE => None,
            _ => self.casualty(&item).map(|x| x.1),
        };
        self.pay(p, &cost, on, busy);
        *self.known.due() = 0;
        if casualty.is_some() {
            self.sacrifice(&[self.s.casualty]);
        }
        if let Some(price) = price {
            self.pay_price(&mut item, &price);
        }
        self.s.id += 1;
        item.id = self.s.id;
        let by;
        if item.kind == Kind::Spell {
            let until = End::CastOf(i, item.generation);
            if self.s.lasting[..self.s.lasting_len as usize]
                .iter()
                .any(|l| l.until == until)
            {
                self.end_lasting(|l| l.until == until);
                self.s.dirty = true;
            }
            let from = self.s.obj(i).zone;
            let host = self.s.obj(i).host;
            if from == Zone::Exile && host != NONE {
                // Rule 723.3c: it's a copy that is cast now, no longer that
                // of a prepared permanent.
                self.s.at(host).prepared = NONE;
            }
            let o = *self.s.obj(i);
            let permanent = self.s.card(self.table, i).is(ty::PERMANENT);
            let exiled = self.s.exiled_after >> i & 1 != 0 && o.may_play == p
                || matches!(self.instruction(), Some(Op::CastTarget(_, true)));
            self.s.had_len = 0;
            self.leave_graveyards(&[i]);
            let paid = self.s.paid[i as usize];
            self.s.put(self.table, i, Zone::Stack);
            let sure = std::mem::take(&mut self.s.sure[p as usize]);
            let (hasty, paid) = (o.hasty, paid);
            let nth = self.s.log[0].cast + self.s.log[1].cast;
            let o = self.s.at(i);
            o.controller = p;
            o.under = p;
            o.kicked = item.kicked;
            o.cast = true;
            o.from_hand = from == Zone::Hand;
            o.from_graveyard = from == Zone::Graveyard;
            o.x = item.x;
            if sure {
                o.rules |= rule::UNCOUNTERABLE;
            }
            o.hasty = hasty;
            o.flashback = item.flashback && !permanent || exiled;
            item.generation = o.generation;
            self.s.paid[i as usize] = Paid {
                x: item.x,
                nth,
                ..paid
            };
            by = self.s.target(i);
            // Triggers of the mana spent on it are about it as a spell, and
            // come after those of its other costs (601.2h-i).
            let was = Tgt::Object(i, item.generation.wrapping_sub(1));
            let all = &mut self.s.triggers.at[..self.s.triggers.len as usize];
            if all.iter().any(|t| t.triggering == was) {
                all.sort_by_key(|t| t.triggering == was);
            }
            for t in all.iter_mut().filter(|t| t.triggering == was) {
                t.triggering = by;
            }
        } else {
            let a = self.activated_of(&item);
            self.s.full |= (a.once_per_turn || a.once_ever) && item.number > 7;
            let o = self.s.at(i);
            if o.generation == item.generation {
                o.used |= (a.once_per_turn as u8) << (item.number & 7);
                o.ever |= (a.once_ever as u8) << (item.number & 7);
            }
            if a.mana {
                self.s.paying = 0;
                self.s.receives = p;
                self.s.passes = 0;
                return self.resolve(item);
            }
            by = Tgt::Ability(item.id);
        }
        if !self.s.stack.push(item) {
            self.s.full = true;
        }
        self.targeted(&item, by);
        if let Some((n, minus_x)) = price.and_then(|x| Some((x.loyalty?, x.minus_x))) {
            self.s.log[p as usize].loyalty += 1;
            let taken = if minus_x {
                item.x as i32
            } else {
                -(n as i32).min(0)
            };
            self.fire(Event::Loyalty(p, i, taken));
        }
        if item.kind == Kind::Spell {
            let spell = self.is_a(i, ty::INSTANT | ty::SORCERY);
            let creature = self.is_a(i, ty::CREATURE);
            let colors = self.looks(i).colors;
            let log = &mut self.s.log[p as usize];
            log.hues |= colors;
            log.spells += spell as u8;
            log.cast += 1;
            log.noncreature += !creature as u8;
            if spell {
                let mut k = 0;
                while k < self.s.watching.len() {
                    if self.s.watching[k].controller == p {
                        let mut t = self.s.watching.remove(k);
                        t.triggering = by;
                        self.queue(t);
                    } else {
                        k += 1;
                    }
                }
            }
            // Rule 113.6j: this one works on the stack.
            if self.s.card(self.table, i).cast_trigger {
                self.fire_at(Event::Casts(p, i), i);
            }
            if casualty.is_some() || !self.s.mods.is_empty() {
                let mut given = List::<8>::default();
                let mut cards = [0; 8];
                for (src, m) in self.mods() {
                    if let Mod::CastTrigger(f, card) = m
                        && self.s.obj(src).controller == p
                        && self.fits(*f, i, &self.says(src))
                        && given.len() < cards.len()
                    {
                        cards[given.len()] = *card;
                        given.push(src);
                    }
                }
                for card in cards.into_iter().take(given.len()).chain(casualty) {
                    self.trigger_by_hand(card, i, p);
                }
            }
            self.fire(Event::Casts(p, i));
        }
        self.s.passes = 0;
        self.s.sacrifices = false;
        self.s.paying = 0;
        if self.s.resolving.is_some() {
            self.go_on();
        } else {
            self.priority(p);
        }
    }

    pub(crate) fn activated_of(&self, item: &Item) -> &'a Activated {
        let card = &self.table.cards[item.card as usize];
        card.activated.iter().find(|a| a.text == item.text).unwrap()
    }

    /// Permanents that trigger on becoming targets do.
    pub(crate) fn targeted(&mut self, item: &Item, by: Tgt) {
        if self.s.listeners[9] == 0 {
            return;
        }
        for (n, t) in item.chosen().iter().enumerate() {
            if let Some(i) = self.s.found(*t)
                && self.s.obj(i).zone == Zone::Battlefield
                && !item.chosen()[..n].contains(t)
            {
                self.fire_at(Event::Targeted(i, by, item.controller), i);
            }
        }
    }

    /// Pays all of `price` but the mana, with what was chosen for it.
    fn pay_price(&mut self, item: &mut Item, price: &Price) {
        let (i, p) = (item.source, item.controller);
        let chosen = self.s.pick.taken;
        // Rule 119.4.
        self.lose(p, price.life as i32);
        if price.life_x {
            self.lose(p, item.x as i32);
        }
        if price.tap {
            self.tap(i, true);
        }
        if price.tap_others.is_some() || price.crew > 0 {
            for &x in chosen.iter() {
                self.tap(x, true);
            }
        }
        if let Some(n) = price.loyalty {
            let o = self.s.at(i);
            o.spoke = true;
            if price.minus_x {
                self.uncounter(i, Counter::Loyalty, item.x);
            } else if n >= 0 {
                self.pay_counters(i, Counter::Loyalty, n as i32, p);
            } else {
                self.uncounter(i, Counter::Loyalty, n.unsigned_abs());
            }
        }
        if let Some((kind, n)) = price.remove {
            self.uncounter(i, kind, n);
        }
        if let Some((kind, n)) = price.put {
            self.pay_counters(i, kind, n as i32, p);
        }
        if price.remove_from.is_some() {
            for &x in chosen.iter() {
                if let Some((kind, _)) = self.any_counters(x).iter().find(|k| k.1 > 0) {
                    self.uncounter(x, *kind, 1);
                }
            }
        }
        if price.sacrifice.is_some() {
            item.paid = self.s.target(chosen[0]);
            self.sacrifice(&chosen);
        }
        if price.exile.is_some() {
            let to = if price.returns {
                Zone::Hand
            } else {
                Zone::Exile
            };
            self.send(&chosen, to);
        }
        if price.discard > 0 {
            self.discard(p, &chosen, p);
            item.paid = self.s.target(chosen[0]);
        }
        if price.sacrifice_this {
            self.sacrifice(&[i]);
        }
        // Rule 113.7a: its ability may ask what it was.
        if (price.discard_this || price.exile_this) && self.s.obj(i).zone != Zone::Battlefield {
            self.remember(i);
        }
        if price.discard_this {
            self.discard(p, &[i], p);
        }
        if price.exile_this {
            let held = self.s.obj(i).zone == Zone::Hand;
            self.send(&[i], Zone::Exile);
            if held {
                item.paid = self.s.target(i);
            }
        }
        if price.return_this {
            self.send(&[i], Zone::Hand);
        }
        // Rule 400.7j: its ability finds it where that put it.
        item.looks_back |= item.kind != Kind::Spell && self.s.obj(i).generation != item.generation;
    }

    // Costs paid as something resolves.

    /// Whether `p` can pay `price`.
    pub(crate) fn can_pay(&self, p: u8, price: &Price) -> bool {
        self.payable(p, &price.mana.with_x(0), Spent::Other, Busy::default())
            && self.s.life[p as usize] >= price.life as i32
            && self.s.hand[p as usize].len() >= price.discard as usize
            && price
                .sacrifice
                .is_none_or(|f| self.of_theirs(p, f).count_ones() >= price.sacrifices as u32)
    }

    /// What `f` is about among what `p` controls.
    pub(crate) fn of_theirs(&self, p: u8, f: F) -> u128 {
        let item = self.s.resolving.map_or(NO_ITEM, |x| x.0);
        let mut set = 0;
        self.each(f, &self.asks(&item), |x| {
            set |= ((self.s.obj(x).controller == p) as u128) << x;
        });
        set
    }
}

/// The life `item`, whose price this is, costs besides its mana.
fn life_due(item: &Item, price: Option<&Price>) -> i32 {
    price.map_or(0, |x| {
        x.life as i32 + if x.life_x { item.x as i32 } else { 0 }
    })
}
