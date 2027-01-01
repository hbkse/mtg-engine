//! Random games between random two-colour decks of a set's cards that this
//! engine plays.
//! `random_games compare <export dir> <set> <seconds> <seed>` plays each game
//! on the main engine too, makes the same choices there, and compares what
//! may be chosen and the whole state at every choice. Each deck has four of
//! one card, which is each card of the set in turn.
//! `random_games speed <export dir> <set> <seconds> <seed>` times them on this
//! engine alone.
//! With `MISSED=<folder>`, `compare` keeps there the main engine's state as a
//! game goes another way, and each play it accepts but doesn't list.
//! With `ONLY=<file>`, decks have only the cards it names, one a line.
//! With `STARS=<file>`, the four are only of the cards it names, start on top
//! of the library, and are mostly played when they can be, as lands are. They
//! can be of other sets.
use mtg_engine_core::*;
use mtg_engine_turbo::both::{Both, Chooser, Random};
use mtg_engine_turbo::cards::{Makes, Table, sup, ty};
use mtg_engine_turbo::play::{Choice, Game};
use mtg_engine_turbo::state::{Kind, State, Way, Zone as At};
use std::collections::{BTreeMap, BTreeSet};

struct Pool {
    table: Table,
    defs: BTreeMap<u16, CardDefinition>,
    stars: Vec<u16>,
    /// `STARS` was given.
    eager: bool,
}

impl Pool {
    fn read(dir: &str, set: &str) -> Pool {
        let read = |p: String| std::fs::read_to_string(p).unwrap();
        let set: serde_json::Value =
            serde_json::from_str(&read(format!("{dir}/sets/{set}.json"))).unwrap();
        let only = std::env::var("ONLY").ok().map(read);
        let only: Option<Vec<&str>> = only.as_ref().map(|x| x.lines().collect());
        let mut pool = Pool {
            table: Table::default(),
            defs: BTreeMap::new(),
            stars: vec![],
            eager: false,
        };
        let stars = std::env::var("STARS").ok().map(read);
        let stars: Option<Vec<&str>> = stars.as_ref().map(|x| x.lines().collect());
        let index: serde_json::Value =
            serde_json::from_str(&read(format!("{dir}/index.json"))).unwrap();
        let mut ids: Vec<&str> = (set["entries"].as_array().unwrap().iter())
            .map(|e| e[1].as_str().unwrap())
            .collect();
        for (id, name) in index.as_object().unwrap() {
            let star = |x: &Vec<&str>| x.contains(&name.as_str().unwrap());
            if stars.as_ref().is_some_and(star) && !ids.contains(&&**id) {
                ids.push(id);
            }
        }
        for id in ids {
            let path = format!("{dir}/defs/{id}.json");
            if !std::path::Path::new(&path).exists() {
                continue;
            }
            let def: CardDefinition = serde_json::from_str(&read(path)).unwrap();
            if only.as_ref().is_some_and(|x| !x.contains(&&*def.name)) {
                continue;
            }
            if let Ok(i) = pool.table.add(&def) {
                pool.defs.insert(i, def);
            }
        }
        pool.eager = stars.is_some();
        let named = |d: &CardDefinition| stars.as_ref().is_none_or(|x| x.contains(&&*d.name));
        let stars = pool.defs.iter().filter(|(_, d)| named(d));
        pool.stars = stars.map(|(i, _)| *i).collect();
        pool
    }

    /// Seventeen lands and twenty-three spells, sixteen of them creatures.
    /// With a card named, four of it, in its colours.
    fn deck(&self, r: &mut Random, star: Option<u16>) -> Vec<u16> {
        let mut ours = star.map_or(0, |i| {
            let c = &self.table.cards[i as usize];
            (c.colors | c.cost.mask) & 0b11111
        });
        while ours.count_ones() < 2 {
            ours |= 1 << r.below(5);
        }
        let (mut creatures, mut others, mut lands, mut basics) = (vec![], vec![], vec![], [0; 6]);
        for &i in self.defs.keys() {
            let c = &self.table.cards[i as usize];
            if c.is(ty::LAND) {
                let makes = c.mana.iter().fold(0, |m, a| match a.makes {
                    Makes::One(c, _) => m | c,
                    _ => m,
                });
                if c.supers & sup::BASIC != 0 {
                    basics[makes.trailing_zeros() as usize] = i;
                } else if makes & 31 & !ours == 0 || makes & 31 == 31 {
                    lands.push(i);
                }
            } else if c.colors & !ours == 0 && c.cost.mask & !ours & 0b11111 == 0 {
                if c.is(ty::CREATURE) {
                    creatures.push(i);
                } else {
                    others.push(i);
                }
            }
        }
        r.shuffle(&mut creatures);
        r.shuffle(&mut others);
        r.shuffle(&mut lands);
        creatures.truncate(16 - r.below(5));
        let stars = [star; 4].into_iter().flatten().collect::<Vec<u16>>();
        if self.eager {
            creatures.truncate(10);
        }
        let spells = if self.eager { 18 } else { 23 };
        others.truncate(spells - creatures.len() - stars.len());
        lands.truncate(3);
        let mut deck = [stars, creatures, others, lands].concat();
        let colors: Vec<usize> = (0..5).filter(|c| ours >> c & 1 != 0).collect();
        while deck.len() < 40 {
            deck.push(basics[colors[deck.len() % colors.len()]]);
        }
        r.shuffle(&mut deck);
        if self.eager {
            deck.sort_by_key(|i| Some(*i) != star);
            r.shuffle(&mut deck[2..]);
        }
        deck
    }
}

/// Any choice, but for those that make a game more telling.
struct Mostly<'a> {
    r: Random,
    /// The cards to play when they can be.
    eager: &'a [u16],
}

impl Chooser for Mostly<'_> {
    fn choose(&mut self, both: &Both) -> Choice {
        let (g, r) = (&both.g, &mut self.r);
        let mut c = g.options[r.below(g.options.len())];
        // Most games would be over before there is much to cast.
        if c == Choice::Pass && g.options.len() > 1 && r.below(2) == 0 {
            c = g.options[1 + r.below(g.options.len() - 1)];
        }
        if !self.eager.is_empty() && r.below(4) != 0 {
            let good = |c: &&Choice| match c {
                Choice::Land(_) | Choice::Yes => true,
                Choice::Cast(i, _) | Choice::Activate(i, _) => {
                    self.eager.contains(&g.s.objects[*i as usize].card)
                }
                _ => false,
            };
            let good: Vec<&Choice> = g.options.iter().filter(good).collect();
            if !good.is_empty() {
                c = *good[r.below(good.len())];
            }
            // A planeswalker is saving up for its last ability.
            if let Choice::Activate(i, _) = c {
                let card = g.s.card(g.table, i);
                let last = Choice::Activate(i, card.activated.len() as u8 - 1);
                if card.is(ty::PLANESWALKER) {
                    let all = &g.options;
                    let first = Choice::Activate(i, 0);
                    c = *(all.iter().find(|c| **c == last))
                        .or(all.iter().find(|c| **c == first))
                        .unwrap_or(&c);
                }
            }
        }
        c
    }

    fn compares(&mut self) -> bool {
        self.r.below(4) == 0
    }
}

/// Says which game it was when one panics.
struct Playing(u64);
impl Drop for Playing {
    fn drop(&mut self) {
        if std::thread::panicking() {
            println!("game {} panicked", self.0);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [mode, dir, set, seconds, seed, first @ ..] = &args[..] else {
        panic!("random_games <compare | speed> <export dir> <set> <seconds> <seed> [first game]")
    };
    let first: u64 = first.first().map_or(0, |n| n.parse().unwrap());
    let (seconds, seed): (f64, u64) = (seconds.parse().unwrap(), seed.parse().unwrap());
    let pool = Pool::read(dir, set);
    println!("{} of the set's cards", pool.defs.len());
    if mode == "speed" {
        speed(&pool, seconds, seed);
    } else {
        lockstep(&pool, seconds, seed, first);
    }
}

fn random(seed: u64, game: u64) -> Random {
    let mut r = Random((seed << 32 | game).wrapping_mul(0x9E3779B97F4A7C15) | 1);
    (0..8).for_each(|_| {
        r.below(2);
    });
    r
}

fn speed(pool: &Pool, seconds: f64, seed: u64) {
    let decks: Vec<[Vec<u16>; 2]> = (0..1000)
        .map(|g| {
            let mut r = random(seed, g);
            [pool.deck(&mut r, None), pool.deck(&mut r, None)]
        })
        .collect();
    let (mut choices, mut turns, mut unfinished, mut full) = (0u64, 0u64, 0u64, 0u64);
    let start = std::time::Instant::now();
    let mut slowest = (0.0, 0);
    let mut games = 0;
    while games % 100 != 0 || start.elapsed().as_secs_f64() < seconds {
        let n = games;
        games += 1;
        let since = start.elapsed().as_secs_f64();
        let mut r = random(seed, 1000 + n);
        let [a, b] = &decks[n as usize % decks.len()];
        let (mut a, mut b) = (a.clone(), b.clone());
        r.shuffle(&mut a);
        r.shuffle(&mut b);
        let s = State::new(&pool.table, [&a, &b], (n % 2) as u8);
        let mut g = Game::new(&pool.table, s, false);
        while !g.over() && g.s.turn < 200 {
            choices += 1;
            g.choose(g.options[r.below(g.options.len())]);
        }
        unfinished += !g.over() as u64;
        full += g.s.full as u64;
        turns += g.s.turn as u64;
        let took = start.elapsed().as_secs_f64() - since;
        if took > slowest.0 {
            slowest = (took, n);
            eprintln!("game {n} took {:.1} ms, {} turns", took * 1e3, g.s.turn);
        }
    }
    let t = start.elapsed().as_secs_f64();
    println!(
        "{games} games in {t:.2} s: {:.0} an hour on one core; {:.0} ns a choice, {:.1} choices and {:.1} turns a game, {unfinished} unfinished, {full} out of room; a state is {} bytes",
        games as f64 / t * 3600.0,
        t * 1e9 / choices as f64,
        choices as f64 / games as f64,
        turns as f64 / games as f64,
        size_of::<State>(),
    );
}

fn lockstep(pool: &Pool, seconds: f64, seed: u64, first: u64) {
    // The whole story of a game asked for.
    let tail = if first > 0 { usize::MAX } else { 6 };
    let (mut alike, mut choices, mut missed, mut full) = (0, 0, 0, 0);
    let mut why = BTreeMap::<String, u32>::new();
    // Cards seen in play, texts seen on the stack, and ways of casting.
    let mut played = BTreeSet::new();
    let mut texts = BTreeSet::new();
    let mut casts = BTreeSet::new();
    let start = std::time::Instant::now();
    let mut games = 0;
    while start.elapsed().as_secs_f64() < seconds {
        let n = first + games;
        games += 1;
        let _playing = Playing(n);
        let mut r = random(seed, n);
        // Each card gets its turn.
        let star = |k: u64| {
            let at = (seed * 997 + n * 2 + k) % pool.stars.len() as u64;
            Some(pool.stars[at as usize])
        };
        let decks = [0, 1].map(|k| pool.deck(&mut r, star(k)));
        let starting = r.below(2) as u8;
        let defs = |d: &[u16]| d.iter().map(|i| pool.defs[i].clone()).collect();
        let s = GameState::new(GameConfig {
            shuffle: false,
            mulligans: false,
            minimum_deck_size: 40,
            starting_player: Some(PlayerId(starting)),
            ..GameConfig::two_player(defs(&decks[0]), defs(&decks[1]))
        })
        .unwrap();
        let order = [0, 1].map(|p| {
            let id = |c: &ObjectId| {
                let name = &s.object(*c).unwrap().card.name;
                *pool.defs.iter().find(|(_, d)| d.name == *name).unwrap().0
            };
            let them = &s.players[p];
            them.library
                .iter()
                .rev()
                .chain(them.hand.iter().rev())
                .map(id)
                .collect::<Vec<u16>>()
        });
        let mut t = State::new(&pool.table, [&order[0], &order[1]], starting);
        // Lands tapped with care and without.
        t.careful = r.below(4) as u8;
        let mut both = Both::new(Game::new(&pool.table, t, true), s);
        let mut by = Mostly {
            r,
            eager: if pool.eager { &pool.stars } else { &[] },
        };
        let mut end = loop {
            for x in both.g.s.stack.iter() {
                texts.insert(x.text);
                if x.kind == Kind::Spell {
                    casts.insert((x.card, x.way as u8));
                    if x.kicked {
                        casts.insert((x.card, u8::MAX));
                    }
                }
            }
            match both.step(&mut by) {
                // From here on it isn't the game any more.
                _ if both.g.s.full => break None,
                Ok(true) if both.g.s.turn < 100 => {}
                Ok(_) => break None,
                Err(e) => break Some(e),
            }
        };
        // Skipping the choices with one option plays the same game.
        let mut quick = Game::new(&pool.table, t, false);
        both.choices.iter().for_each(|c| quick.choose(*c));
        let ends = |g: &Game| format!("{:?}", (g.s.life, g.s.turn, g.s.winner, &g.s.objects[..]));
        if both.g.s.full {
            full += 1;
            let s = &both.g.s;
            let used = s.objects.iter().filter(|o| o.zone != At::Nowhere);
            println!(
                "game {n} ran out of room: {} objects, {} triggers, {} on the stack, {} lasting, {} delayed",
                used.count(),
                s.triggers.len(),
                s.stack.len(),
                s.lasting_len,
                s.delayed.len(),
            );
        }
        if end.is_none() && !both.g.s.full && ends(&quick) != ends(&both.g) {
            end = Some("skipping forced choices plays another game".into());
        }
        choices += both.choices.len();
        played.extend(both.g.s.objects.iter().filter_map(|o| {
            let there = o.generation > 2 || o.zone == At::Battlefield;
            there.then_some(o.card)
        }));
        missed += both.missed;
        match end {
            None => alike += 1,
            Some(e) => {
                if let Ok(to) = std::env::var("MISSED") {
                    let kept = serde_json::to_string(&both.s).unwrap();
                    std::fs::write(format!("{to}/game-{n}.json"), kept).unwrap();
                }
                let there = [0, 1].map(|p| {
                    let of = both.s.permanents_controlled_by(PlayerId(p));
                    let of: Vec<String> = of.into_iter().map(|i| both.called(i)).collect();
                    of.join(", ")
                });
                let exile = both.s.exile.iter().map(|i| both.called(*i));
                let exile = exile.collect::<Vec<_>>().join(", ");
                println!(
                    "game {n}, turn {}, {:?}, {:?} of {} asked {:?}: {e}\n    after {}\n    asked {:?}\n    with {there:?}\n    in exile {exile:?}\n    where {}",
                    both.g.s.turn,
                    both.g.s.step,
                    both.g.s.player,
                    both.g.options.len(),
                    both.g.s.pending,
                    both.log[both.log.len().saturating_sub(tail)..].join("; "),
                    both.s.pending,
                    both.s.log[both.s.log.len().saturating_sub(2 * tail)..]
                        .iter()
                        .map(|m| m.to_string())
                        .collect::<Vec<_>>()
                        .join(" "),
                );
                let kind = e.split(':').take(2).collect::<Vec<_>>().join(":");
                let kind = kind.chars().take(120).collect();
                *why.entry(kind).or_default() += 1;
            }
        }
        debug_assert!(
            both.g
                .s
                .objects
                .iter()
                .all(|o| o.zone != At::Stack || both.g.over() || !both.g.s.stack.is_empty())
        );
    }
    let mut never = vec![];
    for (i, def) in &pool.defs {
        let card = &pool.table.cards[*i as usize];
        let mut missing = |yes: bool, what: String| {
            if yes {
                never.push(format!("{}{what}", def.name));
            }
        };
        let spell = card.is(ty::INSTANT | ty::SORCERY);
        missing(!spell && !played.contains(i), String::new());
        for (k, t) in card.modes.iter().enumerate() {
            missing(!texts.contains(t), format!(": mode {k}"));
        }
        for (k, a) in card.activated.iter().enumerate() {
            missing(!texts.contains(&a.text), format!(": activated {k}"));
        }
        for (k, a) in card.triggered.iter().enumerate() {
            for (m, t) in a.modes.iter().enumerate() {
                missing(!texts.contains(t), format!(": triggered {k}.{m}"));
            }
        }
        for (has, way) in [
            (card.flashback.is_some(), Way::Flashback),
            (card.alternative.is_some(), Way::Alternative),
            (card.flash_for.is_some(), Way::Flash),
            (card.from_graveyard_for.is_some(), Way::Graveyard),
        ] {
            let yes = has && !casts.contains(&(*i, way as u8));
            missing(yes, format!(": {way:?}"));
        }
        let kicked = casts.contains(&(*i, u8::MAX));
        missing(card.kicker.is_some() && !kicked, ": kicked".into());
    }
    println!("never seen: {}", never.join("; "));
    println!(
        "{alike} of {games} games alike, over {choices} choices; {full} ran out of room; {missed} times the main engine didn't list a spell it accepts; {why:?}"
    );
}
