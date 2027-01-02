//! A game played on this engine and the main one at once: the choices are made
//! here, each is made there too, and what may be chosen and the whole state are
//! compared at every one.
use crate::cards::{Counter, MINUS, Makes, Modes, does, kw, ty};
use crate::mana::Paid;
use crate::play::{Choice, Game};
use crate::state::{For, GONE, Item, Kind, NONE, PLAYER, Pending, State, Tgt, Way, Zone as At};
use mtg_engine_core::stack::StackSource;
use mtg_engine_core::{self as full, queries, *};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Random numbers, the same for the same seed, which isn't 0.
pub struct Random(pub u64);
impl Random {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (((self.0 >> 32) * n as u64) >> 32) as usize
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}

/// Makes the choices, of both players.
pub trait Chooser {
    /// One of the options of `both.g`.
    fn choose(&mut self, both: &Both) -> Choice;

    /// Whether to compare what may be played now, which takes the main engine
    /// most of its time.
    fn compares(&mut self) -> bool {
        false
    }

    /// How this attacker's damage is divided, if it isn't by choices: as
    /// `Game::divide` takes it.
    fn divides(&mut self, _both: &Both, _attacker: ObjectId) -> Option<Vec<(u8, i32)>> {
        None
    }
}

/// Any of them.
struct Any(Random);

impl Chooser for Any {
    fn choose(&mut self, both: &Both) -> Choice {
        both.g.options[self.0.below(both.g.options.len())]
    }
}

/// Which object of the main engine's each slot is, and the other way.
#[derive(Default, Clone)]
pub struct Same {
    pub id: BTreeMap<u8, ObjectId>,
    pub slot: BTreeMap<ObjectId, u8>,
}

impl Same {
    fn add(&mut self, slot: u8, id: ObjectId) {
        self.id.insert(slot, id);
        self.slot.insert(id, slot);
    }
    fn target(&self, t: Tgt) -> full::Target {
        match t {
            Tgt::None => full::Target::Unchosen,
            Tgt::Player(p) => full::Target::Player(PlayerId(p)),
            Tgt::Object(i, _) => full::Target::Object(self.id[&i]),
            Tgt::Ability(_) => unreachable!(),
        }
    }
}

const KEYWORDS: [(u32, Keyword); 13] = [
    (kw::Flying, Keyword::Flying),
    (kw::Reach, Keyword::Reach),
    (kw::Haste, Keyword::Haste),
    (kw::Vigilance, Keyword::Vigilance),
    (kw::Trample, Keyword::Trample),
    (kw::Deathtouch, Keyword::Deathtouch),
    (kw::Lifelink, Keyword::Lifelink),
    (kw::FirstStrike, Keyword::FirstStrike),
    (kw::DoubleStrike, Keyword::DoubleStrike),
    (kw::Menace, Keyword::Menace),
    (kw::Defender, Keyword::Defender),
    (kw::Indestructible, Keyword::Indestructible),
    (kw::Hexproof, Keyword::Hexproof),
];

/// What differs between the two states; objects correspond by their place in
/// their zone.
fn compare(g: &Game, s: &GameState) -> Result<Same, String> {
    let mut same = Same::default();
    let t = &g.s;
    macro_rules! check {
        ($what:expr, $a:expr, $b:expr) => {
            let (a, b) = ($a, $b);
            if a != b {
                return Err(format!("{}: {a:?}, and {b:?} on the main engine", $what));
            }
        };
    }
    // Rule 104.2a: the rest doesn't matter once it's over, and what else
    // state-based actions did at once isn't kept here.
    if let GameStatus::Finished { winner } = s.status {
        check!("over", g.over(), true);
        check!(
            "winner",
            (t.winner != NONE).then_some(t.winner),
            winner.map(|p| p.0)
        );
        return Ok(same);
    }
    let name = |i: u8| t.card(g.table, i).name.to_string();
    let mut zone = |what: &str, a: &[u8], b: &[ObjectId], ordered: bool| -> Result<(), String> {
        // A token that has left the battlefield is there until the next check
        // (704.5d).
        let mut b = b.to_vec();
        b.retain(|i| what == "battlefield" || !s.object(*i).unwrap().card.is_token);
        let ours: Vec<String> = a.iter().map(|i| name(*i)).collect();
        let theirs: Vec<String> = b
            .iter()
            .map(|i| s.object(*i).unwrap().card.name.to_string())
            .collect();
        if ours != theirs {
            differ(what, ours.clone(), theirs.clone())?;
            if ordered {
                return Err(format!(
                    "{what}: in another order: {ours:?}, and {theirs:?} on the main engine"
                ));
            }
        }
        let mut left: Vec<usize> = (0..b.len()).collect();
        for (a, name) in a.iter().zip(&ours) {
            let k = left.iter().position(|k| theirs[*k] == *name).unwrap();
            same.add(*a, b[left.remove(k)]);
        }
        Ok(())
    };
    zone("battlefield", &t.battlefield, &s.battlefield, true)?;
    for p in 0..2 {
        let them = &s.players[p];
        zone(&format!("hand {p}"), &t.hand[p], &them.hand, false)?;
        // The main engine has the top card first.
        let library: Vec<ObjectId> = them.library.iter().rev().copied().collect();
        zone(&format!("library {p}"), &t.library[p], &library, true)?;
        zone(
            &format!("graveyard {p}"),
            &t.graveyard[p],
            &them.graveyard,
            false,
        )?;
    }
    // The copies it has made of cards to offer them.
    let mut exile = s.exile.clone();
    if let Some(Decision::EffectChoice { choice, .. }) = &s.pending {
        exile.retain(|i| match choice {
            EffectChoice::CastOneOfCopies { copies, .. } => !copies.contains(i),
            EffectChoice::CastCopy { copy, .. } => i != copy,
            _ => true,
        });
    }
    zone("exile", &t.exile, &exile, false)?;
    check!("life", t.life, [s.players[0].life, s.players[1].life]);
    check!(
        "poison",
        t.poison.map(u32::from),
        [0, 1].map(|p| s.players[p].poison())
    );
    for p in 0..2 {
        let units = &s.players[p].mana_pool.units;
        let there = MANA.map(|c| units.iter().filter(|u| u.kind == c).count());
        let here = [0, 1, 2, 3, 4, 5].map(|c| (t.pool[p][c] + t.kept[p].1[c]) as usize);
        check!(format!("mana of {p}"), here, there);
    }
    let there = s.stack.iter().map(|x| match &x.source {
        StackSource::Spell(id) => s.object(*id).unwrap().card.name.to_string(),
        StackSource::Ability { source_name, .. } => match &**source_name {
            x if x.contains("mblem") => String::new(),
            x => x.to_string(),
        },
    });
    let there: Vec<String> = there.collect();
    let here = t.stack.iter().enumerate().map(|(k, x)| match x.kind {
        Kind::Spell => g.table.cards[x.card as usize].name.to_string(),
        _ => match &*g.table.cards[t.obj(x.source).card as usize].name {
            "Emblem" => String::new(),
            name => {
                // There it has the name its source had, which an effect may
                // have changed.
                let was = &t.obj(x.source).was;
                let was = match was.generation {
                    0 => "",
                    _ => g.table.name_of(was.looks.name),
                };
                let now = g.table.name_of(g.looks(x.source).name);
                // Or it's a copy of something else by now.
                let then = &*g.table.cards[x.card as usize].name;
                let other = [was, now, then]
                    .into_iter()
                    .find(|n| there.get(k).is_some_and(|x| x == n));
                other.unwrap_or(name).to_string()
            }
        },
    });
    check!("stack", here.collect::<Vec<_>>(), there);
    // A resolving spell can be a target still (608.2n).
    if let (Some((a, _)), Some(b)) = (&t.resolving, &s.paused_resolution)
        && a.kind == Kind::Spell
    {
        same.add(a.source, b.ctx.source);
    }
    for (a, b) in t.stack.iter().zip(&s.stack) {
        match (&b.source, a.kind) {
            (StackSource::Spell(id), Kind::Spell) => same.add(a.source, *id),
            (StackSource::Ability { .. }, Kind::Activated | Kind::Triggered) => {}
            _ => return Err("one's a spell, the other an ability".into()),
        }
        check!("its controller", a.controller, b.controller.0);
    }
    check!("over", g.over(), false);
    // The opening hands come before the first turn.
    if !matches!(t.pending, Pending::Begin(_)) {
        check!("turn", t.turn as u32, s.turn.number);
    }
    check!("active player", t.active, s.turn.active_player.0);
    check!("step", t.step as u8, s.turn.step as u8);
    for (&i, &id) in t.battlefield.iter().zip(&s.battlefield) {
        let (a, b) = (t.obj(i), s.object(id).unwrap());
        let n = name(i);
        check!(format!("{n}'s controller"), a.controller, b.controller.0);
        check!(format!("{n} tapped"), a.tapped, b.tapped);
        for (kind, k) in &b.counters {
            let ours = match kind {
                CounterKind::PlusOnePlusOne => a.counters as u32,
                CounterKind::Loyalty => a.loyalty as u32,
                CounterKind::Named(x) if x.as_str() == "stun" => a.stun as u32,
                CounterKind::MinusOneMinusOne if a.own.0 == MINUS => a.own.1 as u32,
                CounterKind::Named(x) if x.as_str() == g.table.counter_name(a.own.0) => {
                    a.own.1 as u32
                }
                _ => 0,
            };
            check!(format!("{n}'s {kind:?} counters"), ours, *k);
        }
        let all: u32 = b.counters.values().sum();
        check!(
            format!("{n}'s counters"),
            a.counters as u32 + a.loyalty as u32 + a.stun as u32 + a.own.1 as u32,
            all
        );
        let host = (a.host != NONE)
            .then(|| same.id.get(&a.host).copied())
            .flatten();
        // One that's gone is noticed with the next check (704.5m, 704.5n).
        let there = b.attached_to.filter(|x| s.battlefield.contains(x));
        check!(format!("{n} attached to"), host, there);
        let looks = g.looks(i);
        let card = s.characteristics(id).unwrap();
        check!(
            format!("{n}'s name"),
            looks.name,
            g.table.name_id(&card.name)
        );
        for (bit, k) in TYPES {
            check!(
                format!("{n} {k:?}"),
                looks.types & bit != 0,
                card.types.contains(&k)
            );
        }
        for (bit, c) in Color::ALL.iter().enumerate() {
            check!(
                format!("{n} {c:?}"),
                looks.colors >> bit & 1 != 0,
                card.colors.contains(c)
            );
        }
        let has_type = |(k, t): (usize, &String)| {
            let ours = looks.subtypes >> k & 1 != 0;
            (ours != card.has_subtype(t)).then(|| t.clone())
        };
        let wrong: Vec<String> = (g.table.subtype_names.iter().enumerate())
            .filter_map(has_type)
            .collect();
        if !wrong.is_empty() {
            return Err(format!("{n}'s subtypes: {wrong:?} differ"));
        }
        check!(
            format!("the copy {n} prepares"),
            (a.prepared != NONE).then(|| same.id[&a.prepared]),
            b.prepared
        );
        let ours = g.keywords(i);
        for (bit, k) in KEYWORDS {
            check!(
                format!("{n} {k:?}"),
                ours & bit != 0,
                card.has_printed_keyword(k)
            );
        }
        check!(format!("{n} sick"), a.sick, b.summoning_sick);
        if looks.types & ty::CREATURE == 0 {
            continue;
        }
        let (p, tough) = g.size(i);
        check!(
            format!("{n}'s size"),
            (p, tough),
            (s.power(id).unwrap(), s.toughness(id).unwrap())
        );
        check!(format!("{n}'s damage"), a.damage, b.damage);
        if !matches!(t.pending, Pending::Attack(_) | Pending::Block(_)) {
            let at = match a.attacking {
                NONE => None,
                GONE => b.attacking,
                PLAYER => Some(AttackTarget::Player(PlayerId(1 - t.active))),
                w => Some(AttackTarget::Planeswalker(same.id[&w])),
            };
            check!(format!("{n} attacking"), at, b.attacking);
            check!(format!("{n} blocked"), a.blocked, b.blocked);
            let blocks = (a.blocking != NONE && a.blocking != i).then(|| same.id[&a.blocking]);
            let theirs = b
                .blocking
                .iter()
                .copied()
                .find(|x| s.battlefield.contains(x));
            check!(format!("{n} blocking"), blocks, theirs);
        }
    }
    Ok(same)
}

const TYPES: [(u8, CardType); 7] = [
    (ty::CREATURE, CardType::Creature),
    (ty::LAND, CardType::Land),
    (ty::INSTANT, CardType::Instant),
    (ty::SORCERY, CardType::Sorcery),
    (ty::ARTIFACT, CardType::Artifact),
    (ty::ENCHANTMENT, CardType::Enchantment),
    (ty::PLANESWALKER, CardType::Planeswalker),
];

/// The first difference between two lists, in any order.
fn differ<T: Ord + std::fmt::Debug>(
    what: &str,
    mut a: Vec<T>,
    mut b: Vec<T>,
) -> Result<(), String> {
    a.sort();
    b.sort();
    if a == b {
        return Ok(());
    }
    let only = |x: &[T], y: &[T]| -> Vec<String> {
        let mut y: Vec<&T> = y.iter().collect();
        x.iter()
            .filter(|x| match y.iter().position(|y| y == x) {
                Some(i) => {
                    y.remove(i);
                    false
                }
                None => true,
            })
            .map(|x| format!("{x:?}"))
            .collect()
    };
    Err(format!(
        "{what}: only here {:?}, only on the main engine {:?}",
        only(&a, &b),
        only(&b, &a)
    ))
}

/// The game with another state.
pub fn at<'a>(g: &Game<'a>, s: &State) -> Game<'a> {
    let mut g = g.clone();
    g.s = *s;
    g
}

/// The game on both engines.
pub struct Both<'a> {
    pub g: Game<'a>,
    pub s: GameState,
    pub log: Vec<String>,
    /// Each choice made where there was more than one.
    pub choices: Vec<Choice>,
    /// Spells the main engine accepts but doesn't list.
    pub missed: u64,
    /// Which objects are the same, as last compared, and the last timestamp
    /// there was then.
    pub same: Same,
    stamp: u16,
    /// How many actions were made on the main engine: until the next, all
    /// choices are parts of one.
    pub made: u32,
    /// Someone who plays on the main engine (`follow`), and what they've done
    /// there: it's made there in place of what their choices here come to.
    pub person: Option<PlayerId>,
    pub given: VecDeque<GameAction>,
    /// Whether the main engine has said that an order mattered, as
    /// `State::ordered` does.
    ordered: bool,
}

/// What was said as a spell was cast or an ability activated.
#[derive(Default, Clone, Debug)]
struct Said {
    kicked: bool,
    x: Option<u32>,
    mode: Option<usize>,
    modes: Vec<usize>,
    targets: Vec<full::Target>,
    costs: Vec<AdditionalCost>,
    /// How many Phyrexian mana symbols are paid with life.
    life: u32,
    overload: bool,
}

const MANA: [ManaType; 6] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
    ManaType::Colorless,
];

fn trim(mut targets: Vec<full::Target>) -> Vec<full::Target> {
    while targets.last() == Some(&full::Target::Unchosen) {
        targets.pop();
    }
    targets
}

impl<'a> Both<'a> {
    /// `g` stops where there's one option too, and both are the same game.
    pub fn new(g: Game<'a>, s: GameState) -> Both<'a> {
        Both {
            stamp: g.s.stamp,
            g,
            s,
            log: vec![],
            choices: vec![],
            missed: 0,
            same: Same::default(),
            made: 0,
            person: None,
            given: VecDeque::new(),
            ordered: false,
        }
    }

    pub fn called(&self, id: ObjectId) -> String {
        self.called_in(&self.s, id)
    }

    pub fn called_in(&self, s: &GameState, id: ObjectId) -> String {
        format!("{} {}", s.object(id).unwrap().card.name, id.0)
    }

    /// All that the person did has been made: what comes next is asked anew.
    fn waits(&self) -> bool {
        self.person.is_some() && self.given.is_empty()
    }

    fn apply(&mut self, a: GameAction) -> Result<(), String> {
        let a = self.given.pop_front().unwrap_or(a);
        // Whatever is discarded at random there is what was here.
        if self.g.s.at_random && self.g.s.pending != Pending::Over {
            let before = self.s.clone();
            for seed in 1..2000 {
                self.s.rng = rng::Rng::new(seed);
                // It may be done again from where it began.
                if let Some(from) = self.s.under_way.as_mut().and_then(|x| x.from.as_mut()) {
                    from.rng = rng::Rng::new(seed);
                }
                let same = (self.accepted(&a)).is_ok_and(|s| {
                    [0, 1].iter().all(|p| {
                        let mut here: Vec<&str> = (self.g.s.hand[*p].iter())
                            .map(|i| &*self.g.s.card(self.g.table, *i).name)
                            .collect();
                        let mut there: Vec<&str> = (s.players[*p].hand.iter())
                            .map(|i| &*s.object(*i).unwrap().card.name)
                            .collect();
                        here.sort();
                        there.sort();
                        here == there && self.g.s.skips[*p] as u32 == s.players[*p].turns_to_skip
                    })
                });
                if same {
                    self.g.s.at_random = false;
                    break;
                }
                self.s = before.clone();
            }
        }
        let next = self
            .accepted(&a)
            .map_err(|e| format!("the main engine refuses: {e}: {a:?}"))?;
        self.ordered |= !next.replacement_choices.is_empty();
        self.s = next;
        self.made += 1;
        Ok(())
    }

    /// `a`, with its mana abilities in some order that works: which mana pays
    /// for one that costs mana depends on it there.
    fn accepted(&self, a: &GameAction) -> Result<GameState, InvalidAction> {
        let flags = ApplyFlags::default();
        let mut end = full::apply(&self.s, a.clone(), &flags);
        let (mut a, mut r) = (a.clone(), Random(1));
        for _ in 0..200 {
            let sources = match &mut a {
                GameAction::CastSpell { payment, .. }
                | GameAction::ActivateAbility { payment, .. }
                | GameAction::PayCost {
                    payment: Some(payment),
                    ..
                } => &mut payment.mana_sources,
                _ => break,
            };
            if end.is_ok() || sources.len() < 2 {
                break;
            }
            r.shuffle(sources);
            if let Ok(s) = full::apply(&self.s, a.clone(), &flags) {
                end = Ok(s);
            }
        }
        end
    }

    /// Has the next choice made.
    fn choose(&mut self, by: &mut dyn Chooser) -> Choice {
        let c = by.choose(self);
        self.take(c);
        c
    }

    fn take(&mut self, c: Choice) {
        let of = match c {
            Choice::Land(i)
            | Choice::Cast(i, _)
            | Choice::Activate(i, _)
            | Choice::Take(i)
            | Choice::Target(Tgt::Object(i, _)) => &*self.g.s.card(self.g.table, i).name,
            _ => "",
        };
        self.log.push(format!("{:?} {c:?} {of}", self.g.s.pending));
        if self.g.options.len() > 1 {
            self.choices.push(c);
        }
        self.g.choose(c);
    }

    /// In the order they lie in a library or on the battlefield, as there.
    fn in_order(&self, mut objects: Vec<ObjectId>) -> Vec<ObjectId> {
        let libraries = self.s.players.iter().flat_map(|x| x.library.iter());
        let all: Vec<&ObjectId> = libraries.chain(self.s.battlefield.iter()).collect();
        objects.sort_by_key(|id| all.iter().position(|x| *x == id));
        objects
    }

    /// Every object picked, one at a time.
    fn picks(&mut self, by: &mut dyn Chooser) -> Vec<u8> {
        let mut out = vec![];
        let max = self.g.s.pick.max as usize;
        while self.g.s.pending == Pending::Pick && out.len() < max {
            match self.choose(by) {
                Choice::Take(i) => out.push(i),
                _ => return out,
            }
        }
        if max == 0 {
            self.choose(by);
        }
        out
    }

    /// Those of `cards` that have what they target: the main engine lets the
    /// client ask for the others too, and refuses them.
    fn with_targets(&self, p: PlayerId, mut cards: Vec<ObjectId>) -> Vec<ObjectId> {
        cards.retain(|id| {
            let q = queries::TargetQuery::spell(*id);
            queries::target_options(&self.s, p, &q)
                .is_ok_and(|specs| specs.iter().all(|t| t.optional || !t.legal.is_empty()))
        });
        cards
    }

    /// One target, among the same legal ones.
    fn target(
        &mut self,
        by: &mut dyn Chooser,
        q: &queries::TargetQuery,
        chosen: &mut Vec<full::Target>,
        same: &Same,
    ) -> Result<(), String> {
        let p = PlayerId(self.g.s.player);
        let n = chosen.len();
        let theirs = queries::target_options(&self.s, p, &q.clone().chosen(chosen.clone()))?;
        let mut ours: Vec<full::Target> = (self.g.options.iter())
            .map(|c| match c {
                Choice::Target(t) => self.name(*t, same),
                _ => unreachable!(),
            })
            .collect();
        // It has as many as there could be of a last one there are any
        // number of.
        if let Some(t) = theirs.get(n) {
            if t.optional && !ours.contains(&full::Target::Unchosen) {
                ours.push(full::Target::Unchosen);
            }
            // It leaves it to the client that one instance of "target" can't
            // take one thing twice (`TargetOptions::word`).
            let mut legal = t.legal.clone();
            let divided = t.divide_total.is_some();
            legal.retain(|x| {
                divided || !(0..n).any(|k| theirs[k].word == t.word && *x == chosen[k])
            });
            if t.optional {
                legal.push(full::Target::Unchosen);
            }
            // "Up to two": the second without the first is the first without
            // the second.
            let skipped =
                |k: usize| theirs[k].word == t.word && chosen[k] == full::Target::Unchosen;
            if (0..n).any(skipped) {
                legal.retain(|x| ours.contains(x));
            }
            // It lists those that the spell can't be paid for with, too.
            if matches!(self.g.s.pending, Pending::Target(_))
                && self.g.cheaper_by_target(&self.g.s.casting)
            {
                legal.retain(|x| ours.contains(x));
            }
            if !divided {
                let text = |v: Vec<full::Target>| v.iter().map(|t| format!("{t:?}")).collect();
                differ("targets", text(ours), text(legal))?;
            }
        } else if theirs.is_empty() {
            return Err(format!("target {n}: none on the main engine"));
        }
        let Choice::Target(t) = self.choose(by) else {
            unreachable!()
        };
        chosen.push(self.name(t, same));
        Ok(())
    }

    /// Rule 601.2b: whether the modes of the spell being cast that aren't
    /// offered have no targets on the main engine either. Those that are get
    /// compared once one is chosen.
    fn modes(&self, q: &queries::TargetQuery) -> Result<(), String> {
        let p = PlayerId(self.g.s.player);
        let card = &self.g.table.cards[self.g.s.casting.card as usize];
        // One may cost more than there is mana for, then.
        if !card.less.is_empty() || !card.mode_prices.is_empty() {
            return Ok(());
        }
        for k in 0..card.modes.len() {
            if self.g.options.contains(&Choice::Number(k as u16)) {
                continue;
            }
            let q = match card.sets.get(k) {
                Some(set) => q.clone().modes(set.iter().map(|m| *m as usize).collect()),
                None => q.clone().mode(Some(k)),
            };
            let theirs = queries::target_options(&self.s, p, &q)?;
            let asked = || theirs.iter().filter(|t| !t.optional);
            // Two of them may have to be different ones.
            let any: BTreeSet<String> = asked()
                .flat_map(|t| t.legal.iter().map(|x| format!("{x:?}")))
                .collect();
            if asked().all(|t| !t.legal.is_empty()) && any.len() >= asked().count() {
                return Err(format!("mode {k} of {} isn't offered", card.name));
            }
        }
        Ok(())
    }

    pub fn name(&self, t: Tgt, same: &Same) -> full::Target {
        match t {
            // Abilities on the stack are objects there.
            Tgt::Ability(id) => {
                let at = self.g.s.stack.iter().position(|x| x.id == id).unwrap();
                match &self.s.stack[at].source {
                    StackSource::Ability { .. } => {
                        full::Target::Object(self.s.stack[at].ability_id.unwrap())
                    }
                    StackSource::Spell(id) => full::Target::Object(*id),
                }
            }
            t => same.target(t),
        }
    }

    /// Everything chosen as the spell or ability is announced and paid for.
    fn announce(
        &mut self,
        by: &mut dyn Chooser,
        q: queries::TargetQuery,
        same: &Same,
    ) -> Result<Said, String> {
        let mut said = Said::default();
        let mut q = q;
        let check = q.source.is_some();
        loop {
            match self.g.s.pending {
                Pending::Kick => {
                    said.kicked = self.choose(by) == Choice::Yes;
                    if said.kicked {
                        said.costs.push(AdditionalCost::Kicker { times: 1 });
                        q = q.kicked(true);
                    }
                }
                Pending::X(_) => {
                    let Choice::Number(n) = self.choose(by) else {
                        unreachable!()
                    };
                    said.x = Some(n as u32);
                    q.x = said.x;
                }
                Pending::Mode => {
                    if check {
                        self.modes(&q)?;
                    }
                    let Choice::Number(n) = self.choose(by) else {
                        unreachable!()
                    };
                    let casting = &self.g.s.casting;
                    let card = &self.g.table.cards[casting.card as usize];
                    match (card.mode_kind, card.sets.get(n as usize)) {
                        (Modes::Own, Some(set)) => {
                            said.modes = set.iter().map(|k| *k as usize).collect()
                        }
                        (Modes::Own, None) => said.mode = Some(n as usize),
                        (Modes::Costs, _) => {
                            if card.mode_prices[n as usize].life > 0 {
                                said.costs.push(AdditionalCost::PayLife);
                            }
                        }
                        (Modes::Life, _) => said.life = n as u32,
                        (Modes::Overload, _) => said.overload = n > 0,
                    }
                    q = q.mode(said.mode).modes(said.modes.clone());
                }
                Pending::SacrificeOrPay => {
                    let item = self.g.s.casting;
                    let price = self.g.table.cards[item.card as usize].additional;
                    let shown = price
                        .and_then(|x| x.behold)
                        .and_then(|f| self.g.to_behold(f, item.controller, item.source));
                    if self.choose(by) == Choice::Yes
                        && let Some(i) = shown
                    {
                        said.costs.push(AdditionalCost::Behold(same.id[&i]));
                    }
                }
                Pending::Target(_) if check => {
                    let mut chosen = std::mem::take(&mut said.targets);
                    self.target(by, &q, &mut chosen, same)?;
                    said.targets = chosen;
                }
                Pending::Target(_) => {
                    if let Choice::Target(t) = self.choose(by) {
                        said.targets.push(self.name(t, same));
                    }
                }
                Pending::Pick => {
                    let why = self.g.s.pick.why;
                    match why {
                        For::SacrificeCost
                        | For::ExileCost
                        | For::DiscardCost
                        | For::TapCost
                        | For::CrewCost
                        | For::CounterCost => {}
                        _ => return Ok(said),
                    }
                    let before = at(&self.g, &self.g.s);
                    let these = self.picks(by);
                    let ids: Vec<ObjectId> = these.iter().map(|i| same.id[i]).collect();
                    match why {
                        For::SacrificeCost if before.picks_casualty() => said
                            .costs
                            .extend(ids.into_iter().map(AdditionalCost::Casualty)),
                        For::SacrificeCost => said
                            .costs
                            .extend(ids.into_iter().map(AdditionalCost::Sacrifice)),
                        For::ExileCost if before.returned_for_cost() => said
                            .costs
                            .extend(ids.into_iter().map(AdditionalCost::Return)),
                        For::ExileCost => said
                            .costs
                            .extend(ids.into_iter().map(AdditionalCost::Exile)),
                        For::DiscardCost => said
                            .costs
                            .extend(ids.into_iter().map(AdditionalCost::Discard)),
                        For::TapCost => said.costs.push(AdditionalCost::Tap(ids)),
                        For::CrewCost => said.costs.push(AdditionalCost::Tap(ids)),
                        _ => {
                            let mut each = vec![];
                            for i in these.iter().collect::<BTreeSet<_>>() {
                                let mut left = these.iter().filter(|x| *x == i).count() as i32;
                                for (kind, n) in before.any_counters(*i) {
                                    let n = n.min(left);
                                    left -= n;
                                    if n > 0 {
                                        each.push((same.id[i], self.kind(kind), n as u32));
                                    }
                                }
                            }
                            said.costs.push(AdditionalCost::RemoveCountersOfKind(each));
                        }
                    }
                }
                _ => return Ok(said),
            }
        }
    }

    fn kind(&self, k: Counter) -> CounterKind {
        match k {
            Counter::P1 => CounterKind::PlusOnePlusOne,
            Counter::Loyalty => CounterKind::Loyalty,
            Counter::Stun => CounterKind::from_key("stun"),
            Counter::Own(k) => CounterKind::from_key(self.g.table.counter_name(k)),
        }
    }

    /// Where the `k`-th activated ability of `i` is among the main engine's.
    pub fn place(&self, g: &Game, i: u8, k: u8, same: &Same) -> usize {
        let own = match g.lost(i) {
            Some(_) => &[][..],
            None => &g.table.cards[g.s.obj(i).card as usize].activated,
        };
        let theirs = self.s.abilities_of(same.id[&i]);
        // What a card itself says keeps its place; what's given comes after.
        let printed = &self.s.object(same.id[&i]).unwrap().card.abilities;
        match own.get(k as usize) {
            Some(a) => a.index,
            None => self.given(&theirs, printed, k as usize - own.len(), false),
        }
    }

    /// What's given to it comes after what it says itself, unless it lost
    /// that.
    fn given(&self, theirs: &[Ability], printed: &[Ability], nth: usize, mana: bool) -> usize {
        let from = if theirs.starts_with(printed) {
            printed.len()
        } else {
            0
        };
        (from..theirs.len())
            .filter(|x| matches!(&theirs[*x], Ability::Activated(a) if a.mana_ability == mana))
            .nth(nth)
            .unwrap_or(usize::MAX)
    }

    /// Where a mana ability is among the main engine's of the same object.
    pub(crate) fn mana_place(&self, g: &Game, before: &State, x: &Paid, same: &Same) -> usize {
        let own = before.obj(x.slot).card;
        let id = same.id[&x.slot];
        if x.holder == own {
            let index = g.table.cards[own as usize].mana[x.ability as usize].index;
            // A copy with more to it than the card has the mana ability of its
            // land types (305.6) after that.
            let theirs = self.s.abilities_of(id);
            return match theirs.get(index) {
                Some(Ability::Activated(a)) if a.mana_ability => index,
                _ => self.given(&theirs, &[], x.ability as usize, true),
            };
        }
        let printed = &self.s.object(id).unwrap().card.abilities;
        // How many given to it come before that one.
        let (mut nth, mut found) = (0, false);
        at(g, before).holders(x.slot, does::MANA, |holder, _| {
            found |= holder == x.holder;
            if holder != own && !found {
                nth += g.table.cards[holder as usize].mana.len();
            }
        });
        let nth = nth + x.ability as usize;
        self.given(&self.s.abilities_of(id), printed, nth, true)
    }

    /// The main engine's way of naming the mana abilities just used. `before`:
    /// the state they were used in.
    fn payment(&self, g: &Game, before: &State, said: &Said, way: Way, same: &Same) -> Payment {
        let mana_sources = g
            .paid
            .iter()
            .filter(|x| !x.convokes())
            .map(|x| {
                let a = &g.table.cards[x.holder as usize].mana[x.ability as usize];
                let index = self.mana_place(g, before, x, same);
                let choice = match a.makes {
                    Makes::One(c, _) if c.count_ones() > 1 => Some(MANA[x.color as usize]),
                    _ => None,
                };
                ManaSource::new(same.id[&x.slot], index, choice)
            })
            .collect();
        let p = PlayerId(before.player);
        let mut additional = said.costs.clone();
        if way == Way::Flash {
            additional.push(AdditionalCost::FlashSurcharge);
        }
        let convokes = g.paid.iter().filter(|x| x.convokes());
        let convoked: Vec<ObjectId> = convokes.map(|x| same.id[&x.slot]).collect();
        if !convoked.is_empty() {
            additional.push(AdditionalCost::Convoke(convoked));
        }
        Payment {
            mana_sources,
            additional,
            alternative: match way {
                Way::Flashback | Way::GivenFlashback => Some(AlternativeCost::Flashback),
                Way::Alternative => Some(match at(g, before).instruction() {
                    Some(crate::cards::Op::CastFor(_)) => AlternativeCost::Miracle,
                    _ => AlternativeCost::Printed,
                }),
                Way::Free => Some(AlternativeCost::WithoutPayingManaCost),
                _ => said.overload.then_some(AlternativeCost::Overload),
            },
            phyrexian_life: said.life,
            pool: (g.s.pool[p.0 as usize] != [0; 6] || g.s.kept[p.0 as usize].1 != [0; 6])
                .then(|| self.spent(g, before, p, same))
                .flatten(),
            ..Payment::default()
        }
    }

    /// Which mana of the main engine's pool was spent here, once the mana
    /// abilities have been used: X is how much of it there is.
    fn spent(&self, g: &Game, before: &State, p: PlayerId, same: &Same) -> Option<Vec<usize>> {
        let units = &self.s.players[p.0 as usize].mana_pool.units;
        // And whether it's only for some spells, and lasts longer than a step.
        let mut pool: Vec<(ManaType, bool, bool)> = (units.iter())
            .map(|u| (u.kind, u.restriction.is_some(), u.persistent))
            .collect();
        for x in g.paid.iter().filter(|x| !x.convokes()) {
            let a = &g.table.cards[x.holder as usize].mana[x.ability as usize];
            if a.price.mana.total > 0 {
                return None;
            }
            let only = a.only_for.is_some();
            match a.makes {
                // In the order it says.
                Makes::Fixed(_) => {
                    let index = self.mana_place(g, before, x, same);
                    if let Some(Ability::Activated(a)) =
                        self.s.abilities_of(same.id[&x.slot]).get(index)
                        && let Some(ManaProduce::Fixed(each)) = a.effect.mana_produced()
                    {
                        pool.extend(each.iter().map(|kind| (*kind, only, false)));
                    }
                }
                _ => pool.extend(std::iter::repeat_n(
                    (MANA[x.color as usize], only, false),
                    x.n as usize,
                )),
            }
            if x.more {
                for (k, n) in g.s.more[p.0 as usize].1.iter().enumerate() {
                    pool.extend(std::iter::repeat_n((MANA[k], false, false), *n as usize));
                }
            }
        }
        let mut left = [g.s.pool[p.0 as usize], g.s.kept[p.0 as usize].1];
        // Of each colour what lasts stays, then the first.
        let mut all: Vec<usize> = (0..pool.len()).collect();
        all.sort_by_key(|i| !pool[*i].2);
        let mut spent = vec![];
        for i in all {
            let (kind, kept, _) = pool[i];
            let left = &mut left[kept as usize][MANA.iter().position(|x| *x == kind).unwrap()];
            if *left > 0 {
                *left -= 1;
            } else {
                spent.push(i);
            }
        }
        spent.sort();
        Some(spent)
    }

    /// The spell or ability with some choices, paid as here.
    fn somehow(&self, c: Choice, same: &Same) -> Result<GameAction, String> {
        let mut other = Both::new(self.g.clone(), self.s.clone());
        other.same = same.clone();
        let before = other.g.s;
        other.take(c);
        let mut q = queries::TargetQuery::pending();
        q.source = None;
        let said = other.announce(&mut Any(Random(12345)), q, same)?;
        Ok(self.action(&other.g, &before, c, said, same))
    }

    /// A spell or ability with what was said of it, on the main engine.
    fn action(&self, g: &Game, before: &State, c: Choice, said: Said, same: &Same) -> GameAction {
        let player = PlayerId(before.player);
        match c {
            Choice::Cast(i, way) => {
                let mut paid = self.payment(g, before, &said, way, same);
                if way == Way::GivenFlashback {
                    // After its own.
                    paid.alternative_instance = Some(1);
                }
                // Which type it counts as, where that's asked.
                let played = |s: &State| (0..128).fold(0, |m, i| m | s.obj(i).played);
                let one = match played(&g.s) & !played(before) {
                    ty::ARTIFACT => Some(CardType::Artifact),
                    ty::CREATURE => Some(CardType::Creature),
                    ty::ENCHANTMENT => Some(CardType::Enchantment),
                    ty::PLANESWALKER => Some(CardType::Planeswalker),
                    _ => None,
                };
                let mut a = GameAction::cast(player, same.id[&i])
                    .permanent_type(one)
                    .build();
                if let GameAction::CastSpell {
                    targets,
                    payment,
                    x,
                    mode,
                    modes,
                    ..
                } = &mut a
                {
                    *targets = trim(said.targets);
                    *payment = paid;
                    *x = said.x.unwrap_or(0);
                    *mode = said.mode;
                    *modes = said.modes;
                }
                a
            }
            Choice::Activate(i, k) => GameAction::ActivateAbility {
                player,
                source: same.id[&i],
                ability: self.place(&at(g, before), i, k, same),
                payment: self.payment(g, before, &said, Way::Cost, same),
                targets: trim(said.targets),
                mana_choice: None,
                x: said.x.unwrap_or(0),
                mode: said.mode,
            },
            c => unreachable!("{c:?}"),
        }
    }

    /// The combat damage the main engine asks to have divided, as it was
    /// here.
    fn divide(&mut self, same: &Same) -> Result<(), String> {
        while let Some(Decision::AssignCombatDamage {
            player,
            attacker,
            amount,
            blockers,
            trample_to,
            ..
        }) = self.s.pending.clone()
        {
            let give = |target, n: i32| DamageAssignment {
                target,
                amount: n as u32,
            };
            let assignment = if let [(b, lethal)] = blockers[..] {
                let n = lethal.min(amount) as i32;
                vec![
                    give(full::Target::Object(b), n),
                    give(trample_to.unwrap(), amount as i32 - n),
                ]
            } else {
                let from = same.slot[&attacker];
                let t = &self.g.s;
                t.assigned[..t.assigned_len as usize]
                    .iter()
                    .filter(|x| x.0 == from)
                    .map(|x| {
                        let to = match x.1 {
                            PLAYER => trample_to.unwrap(),
                            b => full::Target::Object(same.id[&b]),
                        };
                        give(to, x.2)
                    })
                    .collect()
            };
            self.apply(GameAction::AssignCombatDamage { player, assignment })?;
            if self.waits() {
                break;
            }
        }
        Ok(())
    }

    /// Gives the main engine's libraries the order these were shuffled into,
    /// and the cards drawn since.
    pub(crate) fn shuffled(&mut self) {
        for p in 0..2 {
            if !self.g.s.shuffled[p] {
                continue;
            }
            // The answer to a choice may have it carry out the effect again
            // from the start, shuffling once more.
            self.g.s.shuffled[p] = self.s.pending.is_some();
            let t = &self.g.s;
            let name = |i: &u8| t.card(self.g.table, *i).name.clone();
            // The library from its top, then the hand.
            let ours: Vec<String> = t.library[p]
                .iter()
                .rev()
                .chain(t.hand[p].iter())
                .map(name)
                .collect();
            let them = &self.s.players[p];
            let ids: Vec<ObjectId> = them.library.iter().chain(&them.hand).copied().collect();
            for (k, want) in ours.iter().enumerate() {
                if k >= ids.len() {
                    break;
                }
                let is = |s: &GameState, id: ObjectId| s.object(id).unwrap().card.name == **want;
                let Some(at) = (k..ids.len()).find(|j| is(&self.s, ids[*j])) else {
                    break;
                };
                if at != k {
                    let a = self.s.object(ids[k]).unwrap().card.clone();
                    let b = self.s.object(ids[at]).unwrap().card.clone();
                    self.s.object_mut(ids[k]).unwrap().card = b;
                    self.s.object_mut(ids[at]).unwrap().card = a;
                }
            }
        }
    }

    /// Names what has just come to where it is, if both are at the same place.
    pub(crate) fn name_all(&mut self) -> Result<(), String> {
        // How the other player's attackers divide it was decided here.
        if self.g.s.active != self.person.map_or(NONE, |p| p.0)
            && !matches!(self.g.s.pending, Pending::Damage(..))
        {
            let same = self.same.clone();
            self.divide(&same)?;
        }
        if let Ok(same) = compare(&self.g, &self.s) {
            self.same = same;
        }
        Ok(())
    }

    /// Rule 613.7m: those that have entered since lie in the order they do on
    /// the main engine, if they're the same ones.
    fn entered(&mut self) {
        let t = &self.g.s;
        let since = std::mem::replace(&mut self.stamp, t.stamp);
        let new = |i: &u8| t.obj(*i).stamp > since;
        let Some(first) = t.battlefield.iter().position(new) else {
            return;
        };
        let mut left = t.battlefield[first..].to_vec();
        let stamps: Vec<u16> = left.iter().map(|i| t.obj(*i).stamp).collect();
        let mut there = vec![];
        for id in self.s.battlefield.iter().skip(first) {
            let name = &self.s.object(*id).unwrap().card.name;
            let is = |i: &u8| t.card(self.g.table, *i).name == *name;
            let Some(k) = left.iter().position(is) else {
                return;
            };
            there.push(left.remove(k));
        }
        if !left.is_empty() || there == t.battlefield[first..] {
            return;
        }
        for (k, (i, stamp)) in there.into_iter().zip(stamps).enumerate() {
            self.g.s.battlefield[first + k] = i;
            self.g.s.at(i).stamp = stamp;
        }
    }

    /// Goes on from `next` on the main engine if it's the same game as here,
    /// where nothing was asked.
    pub(crate) fn skip(&mut self, next: GameState) -> bool {
        let Ok(same) = compare(&self.g, &next) else {
            return false;
        };
        self.s = next;
        self.same = same;
        true
    }

    /// One choice on both; `false` when the game is over.
    pub fn step(&mut self, by: &mut dyn Chooser) -> Result<bool, String> {
        let mut same = self.same.clone();
        let same = &mut same;
        // Nobody can attack or block: no choice here.
        if !matches!(self.g.s.pending, Pending::Damage(..)) {
            let made = self.made;
            self.divide(same)?;
            if self.made > made && self.waits() {
                return Ok(true);
            }
        }
        match self.s.pending.clone() {
            Some(Decision::DeclareAttackers { player })
                if !matches!(self.g.s.pending, Pending::Attack(_)) =>
            {
                let any = queries::attack_options(&self.s, player);
                if any.iter().any(|o| !o.targets.is_empty()) {
                    return Err("something may attack on the main engine".into());
                }
                self.apply(GameAction::declare_attackers(player, vec![]).build())?;
                return Ok(true);
            }
            Some(Decision::DeclareBlockers { player, .. })
                if !matches!(self.g.s.pending, Pending::Block(_)) =>
            {
                self.apply(GameAction::declare_blockers(player, vec![]).build())?;
                return Ok(true);
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::CastAnyOf { cards, .. },
            }) if self.g.s.pending != Pending::CastFree
                && self.with_targets(player, cards.clone()).is_empty() =>
            {
                self.apply(GameAction::ChooseOption { player, option: 0 })?;
                return Ok(true);
            }
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::CastOneOfCopies { .. }
                    | EffectChoice::CastCopy { .. }
                    | EffectChoice::CastIfAble { .. },
            }) if self.g.s.pending != Pending::CastFree
                && queries::pending_cast(&self.s).is_some_and(|x| x.castable.is_empty()) =>
            {
                self.apply(GameAction::ChooseOption { player, option: 0 })?;
                return Ok(true);
            }
            _ => {}
        }
        self.shuffled();
        // Here it's always revealed, but by a person who said no.
        while let Some(Decision::Miracle { player, card, .. }) = self.s.pending.clone() {
            if let Some(GameAction::ChooseOption { option: 0, .. }) = self.given.front() {
                let name = &self.s.object(card).unwrap().card.name;
                let table = self.g.table;
                let of = |x: &Item| &table.cards[self.g.s.obj(x.source).card as usize].name;
                let is = |x: &Item| x.kind != Kind::Spell && **of(x) == **name;
                let at = self.g.s.stack.iter().rposition(is);
                if let Some(at) = at {
                    self.g.s.stack.remove(at);
                }
            }
            self.apply(GameAction::ChooseOption { player, option: 1 })?;
            if self.waits() {
                return Ok(true);
            }
        }
        // One for a copy of what has no targets, which isn't asked here.
        while let Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::NewTargets { current, copy, .. },
        }) = self.s.pending.clone()
            && copy
            && current.iter().all(|t| *t == full::Target::Unchosen)
        {
            self.apply(GameAction::ChooseTargets {
                player,
                targets: current,
            })?;
            if self.waits() {
                return Ok(true);
            }
        }
        // They stay in the order they entered in here.
        while let Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderTimestamps { objects, .. },
        }) = self.s.pending.clone()
        {
            self.apply(GameAction::ChooseObjects { player, objects })?;
            if self.waits() {
                return Ok(true);
            }
        }
        // Those that go on the bottom stay as they lie here.
        while let Some(Decision::EffectChoice {
            player,
            choice:
                EffectChoice::OrderCards {
                    cards,
                    bottom: true,
                },
        }) = self.s.pending.clone()
        {
            let objects = self.in_order(cards);
            self.apply(GameAction::ChooseObjects { player, objects })?;
            if self.waits() {
                return Ok(true);
            }
        }
        // What can't be paid isn't asked there.
        if matches!(self.g.s.pending, Pending::Pay) && self.g.options.len() == 1 && {
            let price = self.g.asked_price().unwrap();
            let asked = match &self.s.pending {
                Some(Decision::EffectChoice { choice, .. }) => Some(choice),
                _ => None,
            };
            !match asked {
                Some(EffectChoice::Sacrifice { .. }) => price.sacrifice.is_some(),
                Some(EffectChoice::Discard { .. }) => price.discard > 0,
                x => x.is_some(),
            }
        } {
            self.choose(by);
            return Ok(true);
        }
        // It's asked there with the permanent on the battlefield already.
        if !matches!(
            self.g.s.pending,
            Pending::EnterChoice(_) | Pending::Enchant(_)
        ) {
            self.entered();
            *same = compare(&self.g, &self.s)?;
            self.same = same.clone();
            if self.g.s.ordered != self.ordered && !self.g.over() {
                return Err(match self.ordered {
                    true => "an order matters on the main engine alone".into(),
                    false => "an order matters here alone".into(),
                });
            }
            // Cards put there at once lie in any order (404.3), and what
            // returns them all goes by when they were put there.
            if !self.g.over() {
                let mut all = vec![];
                for p in 0..2 {
                    let of = self.g.s.graveyard[p].iter().map(|i| same.id[i]);
                    self.s.players[p].graveyard = of.collect();
                    all.extend(self.s.players[p].graveyard.iter().copied());
                }
                let time = |i: &ObjectId| self.s.object(*i).unwrap().timestamp;
                let mut times: Vec<_> = all.iter().map(time).collect();
                times.sort();
                for (i, t) in all.into_iter().zip(times) {
                    self.s.object_mut(i).unwrap().timestamp = t;
                }
                for p in 0..2 {
                    let library = self.s.players[p].library.clone();
                    for (t, i) in library.into_iter().rev().enumerate() {
                        self.s.object_mut(i).unwrap().timestamp = t as _;
                    }
                }
            }
        }
        if self.g.over() {
            return Ok(false);
        }
        let p = PlayerId(self.g.s.player);
        let asked = match &self.s.pending {
            Some(d) => d.player(),
            None => self.s.priority.unwrap(),
        };
        let before = self.g.s.pending;
        let ids =
            |v: Vec<u8>, same: &Same| -> Vec<ObjectId> { v.iter().map(|i| same.id[i]).collect() };
        match (before, self.s.pending.clone()) {
            _ if asked != p && self.g.options.len() > 1 => {
                return Err(format!(
                    "{p:?} chooses {before:?}, and {asked:?} on the main engine {:?}",
                    self.s.pending
                ));
            }
            (Pending::Priority, None) => self.priority(by, p, same)?,
            (
                Pending::TriggerMode,
                Some(Decision::TriggerMode {
                    available,
                    choose_none,
                    ..
                }),
            ) => {
                if self.g.options.contains(&Choice::Done) != choose_none.is_some() {
                    return Err(format!("no mode: {choose_none:?} on the main engine"));
                }
                let ours: Vec<usize> = (self.g.options.iter())
                    .filter_map(|c| match c {
                        Choice::Number(n) => Some(*n as usize),
                        _ => None,
                    })
                    .collect();
                let item = self.g.s.triggers[0];
                let card = &self.g.table.cards[item.card as usize];
                let sets = &card.triggered[item.number as usize].sets;
                if sets.is_empty() {
                    differ("modes", ours, available)?;
                } else {
                    let each = |k: &usize| sets[*k].iter().map(|m| *m as usize);
                    let of: BTreeSet<usize> = ours.iter().flat_map(each).collect();
                    differ("modes", of.into_iter().collect(), available)?;
                }
                let options = match self.choose(by) {
                    Choice::Number(n) => match sets.get(n as usize) {
                        Some(set) => set.iter().map(|m| *m as usize).collect(),
                        None => vec![n as usize],
                    },
                    _ => choose_none.into_iter().collect(),
                };
                for option in options {
                    self.apply(GameAction::ChooseOption { player: p, option })?;
                }
            }
            (Pending::TriggerTarget(_), Some(Decision::TriggerTargets { .. })) => {
                let mut targets = vec![];
                while let Pending::TriggerTarget(n) = self.g.s.pending {
                    // Not those of the next one.
                    if n as usize != targets.len() {
                        break;
                    }
                    self.target(by, &queries::TargetQuery::pending(), &mut targets, same)?;
                }
                self.apply(GameAction::ChooseTargets {
                    player: p,
                    targets: trim(targets),
                })?;
            }
            (Pending::Attack(_), Some(Decision::DeclareAttackers { .. })) => {
                let mut theirs: Vec<(ObjectId, String)> = vec![];
                for o in queries::attack_options(&self.s, p) {
                    theirs.extend(o.targets.iter().map(|t| (o.attacker, format!("{t:?}"))));
                }
                let (mut ours, mut attack) = (vec![], vec![]);
                let at = |x: u8, same: &Same| match x {
                    PLAYER => AttackTarget::Player(PlayerId(1 - p.0)),
                    w => AttackTarget::Planeswalker(same.id[&w]),
                };
                while let Pending::Attack(i) = self.g.s.pending {
                    let id = same.id[&i];
                    for c in &self.g.options {
                        if let Choice::Attack(x) = c {
                            ours.push((id, format!("{:?}", at(*x, same))));
                        }
                    }
                    // The main engine lists each creature's by itself.
                    for &x in self.g.s.battlefield.iter() {
                        if self.g.attacked_enough(x) {
                            ours.push((id, format!("{:?}", at(x, same))));
                        }
                    }
                    if let Choice::Attack(x) = self.choose(by) {
                        attack.push(AttackDeclaration {
                            attacker: id,
                            target: at(x, same),
                        });
                    }
                }
                differ("attackers", ours, theirs)?;
                let mut a = GameAction::declare_attackers(p, vec![]).build();
                if let GameAction::DeclareAttackers { attackers, .. } = &mut a {
                    *attackers = attack;
                }
                self.apply(a)?;
            }
            (Pending::Block(_), Some(Decision::DeclareBlockers { .. })) => {
                let mut blockers = vec![];
                while let Pending::Block(i) = self.g.s.pending {
                    if let Choice::Block(a) = self.choose(by) {
                        blockers.push(BlockDeclaration {
                            blocker: same.id[&i],
                            attacker: same.id[&a],
                        });
                    }
                }
                // A lone block of a creature with menace isn't made.
                let all = blockers.clone();
                blockers.retain(|b| {
                    !self.s.has_keyword(b.attacker, Keyword::Menace)
                        || all.iter().filter(|x| x.attacker == b.attacker).count() > 1
                });
                self.apply(GameAction::DeclareBlockers {
                    player: p,
                    blockers,
                    payment: Payment::default(),
                })?;
            }
            (Pending::Damage(..), _) => {
                while let Pending::Damage(a, n) = self.g.s.pending {
                    let parts = match n {
                        0 => by.divides(self, same.id[&a]),
                        _ => None,
                    };
                    match parts {
                        Some(parts) => self.g.divide(a, &parts),
                        None => _ = self.choose(by),
                    }
                }
                self.divide(same)?;
            }
            (
                Pending::Pick,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Proliferate { objects, players },
                    ..
                }),
            ) => {
                let from: Vec<ObjectId> = (self.g.s.battlefield.iter())
                    .filter(|i| self.g.s.pick.from >> **i & 1 != 0)
                    .map(|i| same.id[i])
                    .collect();
                differ("what to proliferate", from, objects)?;
                let mut targets: Vec<full::Target> = (self.picks(by).iter())
                    .map(|i| full::Target::Object(same.id[i]))
                    .collect();
                targets.extend(
                    players
                        .into_iter()
                        .filter(|x| *x != p)
                        .map(full::Target::Player),
                );
                self.apply(GameAction::ChooseTargets { player: p, targets })?;
            }
            (
                Pending::Pick,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::OrderCards { cards, .. },
                    ..
                }),
            ) => {
                let objects = ids(self.picks(by), same);
                differ("what to order", objects.clone(), cards)?;
                self.apply(GameAction::ChooseObjects { player: p, objects })?;
            }
            (Pending::Pick, Some(d)) => {
                let (count, candidates): ((usize, usize), Option<Vec<ObjectId>>) = match &d {
                    Decision::Discard { count, .. } => ((*count, *count), None),
                    Decision::LegendRule { candidates, .. } => ((1, 1), Some(candidates.clone())),
                    Decision::OpeningHand { .. } => ((0, 9), None),
                    Decision::EffectChoice { choice, .. } => match choice {
                        EffectChoice::Discard { count, .. } => ((*count, *count), None),
                        EffectChoice::Sacrifice {
                            count, candidates, ..
                        } => ((*count, *count), Some(candidates.clone())),
                        EffectChoice::ChooseCards {
                            min,
                            max,
                            candidates,
                            ..
                        } => ((*min, *max), Some(candidates.clone())),
                        EffectChoice::Untap {
                            candidates, max, ..
                        } => ((0, *max), Some(candidates.clone())),
                        EffectChoice::GrantPlay {
                            candidates, max, ..
                        } => ((*max, *max), Some(candidates.clone())),
                        EffectChoice::SeparatePiles { cards, .. } => {
                            ((0, cards.len()), Some(cards.clone()))
                        }
                        EffectChoice::RemoveCounters { options, .. } => {
                            let i = self.g.s.pick.from.trailing_zeros() as u8;
                            let counters = self.g.any_counters(i);
                            let mut left = self.picks(by).len() as i32;
                            let mut each = BTreeMap::new();
                            for (kind, n) in counters {
                                let n = n.min(left);
                                left -= n;
                                if n > 0 {
                                    each.insert(self.kind(kind), n as u32);
                                }
                            }
                            let is = |o: &Vec<(CounterKind, u32)>| {
                                let o = o.iter().filter(|x| x.1 > 0).cloned();
                                o.collect::<BTreeMap<_, _>>() == each
                            };
                            let Some(option) = options.iter().position(is) else {
                                return Err(format!("removes {each:?}, not {options:?}"));
                            };
                            self.apply(GameAction::ChooseOption { player: p, option })?;
                            return Ok(true);
                        }
                        EffectChoice::ChooseObjects { per_type: true, .. } => {
                            return self.keep(by, p, same);
                        }
                        EffectChoice::ChooseObjects {
                            count,
                            candidates,
                            up_to,
                            ..
                        } => {
                            let least = if *up_to { 0 } else { *count };
                            ((least, *count), Some(candidates.clone()))
                        }
                        other => return self.forced(by, p, format!("{other:?}")),
                    },
                    other => return self.forced(by, p, format!("{other:?}")),
                };
                let pick = &self.g.s.pick;
                if let Some(theirs) = candidates {
                    let mut ours = vec![];
                    for i in 0..128u8 {
                        if pick.from >> i & 1 != 0 {
                            ours.push(self.called(same.id[&i]));
                        }
                    }
                    let theirs = theirs.iter().map(|i| self.called(*i)).collect();
                    differ("what to pick from", ours, theirs)?;
                    let n = pick.from.count_ones() as usize;
                    let theirs = (count.0.min(n), count.1.min(n));
                    let ours = (pick.min as usize, pick.max as usize);
                    if ours != theirs {
                        return Err(format!(
                            "how many to pick: {ours:?}, and {theirs:?} on the main engine"
                        ));
                    }
                } else if pick.max as usize != count.1 {
                    return Err(format!(
                        "picks {}, and {count:?} on the main engine",
                        pick.max
                    ));
                }
                // Discarded in the order they're held.
                let held = self.g.s.hand;
                let place = |i: &u8| held.iter().flat_map(|x| x.iter()).position(|x| x == i);
                let mut objects = self.picks(by);
                objects.sort_by_key(place);
                let objects = self.in_order(ids(objects, same));
                self.apply(GameAction::ChooseObjects { player: p, objects })?;
            }
            (
                Pending::Scry(0, n) | Pending::Surveil(0, n),
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Scry { looked } | EffectChoice::Surveil { looked },
                    ..
                }),
            ) => {
                if n as usize != looked.len() {
                    return Err(format!(
                        "looks at {n}, and {} on the main engine",
                        looked.len()
                    ));
                }
                let mut objects = vec![];
                for card in looked {
                    if self.choose(by) == Choice::No {
                        objects.push(card);
                    }
                }
                self.apply(GameAction::ChooseObjects { player: p, objects })?;
            }
            (
                Pending::May,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Optional { .. },
                    ..
                }),
            ) => {
                let option = (self.choose(by) == Choice::Yes) as usize;
                self.apply(GameAction::ChooseOption { player: p, option })?;
            }
            (
                Pending::Pile,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChoosePile { .. },
                    ..
                }),
            ) => {
                let option = (self.choose(by) != Choice::Yes) as usize;
                self.apply(GameAction::ChooseOption { player: p, option })?;
            }
            (
                Pending::Top(_),
                Some(Decision::EffectChoice {
                    choice: EffectChoice::TopOrBottom { .. },
                    ..
                }),
            ) => {
                let option = (self.choose(by) != Choice::Yes) as usize;
                self.apply(GameAction::ChooseOption { player: p, option })?;
            }
            (Pending::Pay, Some(Decision::EffectChoice { choice, .. })) => match choice {
                EffectChoice::PayCost { .. } => {
                    let before = self.g.s;
                    let c = self.choose(by);
                    let payment = (c != Choice::No).then(|| {
                        let mut said = Said::default();
                        if let Choice::Number(x) = c {
                            said.x = Some(x as u32);
                        }
                        self.payment(&self.g, &before, &said, Way::Cost, same)
                    });
                    self.apply(GameAction::PayCost { player: p, payment })?;
                }
                EffectChoice::Sacrifice {
                    optional: true,
                    candidates,
                    ..
                } => {
                    let mut objects = vec![];
                    if self.choose(by) == Choice::Yes {
                        let ours = self.g.s.pick.from.count_ones() as usize;
                        if ours != candidates.len() {
                            return Err(format!(
                                "what to sacrifice: {ours}, and {candidates:?} on the main engine"
                            ));
                        }
                        let these = self.picks(by);
                        objects = self.in_order(ids(these, same));
                    }
                    self.apply(GameAction::ChooseObjects { player: p, objects })?;
                }
                EffectChoice::Discard { optional: true, .. } => {
                    let mut objects = vec![];
                    if self.choose(by) == Choice::Yes {
                        objects = ids(self.picks(by), same);
                    }
                    self.apply(GameAction::ChooseObjects { player: p, objects })?;
                }
                other => return self.forced(by, p, format!("{other:?}")),
            },
            (Pending::Branch(_), Some(Decision::EffectChoice { choice, .. }))
                if matches!(
                    choice,
                    EffectChoice::ChoiceOf { .. } | EffectChoice::HybridMana { .. }
                ) =>
            {
                let n = match choice {
                    EffectChoice::ChoiceOf { options } => options.len(),
                    EffectChoice::HybridMana { options, .. } => options.len(),
                    _ => 0,
                };
                if n != self.g.options.len() {
                    return Err(format!("{n} ways to go on there"));
                }
                let Choice::Number(n) = self.choose(by) else {
                    unreachable!()
                };
                self.apply(GameAction::ChooseOption {
                    player: p,
                    option: n as usize,
                })?;
            }
            (
                Pending::EnterChoice(_),
                Some(Decision::EffectChoice {
                    choice: EffectChoice::CreatureType,
                    ..
                }),
            ) => {
                let Choice::Number(n) = self.choose(by) else {
                    unreachable!()
                };
                self.apply(GameAction::ChooseName {
                    player: p,
                    name: self.g.table.subtype_names[n as usize].clone(),
                })?;
            }
            (
                Pending::EnterChoice(_),
                Some(Decision::EffectChoice {
                    choice: EffectChoice::CardName { .. },
                    ..
                }),
            ) => {
                let Choice::Number(n) = self.choose(by) else {
                    unreachable!()
                };
                self.apply(GameAction::ChooseName {
                    player: p,
                    name: self.g.table.name_of(n).to_string(),
                })?;
            }
            (Pending::EnterChoice(_), Some(Decision::EnterChoice { .. }))
                if self.g.options.contains(&Choice::Yes) =>
            {
                let option = (self.choose(by) == Choice::Yes) as usize;
                self.apply(GameAction::ChooseOption { player: p, option })?;
            }
            (Pending::EnterChoice(i), Some(Decision::EnterChoice { .. })) => {
                let Choice::Number(n) = self.choose(by) else {
                    unreachable!()
                };
                let kind = self.g.chooses(i);
                use crate::cards::AsEnters;
                self.apply(match kind {
                    AsEnters::Behold(_) => unreachable!(),
                    AsEnters::Color => GameAction::ChooseOption {
                        player: p,
                        option: n as usize,
                    },
                    AsEnters::CreatureType => GameAction::ChooseName {
                        player: p,
                        name: self.g.table.subtype_names[n as usize].clone(),
                    },
                    AsEnters::CardName | AsEnters::LandName => GameAction::ChooseName {
                        player: p,
                        name: self.g.table.name_of(n).to_string(),
                    },
                })?;
            }
            (Pending::Enchant(_), Some(Decision::ChooseEnchanted { .. })) => {
                let Choice::Take(x) = self.choose(by) else {
                    unreachable!()
                };
                let objects = vec![same.id[&x]];
                self.apply(GameAction::ChooseObjects { player: p, objects })?;
            }
            (Pending::Begin(_), Some(Decision::OpeningHand { .. })) => {
                let mut objects = vec![];
                while let Pending::Begin(i) = self.g.s.pending
                    && self.g.s.player == p.0
                {
                    if self.choose(by) == Choice::Yes {
                        objects.push(same.id[&i]);
                    }
                }
                self.apply(GameAction::ChooseObjects { player: p, objects })?;
            }
            (
                Pending::Retarget(at, _),
                Some(Decision::EffectChoice {
                    choice: EffectChoice::NewTargets { current, .. },
                    ..
                }),
            ) => {
                let was = self.g.s.stack[at as usize];
                let id = was.id;
                while let Pending::Retarget(x, _) = self.g.s.pending
                    && x == at
                {
                    self.choose(by);
                }
                let item = self.g.s.stack.iter().find(|x| x.id == id).copied();
                let Some(item) = item else {
                    return Err("the copy is gone".into());
                };
                // One left as it was may be gone.
                let targets = (item.chosen().iter().enumerate())
                    .map(|(k, t)| match current.get(k) {
                        Some(now) if *t == was.targets[k] => *now,
                        _ => self.name(*t, same),
                    })
                    .collect();
                self.apply(GameAction::ChooseTargets {
                    player: p,
                    targets: trim(targets),
                })?;
            }
            (
                Pending::CastFree,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::CastAnyOf { cards, .. },
                    ..
                }),
            ) => {
                let ours = (self.g.options.iter())
                    .filter_map(|c| match c {
                        Choice::Cast(i, _) => Some(same.id[i]),
                        _ => None,
                    })
                    .collect();
                differ("what to cast", ours, self.with_targets(p, cards))?;
                let before = self.g.s;
                match self.choose(by) {
                    c @ Choice::Cast(i, _) => {
                        let said =
                            self.announce(by, queries::TargetQuery::spell(same.id[&i]), same)?;
                        let a = self.action(&self.g, &before, c, said, same);
                        self.apply(a)?;
                    }
                    _ => self.apply(GameAction::ChooseOption {
                        player: p,
                        option: 0,
                    })?,
                }
            }
            (
                Pending::CastFree,
                Some(Decision::EffectChoice {
                    choice:
                        choice @ (EffectChoice::CastOneOfCopies { .. }
                        | EffectChoice::CastCopy { .. }
                        | EffectChoice::CastIfAble { .. }),
                    ..
                }),
            ) => {
                // There it's the copies that are cast, one for each card.
                let mut of = same.clone();
                match choice {
                    EffectChoice::CastOneOfCopies {
                        copies, originals, ..
                    } => {
                        for (copy, original) in copies.into_iter().zip(originals) {
                            of.add(same.slot[&original], copy);
                        }
                    }
                    EffectChoice::CastCopy { copy, .. } => {
                        for c in &self.g.options {
                            if let Choice::Cast(i, _) = c {
                                of.add(*i, copy);
                            }
                        }
                    }
                    _ => {}
                }
                let ours: BTreeSet<ObjectId> = (self.g.options.iter())
                    .filter_map(|c| match c {
                        Choice::Cast(i, _) => Some(of.id[i]),
                        _ => None,
                    })
                    .collect();
                let theirs = queries::pending_cast(&self.s).unwrap().castable;
                differ("what to cast", ours.into_iter().collect(), theirs)?;
                let before = self.g.s;
                match self.choose(by) {
                    c @ Choice::Cast(i, _) => {
                        let said =
                            self.announce(by, queries::TargetQuery::spell(of.id[&i]), &of)?;
                        let a = self.action(&self.g, &before, c, said, &of);
                        self.apply(a)?;
                    }
                    _ => self.apply(GameAction::ChooseOption {
                        player: p,
                        option: 0,
                    })?,
                }
            }
            (_, b) => return self.forced(by, p, format!("{b:?}")),
        }
        Ok(true)
    }

    /// What there is only one answer to here may not be asked there.
    fn forced(&mut self, by: &mut dyn Chooser, p: PlayerId, asked: String) -> Result<bool, String> {
        let pick = &self.g.s.pick;
        let all = self.g.s.pending == Pending::Pick
            && pick.min == pick.max
            && pick.from.count_ones() == pick.max as u32;
        if self.g.options.len() > 1 && !all {
            return Err(format!(
                "asks {p:?} {:?} {:?}, and the main engine: {asked}",
                self.g.s.pending, self.g.options
            ));
        }
        if all {
            self.picks(by);
        } else {
            self.choose(by);
        }
        Ok(true)
    }

    /// One permanent of each type to keep.
    fn keep(&mut self, by: &mut dyn Chooser, p: PlayerId, same: &Same) -> Result<bool, String> {
        let before = self.g.s.battlefield;
        let mut kept = vec![];
        while self.g.s.pending == Pending::Pick && matches!(self.g.s.pick.why, For::Op(_)) {
            self.picks(by);
        }
        for i in before.iter() {
            if self.g.s.obj(*i).zone == At::Battlefield
                && self.s.object(same.id[i]).unwrap().controller == p
            {
                kept.push(same.id[i]);
            }
        }
        self.apply(GameAction::ChooseObjects {
            player: p,
            objects: kept,
        })?;
        Ok(true)
    }

    /// The main engine accepts `a`, about the card `of`, which its queries
    /// don't list. With `MISSED=<folder>` the position is kept there, for
    /// `examples/why.rs`.
    fn missed(&mut self, of: &str, a: &GameAction) {
        self.missed += 1;
        if let Ok(to) = std::env::var("MISSED") {
            let at = format!("{to}/{}-{}.json", self.choices.len(), self.missed);
            let kept = serde_json::to_string(&(of, a, &self.s)).unwrap();
            std::fs::write(at, kept).unwrap();
            println!("missed {of}: {a:?}");
        }
    }

    /// The same cards may be played, and the same abilities activated.
    fn same_plays(&mut self, p: PlayerId, same: &Same) -> Result<(), String> {
        let playable = queries::playable_cards(&self.s, p).cards;
        let theirs: BTreeSet<String> = playable.iter().map(|c| self.called(c.object)).collect();
        let theirs: Vec<String> = theirs.into_iter().collect();
        let ours = self.g.options.iter().filter_map(|c| match c {
            Choice::Land(i) | Choice::Cast(i, _) => Some(self.called(same.id[i])),
            _ => None,
        });
        let ours: BTreeSet<String> = ours.collect();
        let mut ours: Vec<String> = ours.into_iter().collect();
        // Its search for a payment gives up after so many tries: a spell it
        // doesn't list but accepts is one it missed.
        for c in self.g.options.clone() {
            if let Choice::Cast(i, _) = c
                && !theirs.contains(&self.called(same.id[&i]))
                && let Ok(a) = self.somehow(c, same)
            {
                match self.accepted(&a) {
                    Ok(_) => {
                        self.missed(&self.called(same.id[&i]), &a);
                        ours.retain(|x| *x != self.called(same.id[&i]));
                    }
                    Err(e) => ours.push(format!("which can't be: {e}: {a:?}")),
                }
            }
        }
        // A mana ability that does more than that isn't used to pay for
        // something here: the main engine may list more then.
        let odd = self.g.options.iter().any(
            |c| matches!(c, Choice::Activate(i, k) if self.g.activated(*i, *k).unwrap().0.mana),
        );
        let fewer = |ours: &[String], mut theirs: Vec<String>| {
            theirs.retain(|x| !odd || ours.contains(x));
            theirs
        };
        let theirs = fewer(&ours, theirs);
        differ("cards to play", ours, theirs)?;
        let mut can = vec![];
        let mine = self.s.players[p.0 as usize].graveyard.clone();
        let held = self.s.players[p.0 as usize].hand.clone();
        for id in (self.s.permanents_controlled_by(p).into_iter())
            .chain(mine)
            .chain(held)
        {
            for x in queries::abilities(&self.s, id, None) {
                if matches!(
                    x.kind,
                    queries::AbilityKind::Activated | queries::AbilityKind::Mana
                ) && queries::activation_action(&self.s, p, id, x.index).is_some()
                {
                    can.push((id, x.index));
                }
            }
        }
        let ours = self.g.options.iter().filter_map(|c| match c {
            Choice::Activate(i, k) => {
                Some((self.called(same.id[i]), self.place(&self.g, *i, *k, same)))
            }
            _ => None,
        });
        // Mana is made only as it's needed here, unless the ability does more.
        let is_mana = |id: &ObjectId, k: usize| matches!(self.s.abilities_of(*id).get(k), Some(Ability::Activated(a)) if a.mana_ability);
        let mut ours: Vec<(String, usize)> = ours.collect();
        let theirs = can
            .iter()
            .map(|(id, k)| (is_mana(id, *k), (self.called(*id), *k)))
            .filter(|(mana, x)| !mana || ours.contains(x))
            .map(|(_, x)| x);
        let theirs: Vec<(String, usize)> = theirs.collect();
        for c in self.g.options.clone() {
            if let Choice::Activate(i, k) = c {
                let of = (self.called(same.id[&i]), self.place(&self.g, i, k, same));
                if !theirs.contains(&of)
                    && let Ok(a) = self.somehow(c, same)
                    && self.accepted(&a).is_ok()
                {
                    self.missed(&of.0, &a);
                    ours.retain(|x| *x != of);
                }
            }
        }
        let text = |v: Vec<(String, usize)>| -> Vec<String> {
            v.into_iter().map(|x| format!("{x:?}")).collect()
        };
        let ours = text(ours);
        let theirs = fewer(&ours, text(theirs));
        differ("abilities", ours, theirs)?;
        Ok(())
    }

    fn priority(&mut self, by: &mut dyn Chooser, p: PlayerId, same: &Same) -> Result<(), String> {
        // Listing them takes the main engine most of its time.
        if by.compares() {
            self.same_plays(p, same)?;
        }
        let before = self.g.s;
        match self.choose(by) {
            Choice::Pass => self.apply(GameAction::PassPriority { player: p }),
            Choice::Land(i) => {
                let land = |c: &&queries::PlayableCard| {
                    c.object == same.id[&i] && matches!(c.action, GameAction::PlayLand { .. })
                };
                let playable = queries::playable_cards(&self.s, p).cards;
                let a = playable.iter().find(land).unwrap();
                self.apply(a.action.clone())
            }
            c => {
                let q = match c {
                    Choice::Cast(i, _) => queries::TargetQuery::spell(same.id[&i]),
                    Choice::Activate(i, k) => {
                        let g = at(&self.g, &before);
                        queries::TargetQuery::ability(same.id[&i], self.place(&g, i, k, same))
                    }
                    c => unreachable!("{c:?}"),
                };
                let said = self.announce(by, q, same)?;
                let a = self.action(&self.g, &before, c, said, same);
                self.apply(a)?;
                if let Choice::Cast(i, _) = c
                    && self.person.is_some()
                {
                    self.paid_with(i);
                }
                Ok(())
            }
        }
    }

    /// Which mana was spent on the spell `i` is only known on the main engine
    /// when some of it went into making other mana.
    fn paid_with(&mut self, i: u8) {
        let name = &self.g.s.card(self.g.table, i).name;
        let ids = self.s.stack.iter().rev().filter_map(|x| match x.source {
            StackSource::Spell(id) => Some(id),
            _ => None,
        });
        let mut spells = ids.filter_map(|id| self.s.object(id));
        if let Some(spell) = spells.find(|o| *o.card.name == **name) {
            let paid = &mut self.g.s.paid[i as usize];
            paid.mana = spell.mana_spent_to_cast.len() as u8;
            let hues = spell
                .mana_spent_to_cast
                .iter()
                .map(|c| crate::follow::color(*c));
            paid.hues = hues.filter(|c| *c < 5).fold(0, |all, c| all | 1 << c);
        }
    }
}
