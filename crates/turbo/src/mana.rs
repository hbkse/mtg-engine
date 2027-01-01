//! Paying mana: which sources there are, whether they pay for a cost, and
//! which ones are tapped for it.
use crate::cards::*;
use crate::cast::MOST_X;
use crate::look::Asks;
use crate::play::{ByHand, Game};
use crate::state::*;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};

/// What mana is spent on (106.6).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) enum Spent {
    Spell(u8),
    AbilityOf(u8),
    /// What something asks for as it resolves.
    Other,
    /// Whatever there is, to ask what sources there are.
    Anything,
}

/// The mana of a player for a list of all they could do: the same for nearly
/// all of it, so it's found once, and only if something there costs any.
#[derive(Default)]
pub(crate) struct Had {
    /// While the list is made, whose it is.
    of: Option<u8>,
    all: OnceLock<Hads>,
}

struct Hads {
    /// Those it comes from.
    slots: u128,
    /// Some of it is only for some things.
    choosy: bool,
    all: Sources,
}

/// What `Game::spend` has found no way to go on from: the sources used, the
/// mana left in the pool, and how much is still needed, of particular colours
/// and in all. The same sources in another order lead to the same place, and
/// there are far too many orders to go through them all.
#[derive(Default)]
struct Failed {
    times: u32,
    from: std::collections::HashSet<(u64, Pool, u8, u8)>,
}

impl Failed {
    /// Most costs are paid, or found not to be, long before this helps.
    const SOON: u32 = 64;

    fn add(&mut self, state: (u64, Pool, u8, u8)) {
        self.times += 1;
        if self.times > Failed::SOON {
            self.from.insert(state);
        }
    }

    fn has(&self, state: &(u64, Pool, u8, u8)) -> bool {
        self.times > Failed::SOON && self.from.contains(state)
    }
}

/// The mana there is while a cost is paid: first what's only for some things,
/// this one among them, then the rest.
type Pool = [[u8; 6]; 2];

/// Among what's needed: mana of any kind that a mana ability costs, which what's
/// only for the spell can't pay (106.6).
const FOR_ABILITY: u8 = 1 << 6;

/// One way to use a source: so much mana of one of these colours.
#[derive(Copy, Clone, Debug, Default)]
struct Way1 {
    colors: u8,
    n: u8,
    /// Which mana ability: of which card, and where among its own.
    holder: u16,
    ability: u8,
    /// It makes `State::more` of this player's besides.
    more: u8,
    /// The mana it costs.
    costs: u8,
}

/// In `Way1::holder`: a creature tapped for convoke (702.51a), for a mana of
/// one of its colours or a generic one: a colourless one here, as no spell
/// with convoke asks for that.
const CONVOKE: u16 = u16::MAX;
static CONVOKES: ManaAbility = ManaAbility {
    index: 0,
    price: Price {
        tap: true,
        ..NO_PRICE
    },
    makes: Makes::Chosen,
    only_for: None,
    rider: None,
    once_per_turn: false,
};

#[derive(Copy, Clone, Debug)]
struct Source {
    slot: u8,
    ways: [Way1; 3],
    len: u8,
    /// How much it's to be spared: lands first, then what else taps, then
    /// what's lost by it.
    order: u8,
    /// Some of its mana is only for some things, or costs mana.
    only: bool,
    costs: bool,
}

const NO_SOURCE: Source = Source {
    slot: NONE,
    ways: [Way1 {
        colors: 0,
        n: 0,
        holder: 0,
        ability: 0,
        more: NONE,
        costs: 0,
    }; 3],
    len: 0,
    order: 0,
    only: false,
    costs: false,
};

impl Source {
    /// One mana, of any of these colours.
    fn single(&self) -> bool {
        self.ways[..self.len as usize].iter().all(|w| w.n == 1)
    }
    fn colors(&self) -> u8 {
        self.ways[..self.len as usize]
            .iter()
            .fold(0, |m, w| m | w.colors)
    }
}

/// The mana `p` could spend on something.
pub(crate) struct Sources {
    /// Of one mana each: how many can make a mana of a colour in each set.
    total: i32,
    of: [i16; 64],
    /// The others, and those that make all kinds at once or cost mana.
    many: [Source; 8],
    many_len: usize,
    fixed: [i32; 6],
    has_fixed: bool,
    filters: i32,
    /// Some of it is only for some things, and some costs mana, which that
    /// can't pay: `pays` may then say a cost can be paid that can't.
    unsure: bool,
}

#[derive(Default)]
pub(crate) struct Known {
    /// The life that the rest of what's being paid for takes, which can't be
    /// paid for mana too (119.4).
    due: AtomicI32,
    /// Whether something had no room.
    full: AtomicBool,
}

/// A copy of a game may go another way.
impl Clone for Known {
    fn clone(&self) -> Self {
        Known::default()
    }
}

impl Known {
    pub(crate) fn due(&mut self) -> &mut i32 {
        self.due.get_mut()
    }

    /// What `f` says while so much life is due.
    pub(crate) fn owing<T>(&self, due: i32, f: impl FnOnce() -> T) -> T {
        let before = self.due.swap(due, Relaxed);
        let said = f();
        self.due.store(before, Relaxed);
        said
    }
}

/// For two sets of colours, all bits if they have one in common, or none.
static MEET: [[i16; 64]; 64] = {
    let mut all = [[0; 64]; 64];
    let mut k = 0;
    while k < 64 * 64 {
        all[k / 64][k % 64] = -(((k / 64) & (k % 64) != 0) as i16);
        k += 1;
    }
    all
};

const NO_SOURCES: Sources = Sources {
    total: 0,
    of: [0; 64],
    many: [NO_SOURCE; 8],
    many_len: 0,
    fixed: [0; 6],
    has_fixed: false,
    filters: 0,
    unsure: false,
};

/// What pays for the same thing in another way.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(crate) struct Busy {
    /// Tapped for it: none of these makes mana for it.
    pub tapped: u128,
    /// Sacrificed for it, or the like: mana is made first (601.2g-h), so
    /// these can be tapped for some, but not sacrificed.
    pub gone: u128,
}

/// A mana ability used: whose, which, the colour chosen, and how much.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Paid {
    pub slot: u8,
    pub holder: u16,
    pub ability: u8,
    pub color: u8,
    pub n: u8,
    /// It made `State::more` too.
    pub more: bool,
}

impl Paid {
    /// A creature tapped for convoke, for one mana.
    pub fn convoked(slot: u8) -> Paid {
        Paid {
            slot,
            holder: CONVOKE,
            ability: 0,
            color: 5,
            n: 1,
            more: false,
        }
    }

    /// It was tapped for convoke, not for mana.
    pub fn convokes(&self) -> bool {
        self.holder == CONVOKE
    }
}

/// Rules 601.2g-h: enough mana of the right colours. Each mana pays for one
/// symbol, so it's a matching of mana to symbols, and this is Hall's
/// condition for one.
fn pays(of: &[i16; 64], total: i32, c: &Cost) -> bool {
    if total < c.total as i32 {
        return false;
    }
    let hybrid = if c.hybrid.1 > 0 { c.hybrid.0 } else { 0 };
    let all = c.mask | hybrid;
    let mut set = all;
    while set != 0 {
        let mut needed = 0;
        let mut k = set;
        while k != 0 {
            needed += c.pips[k.trailing_zeros() as usize];
            k &= k - 1;
        }
        if hybrid != 0 && hybrid & !set == 0 {
            needed += c.hybrid.1;
        }
        if of[set as usize] < needed as i16 {
            return false;
        }
        set = (set - 1) & all;
    }
    true
}

/// Sources of one mana each, of the same colours.
#[derive(Copy, Clone, Default)]
struct Alike {
    colors: u8,
    order: u8,
    slots: u128,
    there: i16,
    used: i16,
}

/// Whether so many of each pay for a cost, as in `pays`.
fn enough(kinds: &[Alike], many: impl Fn(&Alike) -> i16, c: &Cost) -> bool {
    if kinds.iter().map(&many).sum::<i16>() < c.total as i16 {
        return false;
    }
    let hybrid = if c.hybrid.1 > 0 { c.hybrid.0 } else { 0 };
    let all = c.mask | hybrid;
    let mut set = all;
    while set != 0 {
        let pips = |k: usize| (set >> k & 1) as i16 * c.pips[k] as i16;
        let mut needed: i16 = (0..6).map(pips).sum();
        if hybrid != 0 && hybrid & !set == 0 {
            needed += c.hybrid.1 as i16;
        }
        let of = kinds.iter().filter(|k| k.colors & set != 0);
        if of.map(&many).sum::<i16>() < needed {
            return false;
        }
        set = (set - 1) & all;
    }
    true
}

impl<'a> Game<'a> {
    /// `State::full`, where the state isn't to be changed.
    pub(crate) fn no_room(&self) {
        self.known.full.store(true, Relaxed);
    }

    /// Says so in the state after all, and if there's more mana than an {X} is
    /// chosen for.
    pub(crate) fn note_full(&mut self) {
        self.s.full |= std::mem::take(self.known.full.get_mut());
        let much = |pool: &[u8; 6]| pool.iter().map(|n| *n as u16).sum::<u16>() >= MOST_X as u16;
        self.s.full |= self.s.pool.iter().any(much);
    }

    /// Rule 302.6: whether a {T} cost can be paid, if it's untapped.
    pub(crate) fn can_tap(&self, i: u8) -> bool {
        !self.s.obj(i).sick || !self.is_creature(i) || self.has(i, kw::Haste)
    }

    fn has_convoke(&self, on: Spent) -> bool {
        matches!(on, Spent::Spell(x) if self.s.card(self.table, x).convoke)
    }

    /// Every mana source `p` has for `on`, but for those that are busy.
    fn each_source(&self, p: u8, on: Spent, not: Busy, f: &mut dyn FnMut(Source)) {
        let none = not.tapped;
        let convoke = self.has_convoke(on);
        let (more_of, more) = self.s.more[p as usize];
        // Each source that takes life leaves less for the others.
        let mut life = self.s.life[p as usize] - self.known.due.load(Relaxed);
        for &i in self.s.battlefield.iter() {
            let o = self.s.obj(i);
            if o.controller != p || none >> i & 1 != 0 {
                continue;
            }
            // Most have none, or are tapped.
            let mana = &self.s.card(self.table, i).mana;
            if (mana.is_empty() || o.tapped && mana.iter().all(|a| a.price.tap))
                && self.s.statics.is_empty()
                && self.s.lasting_len == 0
                && o.except == [0; 2]
                && o.enters_as == 0
                && !convoke
            {
                continue;
            }
            let mut s = NO_SOURCE;
            s.slot = i;
            let mut takes = 0;
            let convokes = convoke && !o.tapped && self.is_creature(i);
            self.holders(i, does::MANA, |holder, _| {
                for (k, a) in self.table.cards[holder as usize].mana.iter().enumerate() {
                    let used = 1 << (self.table.cards[holder as usize].activated.len() + k);
                    if a.price.tap && (o.tapped || !self.can_tap(i))
                        || a.price.sacrifice_this && not.gone >> i & 1 != 0
                        || a.once_per_turn && o.used & used != 0
                    {
                        continue;
                    }
                    let asks = self.says(i);
                    if let Some((of, abilities)) = a.only_for {
                        let fits = match on {
                            Spent::Spell(x) => self.fits(of, x, &asks),
                            _ if abilities == Abilities::All => true,
                            Spent::AbilityOf(x) => {
                                abilities == Abilities::OfSuch && self.fits(of, x, &asks)
                            }
                            Spent::Other => false,
                            Spent::Anything => true,
                        };
                        if !fits {
                            continue;
                        }
                    }
                    if let Some((kind, n)) = a.price.remove
                        && self.counters(i, kind) < n as i32
                    {
                        continue;
                    }
                    if a.price.life > 0 && life < a.price.life as i32 {
                        continue;
                    }
                    let (colors, n) = match a.makes {
                        Makes::One(m, n) => (m, self.num(n, &asks)),
                        Makes::Chosen => (1 << o.chosen.min(6), 1),
                        Makes::Fixed(each) => (0, each.iter().sum::<u8>() as i32),
                    };
                    // To tap it does as much.
                    if n <= 0 || convokes && a.price.sacrifice_this && (colors, n) == (1 << 5, 1) {
                        continue;
                    }
                    let liked = match (a.rider, on) {
                        (Some(Rider::Copied(f, _) | Rider::Haste(f)), Spent::Spell(x)) => {
                            self.fits(f, x, &asks)
                        }
                        _ => a.only_for.is_some(),
                    };
                    let order = if liked {
                        0
                    } else if a.price.sacrifice_this {
                        6
                    } else if a.price.mana.total > 0 || a.price.remove.is_some() {
                        7
                    } else if self.is_creature(i) {
                        3
                    } else {
                        2
                    };
                    s.order = if s.len == 0 {
                        order
                    } else {
                        s.order.min(order)
                    };
                    if n > MOST_X as i32 || s.len as usize == s.ways.len() {
                        self.no_room();
                        continue;
                    }
                    s.ways[s.len as usize] = Way1 {
                        colors,
                        n: n as u8,
                        holder,
                        ability: k as u8,
                        more: if more != [0; 6] && a.price.tap && {
                            let asks = Asks { you: p, ..asks };
                            self.fits(more_of, i, &asks)
                        } {
                            p
                        } else {
                            NONE
                        },
                        costs: a.price.mana.total,
                    };
                    s.len += 1;
                    s.only |= a.only_for.is_some();
                    s.costs |= a.price.mana.total > 0;
                    takes = takes.max(a.price.life as i32);
                }
            });
            life -= takes;
            if convokes && s.len as usize == s.ways.len() {
                self.no_room();
            } else if convokes {
                s.order = if s.len == 0 { 5 } else { s.order.min(5) };
                s.ways[s.len as usize] = Way1 {
                    colors: self.looks(i).colors | 1 << 5,
                    n: 1,
                    holder: CONVOKE,
                    ability: 0,
                    more: NONE,
                    costs: 0,
                };
                s.len += 1;
            }
            if s.len > 0 {
                f(s);
            }
        }
    }

    fn mana_ability(&self, w: &Way1) -> &'a ManaAbility {
        if w.holder == CONVOKE {
            return &CONVOKES;
        }
        &self.table.cards[w.holder as usize].mana[w.ability as usize]
    }

    /// It makes one mana, for no mana.
    fn plain(&self, w: &Way1) -> bool {
        w.n == 1 && self.mana_ability(w).price.mana.total == 0
    }

    pub(crate) fn sources(&self, p: u8, on: Spent, not: Busy) -> Sources {
        self.gather(p, on, |f| self.each_source(p, on, not, f))
    }

    /// Until `end_list` the mana of `p` stays as it is.
    pub(crate) fn begin_list(&mut self, p: u8) {
        let had = self.had.get_or_insert_default();
        had.of = Some(p);
        had.all.take();
    }

    /// All the mana of `p`.
    fn all_mana(&self, p: u8) -> Hads {
        let (mut slots, mut choosy) = (0, false);
        let all = self.gather(p, Spent::Anything, |f| {
            self.each_source(p, Spent::Anything, Busy::default(), &mut |s| {
                slots |= 1 << s.slot;
                let ways = &s.ways[..s.len as usize];
                choosy |= ways.iter().any(|w| self.mana_ability(w).only_for.is_some());
                f(s)
            })
        });
        Hads { slots, choosy, all }
    }

    pub(crate) fn end_list(&mut self) {
        if let Some(had) = &mut self.had {
            had.of = None;
        }
    }

    /// All their mana, while a list is made and if it's the same for this.
    fn listed(&self, p: u8, on: Spent, not: Busy) -> Option<&Sources> {
        // What's remembered is for no life due.
        if self.known.due.load(Relaxed) > 0 {
            return None;
        }
        let had = self.had.as_deref().filter(|had| had.of == Some(p))?;
        let had = had.all.get_or_init(|| self.all_mana(p));
        let own = matches!(on, Spent::Spell(x) if self.s.card(self.table, x).convoke);
        let same = !had.choosy && had.slots & (not.tapped | not.gone) == 0 && !own;
        (same && self.s.kept[p as usize].1 == [0; 6]).then_some(&had.all)
    }

    /// The mana `p` has only for such things as this one.
    fn kept(&self, p: u8, on: Spent) -> [u8; 6] {
        let (f, kept) = self.s.kept[p as usize];
        match on {
            Spent::Spell(x) if kept != [0; 6] => {
                let asks = Asks {
                    you: p,
                    ..self.says(x)
                };
                if self.fits(f, x, &asks) { kept } else { [0; 6] }
            }
            _ => [0; 6],
        }
    }

    /// What `p` has in the mana pool, and what each source given to it makes.
    fn gather(&self, p: u8, on: Spent, each: impl FnOnce(&mut dyn FnMut(Source))) -> Sources {
        let mut m = NO_SOURCES;
        // How many are only for some things, cost mana, or both.
        let (mut limited, mut costly, mut both) = (0, 0, 0);
        // First each set of colours by itself, then those that overlap it.
        let mut exactly = [(0u8, 0i16); 24];
        let (room, mut len) = (exactly.len(), 0);
        let mut one = |colors: u8, n: i16| match exactly[..len].iter_mut().find(|x| x.0 == colors) {
            Some(x) => x.1 += n,
            None if len == room => self.no_room(),
            None => {
                exactly[len] = (colors, n);
                len += 1;
            }
        };
        let kept = self.kept(p, on);
        for (c, &n) in self.s.pool[p as usize].iter().enumerate() {
            let n = n + kept[c];
            if n > 0 {
                one(1 << c, n as i16);
                m.total += n as i32;
            }
        }
        each(&mut |s: Source| {
            limited += s.only as u8;
            costly += s.costs as u8;
            both += (s.only && s.costs) as u8;
            let w = &s.ways[0];
            if w.more != NONE {
                m.has_fixed = true;
                for (c, n) in self.s.more[w.more as usize].1.iter().enumerate() {
                    m.fixed[c] += *n as i32;
                }
            }
            let costs = |w: &Way1| self.mana_ability(w).price.mana.total > 0;
            let ways = &s.ways[..s.len as usize];
            if ways.iter().all(costs) {
                m.filters += 1;
                // What it makes is counted as mana of any colour.
                let colors = ways.iter().fold(0, |all, w| all | w.colors);
                m.unsure |= ways.len() > 1 || colors & 31 != 31;
            } else if ways.iter().any(costs) {
                m.unsure = true;
                if m.many_len < m.many.len() {
                    let (mut some, len) = (s, s.len as usize);
                    let paid = some.ways[..len].iter_mut().filter(|w| costs(w));
                    paid.for_each(|w| w.n = 0);
                    m.many[m.many_len] = some;
                    m.many_len += 1;
                } else {
                    self.no_room();
                }
            } else if let Makes::Fixed(each) = self.mana_ability(w).makes {
                m.has_fixed = true;
                for (c, n) in each.iter().enumerate() {
                    m.fixed[c] += *n as i32;
                }
            } else if s.single() && !s.ways[..s.len as usize].iter().any(|w| w.costs > 0) {
                one(s.colors(), 1);
                m.total += 1;
            } else if s.len == 1 && w.colors.count_ones() == 1 {
                one(w.colors, w.n as i16);
                m.total += w.n as i32;
            } else if m.many_len < m.many.len() {
                m.many[m.many_len] = s;
                m.many_len += 1;
            } else {
                self.no_room();
            }
        });
        // One that's both pays only for itself.
        let alone = limited == both && limited <= 1 && costly <= 1;
        m.unsure |= costly > 0 && (kept != [0; 6] || limited > 0 && !alone);
        for (colors, n) in &exactly[..len] {
            let some = &MEET[*colors as usize & 63];
            m.of.iter_mut().zip(some).for_each(|(x, on)| *x += n & on);
        }
        m
    }

    /// What `p` spends to pay `cost`, unless it can't be paid.
    fn payment(&mut self, p: u8, cost: &Cost, on: Spent, not: Busy) -> bool {
        self.paid.clear();
        if cost.total == 0 {
            return true;
        }
        if cost.mono != 0 {
            // As few as it can.
            return cost.each_way().any(|c| self.payment(p, &c, on, not));
        }
        let mut all = [NO_SOURCE; 64];
        let mut n = 0;
        self.each_source(p, on, not, &mut |s| {
            if n < all.len() {
                all[n] = s;
                n += 1;
            } else {
                self.no_room();
            }
        });
        let all = &mut all[..n];
        all.sort_by_key(|s| (s.order, s.colors().count_ones()));
        // What's needed: a colour, one of two, or any.
        let mut needs = [0u8; 64];
        let mut len = 0;
        for (c, n) in cost.pips.iter().enumerate() {
            for _ in 0..*n {
                needs[len] = 1 << c;
                len += 1;
            }
        }
        for _ in 0..cost.hybrid.1 {
            needs[len] = cost.hybrid.0;
            len += 1;
        }
        let colored = len;
        self.s.full |= cost.total as usize > needs.len();
        len = (cost.total as usize).min(needs.len());
        needs[colored..len].fill(63);
        let kept = self.kept(p, on);
        // First without what is lost by it or makes more than it needs to.
        for most in [5, 6, 7] {
            let few: usize = all.iter().filter(|s| s.order <= most).count();
            for many in [false, true] {
                // Looking for a way where there's none takes long.
                let some = self.gather(p, on, |f| {
                    for s in &all[..few] {
                        let mut s = *s;
                        if !many {
                            let (ways, len) = (s.ways, s.len as usize);
                            s.len = 0;
                            for w in ways[..len].iter().filter(|w| self.plain(w)) {
                                s.ways[s.len as usize] = *w;
                                s.len += 1;
                            }
                        }
                        if s.len > 0 {
                            f(s);
                        }
                    }
                });
                if !(some.pays(cost) || many && most == 7) {
                    continue;
                }
                let mut used = 0u64;
                let mut pool = [kept, self.s.pool[p as usize]];
                let mut out = std::mem::take(&mut self.paid);
                let ok = self.spend(
                    &all[..few],
                    many,
                    &needs[..len],
                    colored,
                    &mut used,
                    &mut pool,
                    &mut out,
                    &mut Failed::default(),
                );
                self.paid = out;
                if ok {
                    // Mana that's only for some things stays so.
                    let of = self.made_only();
                    if kept != [0; 6] || of.is_some() {
                        let had = self.s.kept[p as usize];
                        // One kind of them at a time.
                        self.s.full |= of.is_some_and(|f| had.1 != [0; 6] && had.0 != f);
                        let mut left = if kept == [0; 6] { had.1 } else { [0; 6] };
                        for (c, n) in pool[0].iter().enumerate() {
                            left[c] += n;
                        }
                        self.s.kept[p as usize] = (of.unwrap_or(had.0), left);
                    }
                    self.s.pool[p as usize] = pool[1];
                    return true;
                }
                self.paid.clear();
            }
        }
        false
    }

    /// What the mana that the sources used for the cost make is only for.
    fn made_only(&self) -> Option<F> {
        let used = self.paid.iter().rev().filter(|x| !x.convokes());
        let ability = |x: &Paid| &self.table.cards[x.holder as usize].mana[x.ability as usize];
        used.filter_map(|x| ability(x).only_for)
            .map(|(f, _)| f)
            .next()
    }

    /// How much mana of this colour the sources used for the cost make.
    fn made(&self, c: usize) -> u8 {
        let mut n = 0;
        for x in &self.paid {
            n += match x.convokes() {
                true => (x.color as usize == c) as u8,
                false => match self.table.cards[x.holder as usize].mana[x.ability as usize].makes {
                    Makes::Fixed(each) => each[c],
                    _ if x.color as usize == c => x.n,
                    _ => 0,
                },
            };
            if x.more {
                n += self.s.more[self.s.obj(x.slot).controller as usize].1[c];
            }
        }
        n
    }

    /// Finds mana for each of `needs`; the first `colored` are particular.
    #[allow(clippy::too_many_arguments)]
    fn spend(
        &self,
        all: &[Source],
        many: bool,
        needs: &[u8],
        colored: usize,
        used: &mut u64,
        pool: &mut Pool,
        out: &mut Vec<Paid>,
        failed: &mut Failed,
    ) -> bool {
        let Some((&need, rest)) = needs.split_first() else {
            return true;
        };
        // What's needed only ever loses its first or gets one more of any
        // kind, so how many are left says which.
        let state = (*used, *pool, colored as u8, needs.len() as u8);
        if failed.has(&state) {
            return false;
        }
        let left = colored.saturating_sub(1);
        // What's in the pool is spent first.
        let free = need & FOR_ABILITY != 0;
        // What's only for this before what could pay for something else.
        for (from, c) in (free as usize..2).flat_map(|from| (0..6).map(move |c| (from, c))) {
            let spared = from == 1 && !free && pool[0][c] > 0;
            if need & (1 << c) != 0 && pool[from][c] > 0 && !spared {
                pool[from][c] -= 1;
                if self.spend(all, many, rest, left, used, pool, out, failed) {
                    return true;
                }
                pool[from][c] += 1;
                if colored == 0 {
                    failed.add(state);
                    return false;
                }
            }
        }
        for (k, s) in all.iter().enumerate() {
            if *used & (1 << k) != 0 {
                continue;
            }
            for w in &s.ways[..s.len as usize] {
                let a = self.mana_ability(w);
                let fixed = matches!(a.makes, Makes::Fixed(_));
                let only = a.only_for.is_some();
                if !many && !self.plain(w) || !fixed && w.colors & need == 0 || free && only {
                    continue;
                }
                let mut choices = if fixed { 1 } else { w.colors & need };
                // One mana of any colour, or so much of the one that's chosen.
                if colored == 0 && w.n == 1 {
                    choices &= choices.wrapping_neg();
                }
                while choices != 0 {
                    let color = choices.trailing_zeros() as u8;
                    choices &= choices - 1;
                    let before = (*used, *pool, out.len());
                    *used |= 1 << k;
                    let paid = Paid {
                        slot: s.slot,
                        holder: w.holder,
                        ability: w.ability,
                        color,
                        n: w.n,
                        more: w.more != NONE,
                    };
                    if a.price.mana.total > 0 {
                        // It pays for this, and one mana of any kind for it.
                        let mut more = [63 | FOR_ABILITY; 65];
                        more[..rest.len()].copy_from_slice(rest);
                        if self.spend(
                            all,
                            many,
                            &more[..=rest.len()],
                            left,
                            used,
                            pool,
                            out,
                            failed,
                        ) {
                            out.push(paid);
                            return true;
                        }
                        *used = before.0;
                        *pool = before.1;
                        out.truncate(before.2);
                        continue;
                    }
                    match a.makes {
                        Makes::Fixed(each) => {
                            for c in 0..6 {
                                pool[!only as usize][c] += each[c];
                            }
                        }
                        _ => pool[!only as usize][color as usize] += w.n,
                    }
                    if w.more != NONE {
                        for (c, n) in self.s.more[w.more as usize].1.iter().enumerate() {
                            pool[1][c] += n;
                        }
                    }
                    if self.spend(all, many, needs, colored, used, pool, out, failed) {
                        out.insert(before.2, paid);
                        return true;
                    }
                    *used = before.0;
                    *pool = before.1;
                    out.truncate(before.2);
                }
            }
        }
        failed.add(state);
        false
    }

    /// Puts others in place of the sources in `paid`, if those left can then
    /// cast more of what `p` has. Only among sources of one mana each that
    /// are given up as easily.
    fn pay_better(&mut self, p: u8, cost: &Cost, on: Spent, not: Busy) {
        let simple = |x: &Paid| x.n == 1 && !x.more && !x.convokes();
        if self.paid.is_empty()
            || cost.mono != 0
            || self.s.pool[p as usize] != [0; 6]
            || !self.paid.iter().all(simple)
        {
            return;
        }
        // By colours and order: which there are, and how many are used.
        let mut kinds = [Alike::default(); 12];
        let mut len = 0;
        let mut used = 0u128;
        for x in &self.paid {
            used |= 1 << x.slot;
        }
        let mut known = 0u128;
        let mut odd = false;
        self.each_source(p, on, not, &mut |s| {
            let plain = |w: &Way1| self.plain(w) && w.holder != CONVOKE && w.more == NONE;
            if !matches!(s.order, 2 | 3) || !s.ways[..s.len as usize].iter().all(plain) {
                odd |= used >> s.slot & 1 != 0;
                return;
            }
            let is = (s.colors(), s.order);
            let k = kinds[..len].iter().position(|k| (k.colors, k.order) == is);
            let k = match k {
                Some(k) => k,
                None if len < kinds.len() => {
                    (kinds[len].colors, kinds[len].order) = is;
                    len += 1;
                    len - 1
                }
                None => {
                    odd |= used >> s.slot & 1 != 0;
                    return;
                }
            };
            known |= 1 << s.slot;
            kinds[k].slots |= 1 << s.slot;
            kinds[k].there += 1;
            kinds[k].used += (used >> s.slot & 1) as i16;
        });
        let kinds = &mut kinds[..len];
        if odd || kinds.len() < 2 || kinds.iter().all(|k| k.used == k.there) {
            return;
        }
        // What else there is to cast, and how much each counts.
        let mut wants: Vec<(Cost, i32)> = vec![];
        self.wanted(p, on, &mut wants);
        if wants.is_empty() {
            return;
        }
        let worth = |kinds: &[Alike]| {
            let left = |k: &Alike| k.there - k.used;
            let able = |c: &Cost| enough(kinds, left, c);
            let mut sum = 0;
            for (n, (c, w)) in wants.iter().enumerate() {
                if !able(c) {
                    continue;
                }
                sum += 4 * w;
                for (d, v) in &wants[..n] {
                    sum += if able(&c.plus(d)) { w + v } else { 0 };
                }
            }
            let colors = kinds.iter().filter(|k| left(k) > 0);
            sum * 8 + colors.fold(0, |m, k| m | k.colors).count_ones() as i32
        };
        let mut best = worth(kinds);
        let mut changed = false;
        loop {
            let mut better = None;
            for a in 0..kinds.len() {
                for b in 0..kinds.len() {
                    let other = kinds[a].order == kinds[b].order && a != b;
                    if !other || kinds[a].used == 0 || kinds[b].used == kinds[b].there {
                        continue;
                    }
                    kinds[a].used -= 1;
                    kinds[b].used += 1;
                    if enough(kinds, |k| k.used, cost) {
                        let w = worth(kinds);
                        if w > best {
                            best = w;
                            better = Some((a, b));
                        }
                    }
                    kinds[a].used += 1;
                    kinds[b].used -= 1;
                }
            }
            let Some((a, b)) = better else {
                break;
            };
            kinds[a].used -= 1;
            kinds[b].used += 1;
            changed = true;
        }
        if !changed {
            return;
        }
        let mut keep = known;
        for k in kinds.iter() {
            // Those used already first.
            let (mut first, mut then) = (k.slots & used, k.slots & !used);
            for _ in 0..k.used {
                let from = if first != 0 { &mut first } else { &mut then };
                keep &= !(1 << from.trailing_zeros());
                *from &= *from - 1;
            }
        }
        let not = Busy {
            tapped: not.tapped | keep,
            ..not
        };
        let before = self.paid.clone();
        if !self.payment(p, cost, on, not) {
            self.paid = before;
        }
    }

    /// What `p` could still cast or activate with other mana before their
    /// lands untap, and how much each counts.
    fn wanted(&self, p: u8, on: Spent, out: &mut Vec<(Cost, i32)>) {
        let s = &self.s;
        let slow = s.active == p && s.step <= Step::PostcombatMain;
        for &i in s.hand[p as usize].iter() {
            let card = s.card(self.table, i);
            let same = matches!(on, Spent::Spell(x) if x == i);
            if !card.is(ty::LAND) && !same && (slow || card.instant_speed()) {
                out.push((card.cost, 2));
            }
        }
        for &i in s.battlefield.iter() {
            if s.obj(i).controller != p {
                continue;
            }
            for a in &s.card(self.table, i).activated {
                if a.price.mana.total > 0 && (slow || !a.sorcery_speed) && !a.from_hand {
                    out.push((a.price.mana, 1));
                }
            }
        }
    }

    /// It paid with mana of as many colours as can be.
    pub(crate) fn colorful(&self, p: u8, cost: &Cost, on: Spent, not: Busy) -> Cost {
        if cost.mono != 0 || cost.generic == 0 {
            return *cost;
        }
        let of = self.sources(p, on, not);
        let mut sets: Vec<u8> = (1..32).filter(|s| s & cost.mask == 0).collect();
        sets.sort_by_key(|s| std::cmp::Reverse(s.count_ones()));
        let with = |set: u8| {
            let mut c = *cost;
            c.generic = c.generic.checked_sub(set.count_ones() as u8)?;
            c.mask |= set;
            for (k, pip) in c.pips.iter_mut().enumerate() {
                *pip += set >> k & 1;
            }
            self.can(&of, p, &c, on, not).then_some(c)
        };
        sets.into_iter().find_map(with).unwrap_or(*cost)
    }

    /// Whether these `sources` of `p` pay `cost`: looked for, where they may
    /// only seem to.
    fn can(&self, sources: &Sources, p: u8, cost: &Cost, on: Spent, not: Busy) -> bool {
        sources.pays(cost)
            && (!sources.unsure || {
                let mut other = self.clone();
                *other.known.due() = self.known.due.load(Relaxed);
                other.payment(p, cost, on, not)
            })
    }

    /// Whether `p` can pay `cost` for `on`.
    pub(crate) fn payable(&self, p: u8, cost: &Cost, on: Spent, not: Busy) -> bool {
        cost.total == 0
            || match self.listed(p, on, not) {
                Some(all) => self.can(all, p, cost, on, not),
                None => self.can(&self.sources(p, on, not), p, cost, on, not),
            }
    }

    /// What a mana ability does besides making mana.
    fn use_source(&mut self, p: u8, x: Paid, on: Spent, adds_more: bool) {
        if x.convokes() {
            return self.tap(x.slot, true);
        }
        let card = &self.table.cards[x.holder as usize];
        let a = &card.mana[x.ability as usize];
        if adds_more && x.more && a.price.mana.total > 0 {
            // What it costs was paid before.
            for c in 0..6 {
                self.s.pool[p as usize][c] += self.s.more[p as usize].1[c];
            }
        }
        if a.once_per_turn {
            self.s.at(x.slot).used |= 1 << (card.activated.len() + x.ability as usize);
        }
        if let (Some(rider), Spent::Spell(i)) = (a.rider, on) {
            let asks = self.says(x.slot);
            match rider {
                Rider::Haste(f) if self.fits(f, i, &asks) => self.s.at(i).hasty = true,
                Rider::Copied(f, text) if self.fits(f, i, &asks) => self.copied_by(x.slot, text, i),
                _ => {}
            }
        }
        if a.price.tap {
            self.tap(x.slot, true);
        }
        if let Some((kind, n)) = a.price.remove {
            self.uncounter(x.slot, kind, n);
        }
        if a.price.life > 0 {
            self.lose(p, a.price.life as i32);
        }
        if a.price.sacrifice_this {
            self.sacrifice(&[x.slot]);
        }
    }

    /// The ways to make mana with the permanent `i`, whether or not they can
    /// be used now: each as if used for its first colour.
    pub fn makes(&self, i: u8) -> Vec<Paid> {
        let p = self.s.obj(i).controller;
        let (more_of, more) = self.s.more[p as usize];
        let asks = self.says(i);
        let mut out = vec![];
        self.holders(i, does::MANA, |holder, _| {
            for (k, a) in self.table.cards[holder as usize].mana.iter().enumerate() {
                let (color, n) = match a.makes {
                    Makes::One(m, n) => (m.trailing_zeros().min(5) as u8, self.num(n, &asks)),
                    Makes::Chosen => (self.s.obj(i).chosen.min(5) as u8, 1),
                    Makes::Fixed(each) => (0, each.iter().sum::<u8>() as i32),
                };
                let of = Asks { you: p, ..asks };
                out.push(Paid {
                    slot: i,
                    holder,
                    ability: k as u8,
                    color,
                    n: n.clamp(0, 60) as u8,
                    more: more != [0; 6] && a.price.tap && self.fits(more_of, i, &of),
                });
            }
        });
        out
    }

    /// Its player uses a mana ability by itself (605.3a), and has this mana
    /// then; the rest is only for what `Game::kept` says.
    pub fn make_mana(&mut self, x: Paid, by: &ByHand) {
        let p = self.s.player;
        let a = &self.table.cards[x.holder as usize].mana[x.ability as usize];
        if let Some((of, _)) = a.only_for {
            self.s.kept[p as usize].0 = of;
        }
        self.s.pool[p as usize] = by.pool;
        self.s.kept[p as usize].1 = by.kept;
        self.use_source(p, x, Spent::Other, false);
        // Or as something resolves, when they're asked to pay for it.
        if self.s.pending == Pending::Priority {
            self.s.passes = 0;
            self.s.dirty = true;
            self.priority(p);
        }
        self.list();
    }

    /// Pays `cost`, which can be: the mana abilities are used (601.2g), and
    /// what they made is spent.
    pub(crate) fn pay(&mut self, p: u8, cost: &Cost, on: Spent, not: Busy) {
        let pool = self.s.pool[p as usize];
        let kept = self.s.kept[p as usize].1;
        let by_hand = self.by_hand.take();
        if let Some(h) = &by_hand {
            self.paid.clone_from(&h.paid);
            self.s.pool[p as usize] = h.pool;
            self.s.kept[p as usize].1 = h.kept;
        } else {
            let ok = self.payment(p, cost, on, not);
            debug_assert!(ok, "checked when it was offered");
            if self.s.careful >> p & 1 != 0 {
                self.pay_better(p, cost, on, not);
            }
        }
        let by_hand = by_hand.is_some();
        for k in 0..self.paid.len() {
            self.use_source(p, self.paid[k], on, !by_hand);
        }
        if self.table.asks_paid
            && cost.total > 0
            && let Spent::Spell(i) = on
        {
            let mut paid = crate::state::Paid::default();
            let mut spent = [0; 6];
            for c in 0..6 {
                let made = pool[c] + kept[c] + self.made(c);
                let left = self.s.pool[p as usize][c] + self.s.kept[p as usize].1[c];
                let convoked = |x: &&Paid| x.convokes() && x.color as usize == c;
                let convoked = self.paid.iter().filter(convoked).count() as u8;
                spent[c] = made.saturating_sub(left + convoked);
            }
            // What went into making other mana wasn't spent on it.
            for x in self.paid.iter().filter(|x| !x.convokes()) {
                let a = &self.table.cards[x.holder as usize].mana[x.ability as usize];
                for _ in 0..a.price.mana.total {
                    let most = |c: &usize| spent[*c].saturating_sub(cost.pips[*c]);
                    let c = (0..6).rev().max_by_key(most).unwrap();
                    spent[c] = spent[c].saturating_sub(1);
                }
            }
            for (c, n) in spent.into_iter().enumerate() {
                paid.mana += n;
                paid.hues |= ((n > 0 && c < 5) as u8) << c;
            }
            self.s.paid[i as usize] = paid;
        }
        // Mana that lasts until end of turn is spent last.
        for c in 0..6 {
            let left = self.s.pool[p as usize][c];
            let lasting = &mut self.s.lasting_pool[p as usize][c];
            *lasting = (*lasting).min(left);
        }
    }
}

impl Cost {
    /// With {X} so much, what `f` makes of it.
    pub(crate) fn with(&self, x: u8, f: impl FnOnce(Cost) -> Cost) -> Cost {
        Cost {
            x: self.x,
            ..f(self.with_x(x))
        }
    }

    pub(crate) fn with_x(&self, x: u8) -> Cost {
        let more = self.x * x;
        Cost {
            generic: self.generic + more,
            total: self.total + more,
            x: 0,
            ..*self
        }
    }

    pub(crate) fn plus(&self, o: &Cost) -> Cost {
        let mut c = *self;
        for k in 0..6 {
            c.pips[k] += o.pips[k];
        }
        c.generic += o.generic;
        if o.hybrid.1 > 0 {
            c.hybrid = (o.hybrid.0, c.hybrid.1 + o.hybrid.1);
        }
        c.mono |= o.mono;
        c.monos += o.monos;
        c.x += o.x;
        c.mask |= o.mask;
        c.total += o.total;
        c
    }

    /// Rule 118.7: only the generic part.
    pub(crate) fn less(&self, n: i32) -> Cost {
        let less = n.clamp(0, self.generic as i32) as u8;
        let twos = 2 * self.twos() as i32;
        Cost {
            generic: self.generic - less,
            total: self.total - less,
            // Rule 107.4e: two generic mana are what such a symbol may be.
            off: (n - less as i32).clamp(0, twos) as u8,
            ..*self
        }
    }

    /// Rule 118.7c: what there's no such symbol for is taken from the generic
    /// part.
    pub(crate) fn less_mana(&self, of: &Cost) -> Cost {
        let mut c = *self;
        let mut rest = of.generic;
        for k in 0..6 {
            let n = of.pips[k].min(c.pips[k]);
            c.pips[k] -= n;
            c.total -= n;
            rest += of.pips[k] - n;
            if c.pips[k] == 0 {
                c.mask &= !(1 << k);
            }
        }
        c.less(rest as i32)
    }

    /// Rules 107.4e, 601.2b: it with each symbol that is one mana of a colour
    /// or two of any as one of them, those with the least mana first.
    fn each_way(self) -> impl Iterator<Item = Cost> {
        let sets = (0..64).filter(move |s| s & !self.mono == 0);
        // Of those there are more of, so many.
        let most = move |set: u8| if set == 0 { 0 } else { self.monos };
        let mut sets: Vec<(u8, u8)> = sets
            .flat_map(|set| (0..=most(set)).map(move |n| (set, n)))
            .collect();
        sets.sort_by_key(|(s, n)| std::cmp::Reverse(s.count_ones() as u8 + n));
        sets.into_iter().map(move |(colored, more)| {
            let mut c = self;
            c.mono = 0;
            c.monos = 0;
            c.off = 0;
            let twos = 2 * (self.twos() - colored.count_ones() as u8 - more);
            c.generic += twos - twos.min(self.off);
            for (k, pip) in c.pips.iter_mut().enumerate() {
                *pip += (colored >> k & 1) * (1 + more);
            }
            c.mask |= colored;
            c.total = c.generic + c.pips.iter().sum::<u8>() + c.hybrid.1;
            c
        })
    }

    /// Payable with mana of any type.
    pub(crate) fn any(&self) -> Cost {
        // One will do for each symbol that is two of any.
        let n = self.total - self.twos() - self.off / 2;
        Cost {
            generic: n,
            total: n,
            x: self.x,
            ..Cost::default()
        }
    }
}

impl Sources {
    pub(crate) fn pays(&self, c: &Cost) -> bool {
        if c.mono != 0 {
            return c.each_way().any(|c| self.pays(&c));
        }
        if pays(&self.of, self.total, c) {
            return true;
        }
        if self.many_len == 0 && !self.has_fixed && self.filters == 0 {
            return false;
        }
        let mut of = self.of;
        let mut total = self.total;
        if self.has_fixed {
            for (set, n) in of.iter_mut().enumerate() {
                for (k, more) in self.fixed.iter().enumerate() {
                    if set & (1 << k) != 0 {
                        *n += *more as i16;
                    }
                }
            }
            total += self.fixed.iter().sum::<i32>();
        }
        self.with_many(0, &of, total, self.filters, c)
    }

    fn with_many(&self, k: usize, of: &[i16; 64], total: i32, filters: i32, c: &Cost) -> bool {
        if k == self.many_len {
            // Each of these turns one mana into one of any colour.
            return (0..=filters).any(|n| {
                let mut of = *of;
                for (set, x) in of.iter_mut().enumerate().skip(1) {
                    if set & 31 != 0 {
                        *x += n as i16;
                    }
                }
                // The mana spent on it isn't there to match.
                let mut c = *c;
                c.total += n as u8;
                c.generic += n as u8;
                pays(&of, total + n, &c)
            });
        }
        let s = &self.many[k];
        s.ways[..s.len as usize].iter().any(|w| {
            // It costs mana itself.
            if w.n == 0 {
                return self.with_many(k + 1, of, total, filters + 1, c);
            }
            // Only a colour the cost has can matter.
            let mut colors = w.colors & (c.mask | c.hybrid.0);
            if colors == 0 {
                colors = w.colors & w.colors.wrapping_neg();
            }
            (0..6).any(|color| {
                colors & (1 << color) != 0 && {
                    let mut of = *of;
                    for (set, x) in of.iter_mut().enumerate() {
                        if set & (1 << color) != 0 {
                            *x += w.n as i16;
                        }
                    }
                    let mut c = *c;
                    c.total += w.costs;
                    c.generic += w.costs;
                    self.with_many(k + 1, &of, total + w.n as i32, filters, &c)
                }
            })
        })
    }
}
