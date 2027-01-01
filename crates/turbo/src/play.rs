//! A game being played: what a player may choose, what each choice leads to,
//! and priority, the stack and the turn.
use crate::cards::*;
use crate::events::Event;
use crate::mana::{Had, Known, Paid};
use crate::state::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    Pass,
    /// Play this land.
    Land(u8),
    Cast(u8, Way),
    /// This object's activated ability at this place.
    Activate(u8, u8),
    /// `Tgt::None` for "up to one", or no more: no target.
    Target(Tgt),
    /// It's kicked; they do it, or pay; lethal damage; the card stays on top.
    Yes,
    No,
    /// Attack this planeswalker, or the player (`PLAYER`).
    Attack(u8),
    Block(u8),
    /// One of the objects to pick from, or no more of them.
    Take(u8),
    Done,
    /// {X}, a mode, a colour, a subtype, a name.
    Number(u16),
}

/// A game being played: the state, and what may be chosen now.
pub struct Game<'a> {
    pub table: &'a Table,
    pub s: State,
    pub options: Vec<Choice>,
    /// Stop where there's one option too, to compare with another engine.
    pub every_stop: bool,
    /// Whether the player who has priority passes whatever they could do: then
    /// nobody is asked, and what they could do isn't even listed.
    pub passes: Option<Passes>,
    /// The mana abilities used for the last cost.
    pub paid: Vec<Paid>,
    /// How the next cost is paid, if someone else has said so.
    pub by_hand: Option<ByHand>,
    /// A player who may divide damage as the rules allow: they're asked about
    /// an attacker with trample and one blocker too, and `divide` answers.
    pub divides: Option<u8>,
    /// The life each player lost to the damage being dealt.
    pub(crate) lost: [i32; 2],
    /// Its sources with lifelink, who gains, and how much.
    pub(crate) linked: Vec<(u8, u8, i32)>,
    /// The permanents it's dealt to, if anything triggers on that, and how
    /// much.
    pub(crate) received: Vec<(u8, i32)>,
    pub(crate) known: Known,
    /// The mana of the player whose options are being listed.
    pub(crate) had: Option<Box<Had>>,
}

pub type Passes = fn(&Game) -> bool;

/// The mana abilities to use, and what is left of the mana after.
#[derive(Clone, Debug)]
pub struct ByHand {
    pub paid: Vec<Paid>,
    pub pool: [u8; 6],
    pub kept: [u8; 6],
}

impl Clone for Game<'_> {
    fn clone(&self) -> Self {
        Game {
            table: self.table,
            s: self.s,
            options: self.options.clone(),
            every_stop: self.every_stop,
            passes: self.passes,
            paid: self.paid.clone(),
            by_hand: self.by_hand.clone(),
            divides: self.divides,
            lost: self.lost,
            linked: self.linked.clone(),
            received: self.received.clone(),
            known: self.known.clone(),
            had: None,
        }
    }
    /// The state is large: copied once, and never moved.
    fn clone_from(&mut self, g: &Self) {
        self.table = g.table;
        self.s = g.s;
        self.options.clone_from(&g.options);
        self.every_stop = g.every_stop;
        self.passes = g.passes;
        self.paid.clone_from(&g.paid);
        self.by_hand.clone_from(&g.by_hand);
        self.divides = g.divides;
        self.lost = g.lost;
        self.linked.clone_from(&g.linked);
        self.received.clone_from(&g.received);
    }
}

/// Rule 104.4b: after so many choices without the stack ever being empty it's a
/// loop, and the game a draw. A player who could do something else has had
/// time to: one that can't be stopped is no other for having the option.
const LOOP: u16 = 2000;

impl<'a> Game<'a> {
    pub fn new(table: &'a Table, s: State, every_stop: bool) -> Self {
        let mut g = Game {
            table,
            s,
            options: Vec::with_capacity(OBJECTS),
            every_stop,
            passes: None,
            paid: Vec::with_capacity(16),
            by_hand: None,
            divides: None,
            lost: [0; 2],
            linked: Vec::new(),
            received: Vec::new(),
            known: Known::default(),
            had: None,
        };
        g.ask_begin(None);
        g.settle();
        g
    }

    /// Rule 103.6a: the starting player's cards first, then the other's; and
    /// then the first turn begins.
    fn ask_begin(&mut self, after: Option<u8>) {
        let first = self.s.active;
        let mut passed = after.is_none();
        for p in [first, 1 - first] {
            for k in 0..self.s.hand[p as usize].len() {
                let i = self.s.hand[p as usize][k];
                if passed && self.s.card(self.table, i).begins_on_battlefield {
                    self.s.player = p;
                    self.s.pending = Pending::Begin(i);
                    return;
                }
                passed |= after == Some(i);
            }
            if !passed {
                continue;
            }
            for k in 0..self.s.entering.len() {
                let i = self.s.entering[k];
                self.s.at(i).under = self.s.obj(i).owner;
            }
            self.arrive();
        }
        for k in 0..self.s.battlefield.len() {
            let i = self.s.battlefield[k];
            self.s.at(i).sick &= self.s.obj(i).controller != first;
        }
        self.enter(Step::Upkeep);
    }

    pub fn over(&self) -> bool {
        self.s.pending == Pending::Over
    }

    /// Makes one of `options`, and goes on to the next choice.
    pub fn choose(&mut self, c: Choice) {
        self.s.known[self.s.player as usize] |= self.s.looking_at();
        self.make(c);
        self.settle();
    }

    /// Goes on until there is a choice to make.
    fn settle(&mut self) {
        loop {
            if self.s.pending == Pending::Priority && self.passes.is_some_and(|f| f(self)) {
                self.make(Choice::Pass);
                continue;
            }
            self.list();
            if self.s.stack.is_empty() {
                self.s.forced = 0;
            } else {
                self.s.forced += 1;
                if self.s.forced == LOOP {
                    self.s.winner = NONE;
                    self.s.pending = Pending::Over;
                    self.options.clear();
                }
            }
            debug_assert!(
                self.over() || !self.options.is_empty(),
                "{:?}",
                self.s.pending
            );
            if self.over() || self.options.len() != 1 || self.every_stop {
                return;
            }
            let only = self.options[0];
            self.make(only);
        }
    }

    // What may be chosen.

    /// Lists the options again, for a state changed from outside.
    pub fn list(&mut self) {
        let mut out = std::mem::take(&mut self.options);
        out.clear();
        let p = self.s.player;
        match self.s.pending {
            Pending::Over => {}
            Pending::Priority => {
                out.push(Choice::Pass);
                if self.may_play(p) {
                    self.begin_list(p);
                    self.list_plays(p, &mut out);
                    self.end_list();
                }
            }
            Pending::Target(n) => {
                let item = self.s.casting;
                self.begin_list(p);
                self.list_targets(&item, n, &mut out);
                self.end_list();
            }
            Pending::TriggerTarget(n) => {
                let item = self.s.triggers[0];
                self.list_targets(&item, n, &mut out);
            }
            Pending::Kick => {
                for (c, kicked) in [(Choice::No, false), (Choice::Yes, true)] {
                    if self.can_go_on(&self.if_kicked(kicked), false) {
                        out.push(c);
                    }
                }
            }
            Pending::Damage(..)
            | Pending::Scry(..)
            | Pending::Surveil(..)
            | Pending::May
            | Pending::Begin(_)
            | Pending::Top(_)
            | Pending::Pile => out.extend([Choice::No, Choice::Yes]),
            Pending::X(most) => {
                let item = self.s.casting;
                // With modes, those come next.
                let aims = |t: &u16| self.table.texts[*t as usize].aims_by_x;
                let modes = &self.table.cards[item.card as usize].modes;
                let by_x = aims(&item.text) || item.kind == Kind::Spell && modes.iter().any(aims);
                for x in 0..=most {
                    if !by_x || self.can_go_on(&Item { x, ..item }, true) {
                        out.push(Choice::Number(x as u16));
                    }
                }
            }
            Pending::Mode => self.list_modes(&mut out),
            Pending::SacrificeOrPay => self.list_sacrifice_or_pay(&mut out),
            Pending::TriggerMode => {
                let item = self.s.triggers[0];
                if self.table.cards[item.card as usize].triggered[item.number as usize].optional {
                    out.push(Choice::Done);
                }
                self.trigger_modes(&item, |k| out.push(Choice::Number(k)));
            }
            Pending::Pick => self.list_pick(&mut out),
            Pending::Branch(n) => out.extend((0..n as u16).map(Choice::Number)),
            Pending::Attack(i) => self.list_attack(i, &mut out),
            Pending::Block(b) => self.list_block(b, &mut out),
            Pending::Pay => {
                out.push(Choice::No);
                if let Some(price) = self.asked_price() {
                    let mut x = 0;
                    while self.can_pay(
                        p,
                        &Price {
                            mana: price.mana.with_x(x),
                            ..*price
                        },
                    ) {
                        if price.mana.x == 0 {
                            out.push(Choice::Yes);
                            break;
                        }
                        out.push(Choice::Number(x as u16));
                        x += 1;
                    }
                }
            }
            Pending::EnterChoice(i) => self.list_enter_choice(i, &mut out),
            Pending::Enchant(i) => {
                for &x in self.s.battlefield.iter() {
                    if self.may_enchant(i, x, p) {
                        out.push(Choice::Take(x));
                    }
                }
            }
            Pending::Retarget(at, n) => self.list_retarget(at, n, &mut out),
            Pending::CastFree => {
                out.push(Choice::Done);
                self.list_free(p, &mut out);
            }
        }
        self.note_full();
        self.options = out;
    }

    /// The instruction being followed.
    pub(crate) fn instruction(&self) -> Option<&'a Op> {
        let (item, at) = self.s.resolving.as_ref()?;
        self.text(item).ops.get(*at as usize)
    }

    /// What the player is asked to pay now.
    pub fn asked_price(&self) -> Option<&'a Price> {
        let (item, at) = self.s.resolving?;
        match self.text(&item).ops[at as usize] {
            Op::Pay(_, price, _) => Some(&self.table.prices[price as usize]),
            _ => None,
        }
    }

    fn list_pick(&self, out: &mut Vec<Choice>) {
        let pick = &self.s.pick;
        let taken = |i: u8| pick.taken.iter().filter(|x| **x == i).count();
        let crew = pick.taken.iter().fold(0u128, |s, i| s | 1 << i);
        let done = match pick.why {
            For::CrewCost => self.crew_power(crew).0 >= self.crew_needs(),
            _ => pick.taken.len() >= pick.min as usize,
        };
        if done {
            out.push(Choice::Done);
        }
        if pick.taken.len() >= pick.max as usize {
            return;
        }
        let mut left = pick.from;
        while left != 0 {
            let i = left.trailing_zeros() as u8;
            left &= left - 1;
            let most = match pick.why {
                For::CounterCost | For::Op(Op::UncounterAny(..)) => {
                    self.how_many_counters(i) as usize
                }
                _ => 1,
            };
            // Rule 701.23i: with different names.
            let again = matches!(pick.why, For::Op(Op::Search { apart: true, .. }))
                && (pick.taken.iter()).any(|x| self.looks(*x).name == self.looks(i).name);
            // One with negative power leaves the others to make up for it.
            let short = pick.why == For::CrewCost && {
                let with = crew | 1 << i;
                let others = self.crew_power(pick.from & !with).1;
                self.crew_power(with).0 + others < self.crew_needs()
            };
            if taken(i) < most && !again && !short {
                out.push(Choice::Take(i));
            }
        }
    }

    fn crew_needs(&self) -> i32 {
        let item = self.s.casting;
        let a = self.activated(item.source, item.number).unwrap().0;
        a.price.crew as i32
    }

    fn list_enter_choice(&self, i: u8, out: &mut Vec<Choice>) {
        let you = self.s.obj(i).under;
        match self.chooses(i) {
            AsEnters::Behold(_) => out.extend([Choice::No, Choice::Yes]),
            AsEnters::Color => out.extend((0..5).map(Choice::Number)),
            AsEnters::CreatureType => {
                let mut all = 0;
                for o in &self.s.objects {
                    if o.zone != Zone::Nowhere && !o.token && o.owner == you {
                        all |= self.table.cards[o.card as usize].subtypes;
                    }
                }
                all &= self.table.creature_types();
                if all == 0 {
                    all = self.table.creature_types();
                    all &= all.wrapping_neg();
                }
                while all != 0 {
                    out.push(Choice::Number(all.trailing_zeros() as u16));
                    all &= all - 1;
                }
            }
            AsEnters::CardName => {
                for o in &self.s.objects {
                    let name = Choice::Number(self.table.cards[o.card as usize].name_id);
                    if o.zone != Zone::Nowhere && !o.token && o.owner != you && !out.contains(&name)
                    {
                        out.push(name);
                    }
                }
                // They have no card: any other name is as good.
                if out.is_empty() {
                    out.push(Choice::Number(self.s.card(self.table, i).name_id));
                }
            }
            // Of the other's lands, those that have been seen.
            AsEnters::LandName => {
                for of in [1 - you, you] {
                    for o in &self.s.objects {
                        let card = &self.table.cards[o.card as usize];
                        let name = Choice::Number(card.name_id);
                        let seen = !matches!(o.zone, Zone::Nowhere | Zone::Hand | Zone::Library);
                        let there = (seen || of == you && o.zone != Zone::Nowhere)
                            && !o.token
                            && o.owner == of;
                        if there && card.is(ty::LAND) && !out.contains(&name) {
                            out.push(name);
                        }
                    }
                    if !out.is_empty() {
                        break;
                    }
                }
            }
        }
    }

    /// What is chosen for `i` as it enters, or later.
    pub(crate) fn chooses(&self, i: u8) -> AsEnters {
        let card = self.s.card(self.table, i);
        card.as_enters.or(card.chooses).unwrap()
    }

    // What a choice does.

    fn make(&mut self, c: Choice) {
        self.choose_now(c);
        self.note_full();
    }

    fn choose_now(&mut self, c: Choice) {
        let p = self.s.player;
        let yes = c == Choice::Yes;
        match (self.s.pending, c) {
            (Pending::Priority, Choice::Pass) => self.pass(),
            (Pending::Priority, Choice::Land(i)) => self.play_land(i, p),
            (Pending::Priority | Pending::CastFree, Choice::Cast(i, way)) => {
                let i = match self.instruction() {
                    Some(Op::CastCopies(_) | Op::CastCopyOf)
                        if self.s.pending == Pending::CastFree =>
                    {
                        self.copy_to_cast(i, p)
                    }
                    _ => i,
                };
                self.begin_cast(i, p, way)
            }
            (Pending::CastFree, _) => self.answered(0),
            (Pending::Priority, Choice::Activate(i, k)) => self.begin_activate(i, k, p),
            (Pending::Kick, _) => {
                self.s.casting = self.if_kicked(yes);
                self.proceed();
            }
            (Pending::X(_), Choice::Number(n)) => {
                self.s.casting.x = n as u8;
                self.proceed();
            }
            (Pending::Mode, Choice::Number(k)) => {
                let item = &mut self.s.casting;
                item.text = self.table.cards[item.card as usize].modes[k as usize];
                self.proceed();
            }
            (Pending::SacrificeOrPay, _) => {
                self.s.sacrifices = yes;
                self.proceed();
            }
            (Pending::Target(n), Choice::Target(t)) => self.chose_target(n, t),
            (Pending::TriggerMode, Choice::Done) => {
                self.s.triggers.remove(0);
                self.after_trigger(false);
            }
            (Pending::TriggerMode, Choice::Number(k)) => {
                let item = self.s.triggers[0];
                let t = &self.table.cards[item.card as usize].triggered[item.number as usize];
                self.s.triggers.at[0].text = t.modes[k as usize];
                if t.modes_once && self.s.obj(item.source).generation == item.generation {
                    self.s.at(item.source).modes |= 1 << k;
                }
                self.after_trigger(true);
            }
            (Pending::TriggerTarget(n), Choice::Target(t)) => {
                let item = &mut self.s.triggers.at[0];
                item.targets[n as usize] = t;
                item.chosen = n + 1;
                let item = *item;
                if self.wants(&item, n + 1) {
                    self.s.pending = Pending::TriggerTarget(n + 1);
                } else {
                    self.stack_trigger();
                    self.after_trigger(false);
                }
            }
            (Pending::Pick, c) => {
                if let Choice::Take(i) = c {
                    self.s.pick.taken.push(i);
                    if self.s.pick.taken.len() < self.s.pick.max as usize {
                        return;
                    }
                }
                self.picked();
            }
            (Pending::Attack(i), c) => {
                if let Choice::Attack(what) = c {
                    self.s.at(i).attacking = what;
                }
                self.ask_attack(Some(i));
            }
            (Pending::Block(i), c) => {
                if let Choice::Block(a) = c {
                    self.s.at(i).blocking = a;
                }
                self.ask_block(Some(i));
            }
            (Pending::Damage(a, n), _) => self.assign(a, n, yes),
            (Pending::Scry(k, left), _) => {
                let library = &mut self.s.library[p as usize];
                let mut k = k;
                if yes {
                    k += 1;
                } else {
                    let i = library[library.len() - 1 - k as usize];
                    library.remove(i);
                    library.insert_first(i);
                }
                if left > 1 {
                    self.s.pending = Pending::Scry(k, left - 1);
                } else {
                    self.answered(0);
                }
            }
            (Pending::Surveil(k, left), _) => {
                let library = &self.s.library[p as usize];
                let i = library[library.len() - 1 - k as usize];
                if !yes {
                    self.s.chosen |= 1 << i;
                }
                if left > 1 {
                    self.s.pending = Pending::Surveil(k + 1, left - 1);
                } else {
                    self.answered(0);
                }
            }
            (Pending::Begin(i), _) => {
                if yes {
                    self.s.entering.push(i);
                }
                self.ask_begin(Some(i));
            }
            (Pending::Pay, Choice::Number(x)) => self.answered(1 + x),
            (Pending::May | Pending::Pay | Pending::Top(_) | Pending::Pile, _) => {
                self.answered(yes as u16)
            }
            (Pending::EnterChoice(i), Choice::Number(n)) => {
                self.s.at(i).chosen = n;
                self.resume();
            }
            (Pending::EnterChoice(i), _) => {
                self.s.at(i).chosen = yes as u16;
                self.resume();
            }
            (Pending::Branch(_), Choice::Number(n)) => self.answered(n),
            (Pending::Enchant(i), Choice::Take(x)) => {
                self.s.at(i).host = x;
                self.resume();
            }
            (Pending::Retarget(at, n), Choice::Target(t)) => self.retarget(at, n, t),
            (pending, c) => unreachable!("{c:?} answering {pending:?}"),
        }
    }

    /// Goes back to the instruction that asked.
    fn answered(&mut self, answer: u16) {
        self.s.answer = answer;
        self.s.stage += 1;
        self.go_on();
    }

    /// The objects have been picked.
    fn picked(&mut self) {
        let taken = self.s.pick.taken;
        let set = taken.iter().fold(0u128, |s, i| s | 1 << i);
        match self.s.pick.why {
            For::Cleanup => {
                let p = self.s.player;
                self.discard(p, &taken, p);
                self.finish_cleanup();
            }
            For::Legend => {
                self.s.chosen |= self.s.pick.from & !set;
                self.priority(self.s.receives);
            }
            For::Op(Op::Discard(..) | Op::Sacrifice(..)) => {
                self.s.chosen |= set;
                self.go_on();
            }
            For::Op(_) => {
                self.s.chosen |= set;
                self.s.stage += 1;
                self.go_on();
            }
            _ if self.picks_casualty() => {
                self.s.casualty = taken.first().copied().unwrap_or(NONE);
                self.s.paying = set;
                self.proceed();
            }
            _ => {
                self.s.paying = set;
                if self.s.casualty != NONE {
                    self.s.paying |= 1 << self.s.casualty;
                }
                self.proceed();
            }
        }
    }

    // Priority and the stack.

    /// Rules 117.5 / 704.3: `p` receives priority once state-based actions
    /// and waiting triggers are dealt with.
    pub(crate) fn priority(&mut self, p: u8) {
        self.s.receives = p;
        loop {
            if self.over() || !self.arrive() {
                return;
            }
            let mut changed = match self.state_based() {
                Some(changed) => changed,
                None => return,
            };
            if self.over() {
                return;
            }
            if changed {
                continue;
            }
            if !self.s.triggers.is_empty() {
                self.order_triggers();
                if !self.put_triggers() {
                    return;
                }
                changed = true;
            }
            if !changed {
                break;
            }
            self.s.passes = 0;
        }
        self.s.player = p;
        self.s.pending = Pending::Priority;
    }

    /// Rule 603.3b: the active player's go on the stack first.
    fn order_triggers(&mut self) {
        let n = self.s.triggers.len as usize;
        let active = self.s.active;
        self.s.triggers.at[..n].sort_by_key(|t| t.controller != active);
    }

    /// The modes that may be chosen for a trigger (603.3c).
    fn trigger_modes(&self, item: &Item, mut f: impl FnMut(u16)) {
        let t = &self.table.cards[item.card as usize].triggered[item.number as usize];
        let used = self.s.obj(item.source).modes;
        for (k, text) in t.modes.iter().enumerate() {
            let item = Item {
                text: *text,
                ..*item
            };
            if !(t.modes_once && used >> k & 1 != 0) && self.can_target(&item) {
                f(k as u16);
            }
        }
    }

    fn is_modal(&self, item: &Item) -> bool {
        let card = &self.table.cards[item.card as usize];
        card.triggered
            .get(item.number as usize)
            .is_some_and(|t| t.modal && t.modes.contains(&item.text))
    }

    /// Puts the waiting triggers on the stack; `false` if something is to be
    /// chosen first.
    fn put_triggers(&mut self) -> bool {
        while let Some(t) = self.s.triggers.first().copied() {
            if self.is_modal(&t) {
                let mut any = false;
                self.trigger_modes(&t, |_| any = true);
                if !any {
                    self.s.triggers.remove(0);
                    continue;
                }
                self.s.player = t.controller;
                self.s.pending = Pending::TriggerMode;
                return false;
            }
            if !self.ask_trigger_target() {
                return false;
            }
        }
        true
    }

    /// The first waiting trigger, its mode chosen, goes on the stack or is
    /// removed; `false` if a target is to be chosen first.
    fn ask_trigger_target(&mut self) -> bool {
        let t = self.s.triggers[0];
        // Rule 603.3d: one without a legal target is removed.
        if !self.can_target(&t) {
            self.s.triggers.remove(0);
            return true;
        }
        if self.wants(&t, 0) {
            let mut any = false;
            for n in 0..self.text(&t).targets.len() as u8 {
                if let Some(spec) = self.spec(&t, n) {
                    self.each_legal(spec, &t, |_| {
                        any = true;
                        false
                    });
                }
            }
            if any {
                self.s.player = t.controller;
                self.s.pending = Pending::TriggerTarget(0);
                return false;
            }
        }
        self.stack_trigger();
        true
    }

    fn stack_trigger(&mut self) {
        let item = self.s.triggers.remove(0);
        if !self.s.stack.push(item) {
            self.s.full = true;
        }
        self.targeted(&item, Tgt::Ability(item.id));
    }

    /// Goes on with the others once one has its mode, or its targets.
    fn after_trigger(&mut self, targets: bool) {
        if targets && !self.ask_trigger_target() {
            return;
        }
        // One that triggers on being targeted waits its turn (603.3b).
        self.order_triggers();
        if self.put_triggers() {
            self.s.passes = 0;
            self.priority(self.s.receives);
        }
    }

    /// Rule 117.4.
    fn pass(&mut self) {
        self.s.passes += 1;
        if self.s.passes < 2 {
            return self.priority(1 - self.s.player);
        }
        self.s.passes = 0;
        match self.s.stack.pop() {
            Some(item) => self.resolve(item),
            None => self.next_step(),
        }
    }

    pub(crate) fn cant_lose(&self, p: u8) -> bool {
        self.mods()
            .any(|(src, m)| *m == Mod::CantLose && self.s.obj(src).controller == p)
    }

    /// Rule 704.5: whether any state-based action was performed; `None` if a
    /// player has to choose something first.
    fn state_based(&mut self) -> Option<bool> {
        if !std::mem::take(&mut self.s.dirty) && self.s.varying == 0 {
            return Some(false);
        }
        self.settle_control();
        self.s.dirty = false;
        self.s.had_len = 0;
        let lost = [0, 1].map(|p| {
            (self.s.life[p] <= 0 || self.s.drew_from_empty[p] || self.s.poison[p] >= 10)
                && !self.cant_lose(p as u8)
        });
        // Rule 704.5j.
        let legends = std::mem::take(&mut self.s.chosen);
        if !(lost[0] || lost[1]) && !self.legend_rule(legends) {
            self.s.dirty = true;
            return None;
        }
        self.s.drew_from_empty = [false; 2];
        if lost[0] || lost[1] {
            self.end(match lost {
                [true, true] => NONE,
                [true, false] => 1,
                _ => 0,
            });
            return Some(true);
        }
        let mut dying = All::default();
        let mut destroyed = All::default();
        let mut attached = All::default();
        // Those with counters of two kinds that take each other away.
        let mut both = All::default();
        for k in 0..self.s.battlefield.len() {
            let i = self.s.battlefield[k];
            let o = *self.s.obj(i);
            let looks = self.looks(i);
            self.s.at(i).deathtouched = false;
            if o.own.0 == MINUS && o.own.1 > 0 && o.counters > 0 {
                both.push(i);
            }
            if looks.types & ty::CREATURE != 0 {
                let (_, t) = self.size(i);
                if t <= 0 {
                    dying.push(i);
                    continue;
                } else if (o.damage >= t || o.deathtouched) && !self.has(i, kw::Indestructible) {
                    destroyed.push(i);
                }
            } else if looks.types & ty::PLANESWALKER != 0
                && o.loyalty == 0
                && self.rules(i) & rule::NEEDS_NO_LOYALTY == 0
            {
                dying.push(i);
                continue;
            }
            // Rule 506.4: what's no creature any more is in no combat.
            if looks.types & ty::CREATURE == 0 && (o.attacking != NONE || o.blocking != NONE) {
                self.s.leave_combat(i);
            }
            let enchants = self.s.card(self.table, i).enchants.is_some();
            if enchants && looks.types & ty::ENCHANTMENT != 0 {
                // Rules 704.5m, 303.4d.
                if o.host == NONE
                    || looks.types & ty::CREATURE != 0
                    || !self.may_enchant(i, o.host, o.controller)
                {
                    attached.push(i);
                }
            } else if o.host != NONE
                && (!self.is_creature(o.host)
                    || looks.types & ty::CREATURE != 0
                    || looks.subtypes & self.table.equipment == 0
                    || self.rules(o.host) & rule::PROTECTED != 0)
            {
                // Rules 704.5n, 704.5p.
                self.s.at(i).host = NONE;
                self.s.dirty = true;
            }
        }
        let mut left = legends;
        while left != 0 {
            let i = left.trailing_zeros() as u8;
            left &= left - 1;
            if !dying.contains(&i) {
                dying.push(i);
            }
        }
        if self.table.roles {
            // Rule 704.5z.
            for &i in self.s.battlefield.iter() {
                let role = |i: u8| self.s.card(self.table, i).rules & rule::ROLE != 0;
                let o = self.s.obj(i);
                let newer = |x: &u8| {
                    let x = self.s.obj(*x);
                    (x.host, x.controller) == (o.host, o.controller) && x.stamp > o.stamp
                };
                let mut others = self.s.battlefield.iter().filter(|x| role(**x));
                if role(i) && o.host != NONE && others.any(newer) && !dying.contains(&i) {
                    dying.push(i);
                }
            }
        }
        for &i in destroyed.iter().chain(attached.iter()) {
            if !dying.contains(&i) {
                dying.push(i);
            }
        }
        self.send(&dying, Zone::Graveyard);
        // Rule 704.5q: at the same time, so what dies had all its counters.
        for &i in both.iter().filter(|i| !dying.contains(i)) {
            let o = self.s.at(i);
            let n = o.counters.min(o.own.1 as i32);
            o.counters -= n;
            o.own.1 -= n as u16;
            self.s.dirty = true;
        }
        self.s.dirty |= !dying.is_empty();
        Some(self.s.dirty)
    }

    /// Rule 704.5j: asks which of several legendary permanents of one name a
    /// player keeps, unless they're among `leaving` already.
    fn legend_rule(&mut self, leaving: u128) -> bool {
        let mut seen = [(0u16, 0u8, 0u128); 48];
        let mut n = 0;
        for &i in self.s.battlefield.iter() {
            if self.s.card(self.table, i).supers & sup::LEGENDARY == 0 || leaving >> i & 1 != 0 {
                continue;
            }
            let (name, p) = (self.looks(i).name, self.s.obj(i).controller);
            if self.s.no_legends >> p & 1 != 0 {
                continue;
            }
            match seen[..n].iter_mut().find(|x| x.0 == name && x.1 == p) {
                Some(x) => x.2 |= 1 << i,
                None if n < 48 => {
                    seen[n] = (name, p, 1 << i);
                    n += 1;
                }
                None => self.no_room(),
            }
        }
        for p in [self.s.active, 1 - self.s.active] {
            if let Some(x) = seen[..n].iter().find(|x| x.1 == p && x.2.count_ones() > 1) {
                self.s.chosen = leaving;
                self.s.pick = Pick {
                    from: x.2,
                    min: 1,
                    max: 1,
                    taken: List::default(),
                    why: For::Legend,
                };
                self.s.player = p;
                self.s.pending = Pending::Pick;
                return false;
            }
        }
        true
    }

    // The turn.

    fn next_step(&mut self) {
        let next = match self.s.step {
            // Rule 508.8.
            Step::DeclareAttackers if !self.s.had_attackers => Step::EndOfCombat,
            Step::DeclareAttackers => Step::DeclareBlockers,
            // Rule 510.4.
            Step::DeclareBlockers => {
                let first =
                    self.s.battlefield.iter().any(|&i| {
                        self.in_combat(i) && self.has(i, kw::FirstStrike | kw::DoubleStrike)
                    });
                self.s.struck = 0;
                if first {
                    Step::FirstStrikeDamage
                } else {
                    Step::CombatDamage
                }
            }
            Step::EndOfCombat => {
                self.end_combat();
                if self.s.more_combats > 0 {
                    self.s.more_combats -= 1;
                    Step::BeginningOfCombat
                } else {
                    Step::PostcombatMain
                }
            }
            Step::Untap => Step::Upkeep,
            Step::Upkeep => Step::Draw,
            Step::Draw => Step::PrecombatMain,
            Step::PrecombatMain => Step::BeginningOfCombat,
            Step::BeginningOfCombat => Step::DeclareAttackers,
            Step::FirstStrikeDamage => Step::CombatDamage,
            Step::CombatDamage => Step::EndOfCombat,
            Step::PostcombatMain => Step::End,
            // Rule 514.3a: another one.
            Step::End | Step::Cleanup => Step::Cleanup,
        };
        // Rule 500.5.
        self.s.pool = self.s.lasting_pool;
        self.s.kept = Default::default();
        self.enter(next);
    }

    /// Rule 511.3.
    fn end_combat(&mut self) {
        for k in 0..self.s.battlefield.len() {
            let o = self.s.at(self.s.battlefield[k]);
            // One that has flying, say, only while it attacks may have been
            // more for it.
            let was = o.attacking != NONE || o.blocking != NONE;
            o.attacking = NONE;
            o.blocked = false;
            o.blocking = NONE;
            self.s.dirty |= was;
        }
    }

    pub(crate) fn enter(&mut self, step: Step) {
        self.s.step = step;
        let active = self.s.active;
        match step {
            Step::Untap => {
                for k in 0..self.s.battlefield.len() {
                    let i = self.s.battlefield[k];
                    // Rules 502.3 / 302.6.
                    if self.s.obj(i).controller == active {
                        self.s.at(i).sick = false;
                        if self.s.obj(i).tapped && self.rules(i) & rule::DOESNT_UNTAP == 0 {
                            self.tap(i, false);
                        }
                    }
                }
                self.enter(Step::Upkeep)
            }
            Step::Upkeep | Step::BeginningOfCombat => self.begins(step),
            Step::PrecombatMain | Step::PostcombatMain => {
                self.fire(Event::Step(step, active));
                let mut k = 0;
                while k < self.s.mains.len() {
                    if self.s.mains[k].controller == active {
                        let t = self.s.mains.remove(k);
                        self.queue(t);
                    } else {
                        k += 1;
                    }
                }
                self.priority(active)
            }
            Step::End => {
                self.fire(Event::Step(step, active));
                while !self.s.delayed.is_empty() {
                    let t = self.s.delayed.remove(0);
                    self.queue(t);
                }
                self.priority(active)
            }
            Step::Draw => {
                self.fire(Event::Step(step, active));
                // Rule 103.8a.
                if self.s.turn > 1 {
                    self.draw(active);
                }
                self.priority(active)
            }
            Step::EndOfCombat => self.priority(active),
            Step::DeclareAttackers => self.ask_attack(None),
            Step::DeclareBlockers => self.ask_block(None),
            Step::FirstStrikeDamage => {
                for &i in self.s.battlefield.iter() {
                    if self.in_combat(i) && self.has(i, kw::FirstStrike | kw::DoubleStrike) {
                        self.s.struck |= 1 << i;
                    }
                }
                self.combat_damage()
            }
            Step::CombatDamage => self.combat_damage(),
            Step::Cleanup => {
                let hand = self.s.hand[active as usize];
                let any = self.s.no_max_hand & (1 << active) != 0
                    || self.mods().any(|(src, m)| {
                        *m == Mod::NoMaxHand && self.s.obj(src).controller == active
                    });
                if hand.len() > 7 && !any {
                    let n = hand.len() as u8 - 7;
                    self.s.pick = Pick {
                        from: hand.iter().fold(0u128, |s, i| s | 1 << i),
                        min: n,
                        max: n,
                        taken: List::default(),
                        why: For::Cleanup,
                    };
                    self.s.player = active;
                    self.s.pending = Pending::Pick;
                } else {
                    self.finish_cleanup()
                }
            }
        }
    }

    fn begins(&mut self, step: Step) {
        self.fire(Event::Step(step, self.s.active));
        self.priority(self.s.active);
    }

    /// Rule 724.1.
    pub(crate) fn end_the_turn(&mut self) {
        while let Some(x) = self.s.stack.pop() {
            if x.kind == Kind::Spell {
                self.send(&[x.source], Zone::Exile);
            }
        }
        if let Some((item, _)) = self.s.resolving.take()
            && item.kind == Kind::Spell
            && self.s.obj(item.source).generation == item.generation
        {
            self.send(&[item.source], Zone::Exile);
        }
        self.s.triggers = Items::new();
        self.end_combat();
        self.s.pool = [[0; 6]; 2];
        self.s.lasting_pool = [[0; 6]; 2];
        self.s.kept = Default::default();
        // State-based actions are still checked, but nobody gets priority.
        while let Some(true) = self.state_based() {}
        if !self.over() {
            self.enter(Step::Cleanup);
        }
    }

    /// Rules 514.2 / 514.3, then the next turn (500.1).
    pub(crate) fn finish_cleanup(&mut self) {
        for k in 0..self.s.battlefield.len() {
            let i = self.s.battlefield[k];
            self.s.dirty |= self.s.obj(i).toughness > 0;
            let o = self.s.at(i);
            o.damage = 0;
            o.deathtouched = false;
            o.power = 0;
            o.toughness = 0;
            o.rules = 0;
            o.hasty = false;
        }
        self.s.grew = [0; 2];
        if self.s.lasting_len > 0 {
            self.end_lasting(|l| l.until == End::Turn || l.on == 0);
            self.s.dirty = true;
        }
        self.s.must_block = 0;
        self.s.more = Default::default();
        self.s.dirty |= self.s.no_legends != 0;
        self.s.no_legends = 0;
        self.s.unpreventable = false;
        self.s.themselves_again(self.table);
        self.s.watching = Items::new();
        for p in 0..2 {
            for k in 0..self.s.graveyard[p].len() {
                let i = self.s.graveyard[p][k];
                let turn = self.s.turn;
                let o = *self.s.obj(i);
                if o.flashback || o.may_play != NONE && o.through <= turn {
                    self.s.at(i).flashback = false;
                    self.s.at(i).may_play = NONE;
                    let still = self.s.card(self.table, i).works_in_graveyard();
                    self.s.undead[p] -= !still as u8;
                }
            }
        }
        for k in 0..self.s.exile.len() {
            let i = self.s.exile[k];
            if self.s.obj(i).through <= self.s.turn {
                self.s.at(i).may_play = NONE;
            }
        }
        // Rule 514.3a.
        self.s.receives = self.s.active;
        match self.state_based() {
            None => return,
            Some(changed) => {
                if self.over() {
                    return;
                }
                if changed || !self.s.triggers.is_empty() {
                    return self.priority(self.s.active);
                }
            }
        }
        self.s.active = 1 - self.s.active;
        while self.s.skips[self.s.active as usize] > 0 {
            self.s.skips[self.s.active as usize] -= 1;
            self.s.active = 1 - self.s.active;
        }
        self.s.turn += 1;
        let active = self.s.active;
        if self.s.lasting_len > 0 {
            self.end_lasting(|l| l.until == End::TurnOf(active));
            self.s.dirty = true;
        }
        let command = self.s.command;
        for &i in command.iter() {
            if self.s.obj(i).controller == active && self.s.card(self.table, i).fades {
                self.s.put(self.table, i, Zone::Nowhere);
            }
        }
        self.s.lands_played = 0;
        self.s.more_lands = [0; 2];
        self.s.talks = [None; 2];
        self.s.sure = [false; 2];
        self.s.more_combats = 0;
        self.s.before = std::mem::take(&mut self.s.log);
        self.s.died = 0;
        self.s.dealt_len = 0;
        self.s.pool = [[0; 6]; 2];
        self.s.lasting_pool = [[0; 6]; 2];
        let (battlefield, command) = (self.s.battlefield, self.s.command);
        for list in [&battlefield[..], &command[..]] {
            for &i in list {
                let o = self.s.at(i);
                o.used = 0;
                o.fired = 0;
                o.played = 0;
                o.resolved = 0;
                o.spoke = false;
                o.attacked = false;
            }
        }
        self.enter(Step::Untap);
    }
}
