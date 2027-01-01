//! Small positions played at random on this engine and on core, compared at
//! every choice to the end of the turn. Any card will do, of whatever set.
//! `turbo_positions check <export dir> <file> [lines]` plays those of a file, such as
//! `turbo_positions.txt` beside this: one a line, with what one player has on the
//! battlefield | in hand | in the graveyard, and what the other has on the
//! battlefield | in the graveyard.
//! `turbo_positions find <export dir> <seconds> <seed>` puts together positions of
//! the cards this engine plays, and prints those that go another way there,
//! the same way. With `WITH=<file>`, one card of each is among those it names,
//! one a line.
use mtg_engine_core::{CardDefinition, GameState, PlayerId, Scenario};
use mtg_engine_turbo::both::{Both, Chooser, Random};
use mtg_engine_turbo::cards::{Table, ty};
use mtg_engine_turbo::play::{Choice, Game};
use mtg_engine_turbo::state::{Pending, State, Step, Zone};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

/// Enough that nobody loses before the turn is over.
const LIFE: i32 = 1000;
const TURN: u16 = 5;
/// Whose each part of a line is, and where it is.
const PARTS: [(u8, Zone); 5] = [
    (0, Zone::Battlefield),
    (0, Zone::Hand),
    (0, Zone::Graveyard),
    (1, Zone::Battlefield),
    (1, Zone::Graveyard),
];

type Defs = BTreeMap<String, CardDefinition>;

/// The cards named, or all of them.
fn read(dir: &str, only: Option<&[&str]>) -> Defs {
    let read = |p: String| std::fs::read_to_string(p).unwrap();
    let index: BTreeMap<String, String> =
        serde_json::from_str(&read(format!("{dir}/index.json"))).unwrap();
    let wanted = |x: &(&String, &String)| only.is_none_or(|o| o.contains(&&**x.1));
    let def = |(id, name): (&String, &String)| {
        let text = std::fs::read_to_string(format!("{dir}/defs/{id}.json")).ok()?;
        Some((name.clone(), serde_json::from_str(&text).unwrap()))
    };
    index.iter().filter(wanted).filter_map(def).collect()
}

/// "3 Island; Shock | Opt": the names in each part.
fn parts(line: &str) -> Vec<Vec<&str>> {
    let named = |x: &str| -> Option<(usize, usize)> {
        let (n, rest) = x.split_once(' ')?;
        Some((n.parse().ok()?, x.len() - rest.len()))
    };
    line.split('|')
        .map(|part| {
            let cards = part.split(';').map(str::trim).filter(|x| !x.is_empty());
            cards
                .flat_map(|x| match named(x) {
                    Some((n, at)) => vec![&x[at..]; n],
                    None => vec![x],
                })
                .collect()
        })
        .collect()
}

struct Position<'a> {
    at: Vec<Vec<&'a str>>,
    defs: &'a Defs,
}

impl Position<'_> {
    /// Each card, whose it is and where, in the order of its objects.
    fn cards(&self) -> impl Iterator<Item = (&CardDefinition, u8, Zone)> {
        self.at.iter().zip(PARTS).flat_map(|(names, (p, zone))| {
            let def = |n: &&str| self.defs.get(*n).unwrap_or_else(|| panic!("no card {n}"));
            names.iter().map(move |n| (def(n), p, zone))
        })
    }

    /// The tables, and the place there of each card.
    fn table(&self) -> Result<(Table, Vec<u16>), String> {
        let mut table = Table::default();
        let mut add = |(def, ..): (&CardDefinition, u8, Zone)| {
            let place = table.add(def);
            place.map_err(|e| format!("{} isn't played: {e}", def.name))
        };
        let places = self.cards().map(&mut add).collect::<Result<_, _>>()?;
        Ok((table, places))
    }

    fn here<'t>(&self, table: &'t Table, places: &[u16]) -> Game<'t> {
        let mut decks = [vec![], vec![]];
        for ((_, p, _), card) in self.cards().zip(places) {
            decks[p as usize].push(*card);
        }
        let s = State::with_hands(table, [&decks[0], &decks[1]], 0, [0, 0]);
        let mut g = Game::new(table, s, true);
        for (i, (_, _, zone)) in self.cards().enumerate() {
            g.s.put(table, i as u8, zone);
            let o = g.s.at(i as u8);
            o.sick = false;
            o.since = 0;
            if zone == Zone::Battlefield {
                o.loyalty = table.cards[places[i] as usize].loyalty as u16;
            }
        }
        g.s.turn = TURN;
        g.s.step = Step::PrecombatMain;
        g.s.life = [LIFE; 2];
        (g.s.active, g.s.player, g.s.receives, g.s.passes) = (0, 0, 0, 0);
        g.s.pending = Pending::Priority;
        g.s.dirty = true;
        g.list();
        g
    }

    fn there(&self) -> GameState {
        let mut s = Scenario::new().turn(TURN as u32);
        for p in [0, 1] {
            s = s.life(PlayerId(p), LIFE);
        }
        for (def, p, zone) in self.cards() {
            let (p, def) = (PlayerId(p), def.clone());
            s = match zone {
                Zone::Hand => s.card_in_hand(p, def),
                Zone::Graveyard => s.card_in_graveyard(p, def),
                _ => s.permanent(p, def),
            };
        }
        s.build()
    }

    /// Plays so many lines, and says where the first that goes another way
    /// does: the shortest of those there are.
    fn apart(&self, lines: u64) -> Option<String> {
        let (table, places) = match self.table() {
            Ok(x) => x,
            Err(e) => return Some(e),
        };
        // The main engine looks for what should die only once someone has acted.
        let g = self.here(&table, &places);
        let dead = |i: &u8| g.is_creature(*i) && g.size(*i).1 <= 0;
        if g.s.battlefield.iter().any(dead) {
            return None;
        }
        let line = |seed: u64| {
            let mut both = Both::new(self.here(&table, &places), self.there());
            let mut by = Any(Random(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1));
            let play = || -> Result<(), String> {
                for _ in 0..400 {
                    let on = both.step(&mut by);
                    let g = &both.g;
                    let over = g.s.step >= Step::End && g.s.pending == Pending::Priority;
                    if g.s.full || !on? || over {
                        break;
                    }
                }
                Ok(())
            };
            let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(play));
            let why = end.unwrap_or_else(|_| Err("a panic".into())).err()?;
            Some((
                both.log.len(),
                format!("{why}\n    after {}", both.log.join("; ")),
            ))
        };
        let wrong = (1..=lines).filter_map(line);
        wrong.min_by_key(|x| x.0).map(|x| x.1)
    }
}

/// Anything at all, but for doing nothing, which comes up less.
struct Any(Random);

impl Chooser for Any {
    fn choose(&mut self, both: &Both) -> Choice {
        let all = &both.g.options;
        let others = || all.iter().copied().filter(|c| *c != Choice::Pass);
        let n = others().count();
        if both.g.s.pending == Pending::Priority && n > 0 && self.0.below(5) > 0 {
            return others().nth(self.0.below(n)).unwrap();
        }
        all[self.0.below(all.len())]
    }

    fn compares(&mut self) -> bool {
        self.0.below(2) == 0
    }
}

/// On every core, with the stack that putting an engine through anything
/// wants.
fn on_each_core(work: impl Fn() + Sync) {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..cores {
            let thread = std::thread::Builder::new().stack_size(1 << 28);
            thread.spawn_scoped(scope, &work).unwrap();
        }
    });
}

fn check(dir: &str, file: &str, lines: u64) {
    let text = std::fs::read_to_string(file).unwrap();
    let all: Vec<&str> = (text.lines())
        .filter(|x| !x.trim().is_empty() && !x.starts_with('#'))
        .collect();
    let names: Vec<&str> = all.iter().flat_map(|x| parts(x).concat()).collect();
    let defs = read(dir, Some(&names));
    let (next, wrong) = (AtomicUsize::new(0), AtomicUsize::new(0));
    on_each_core(|| {
        while let Some(line) = all.get(next.fetch_add(1, Relaxed)) {
            let at = parts(line);
            if let Some(why) = (Position { at, defs: &defs }).apart(lines) {
                wrong.fetch_add(1, Relaxed);
                println!("{line}\n  => {why}");
            }
        }
    });
    let wrong = wrong.into_inner();
    println!("{} positions, {wrong} another way", all.len());
    std::process::exit((wrong > 0) as i32);
}

fn find(dir: &str, seconds: f64, seed: u64) {
    let defs = read(dir, None);
    let with = std::env::var("WITH").map(|x| std::fs::read_to_string(x).unwrap());
    // The colours each wants, and whether it can start on the battlefield.
    let mut cards = vec![];
    for (name, def) in &defs {
        let mut table = Table::default();
        if let Ok(i) = table.add(def) {
            let c = &table.cards[i as usize];
            let once = c.is(ty::INSTANT) || c.is(ty::SORCERY);
            let of = (c.colors | c.cost.mask) & 31;
            // There, an Aura is on nothing, nothing has counters, and nothing was
            // chosen as it entered.
            let dies =
                def.toughness.is_some_and(|n| n <= 0) || c.sized.is_some() || c.as_enters.is_some();
            let aura = table.subtype_names.iter().position(|x| x == "Aura");
            let stays = !once && !dies && aura.is_none_or(|i| c.subtypes >> i & 1 == 0);
            cards.push((&**name, if c.is(ty::LAND) { 0 } else { of }, stays));
        }
    }
    let first: Vec<_> = match &with {
        Ok(names) => {
            let named: Vec<&str> = names.lines().collect();
            (cards.iter().copied())
                .filter(|c| named.contains(&c.0))
                .collect()
        }
        Err(_) => cards.clone(),
    };
    println!("{} cards", cards.len());
    let start = Instant::now();
    let (next, wrong) = (AtomicUsize::new(0), Mutex::new(0));
    on_each_core(|| {
        while start.elapsed().as_secs_f64() < seconds {
            let n = next.fetch_add(1, Relaxed) as u64;
            let mut r = Random((seed << 32 | n).wrapping_mul(0x9E3779B97F4A7C15) | 1);
            (0..8).for_each(|_| _ = r.below(2));
            let mut at = vec![vec![]; 5];
            let mut colors = 0;
            for k in 0..4 + r.below(4) {
                let from = if k == 0 { &first } else { &cards };
                let (name, of, permanent) = from[r.below(from.len())];
                let part = match r.below(8) {
                    0..3 if permanent => 0,
                    3..5 if permanent && k > 0 => 3,
                    5 => 2,
                    _ => 1,
                };
                if part < 3 {
                    colors |= of;
                }
                at[part].push(name);
            }
            let basics = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
            let of = (0..5).filter(|c| colors == 0 || colors >> c & 1 != 0);
            let of: Vec<&str> = of.map(|c| basics[c]).collect();
            at[0].extend((0..8).map(|k| of[k % of.len()]));
            let line: Vec<String> = at.iter().map(|x| x.join("; ")).collect();
            if let Some(why) = (Position { at, defs: &defs }).apart(12) {
                *wrong.lock().unwrap() += 1;
                println!("{}\n  => {why}", line.join(" | "));
            }
        }
    });
    let (all, wrong) = (next.into_inner(), wrong.into_inner().unwrap());
    println!("{all} positions, {wrong} another way");
}

fn main() {
    std::panic::set_hook(Box::new(|x| eprintln!("{x}")));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(|x| &**x).collect();
    match args[..] {
        ["check", dir, file] => check(dir, file, 300),
        ["check", dir, file, lines] => check(dir, file, lines.parse().unwrap()),
        ["find", dir, seconds, seed] => find(dir, seconds.parse().unwrap(), seed.parse().unwrap()),
        _ => panic!(
            "turbo_positions check <export dir> <file> [lines], or find <export dir> <seconds> <seed>"
        ),
    }
}
