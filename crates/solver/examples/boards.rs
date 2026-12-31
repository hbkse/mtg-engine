//! Plays the prepared boards of the MAS benchmark
//! (<https://github.com/wylieconlon/mas-benchmark>, its rules test) and prints
//! what's on the table at the end of each, for the benchmark's own scorer:
//! nothing here says what's right.
//!
//! ```text
//! cargo run --release -p mtg-engine-solver --example boards -- <boards/rules.json> [board id ...] > out.txt
//! python3 <benchmark>/score/boards.py rules out.txt
//!   TRACE=1   print each action, question and answer to stderr
//! ```
//!
//! A board is a game stopped at one moment, a script of moves, and when to
//! look. Everyone the script doesn't name passes. A question is answered by
//! the script's targets and words (`Driver::ranked`, `Driver::agrees`), which
//! the engine's own words are matched with; when nothing there fits, nothing
//! optional is paid and the first legal choice is taken.
//!
//! The engine plays no Commander games (rule 903), so a board about them is
//! refused with `not loadable`, as is one with a card it hasn't got.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

use mtg_engine::action::{
    AdditionalCost, AlternativeCost, AttackDeclaration, BlockDeclaration, DamageAssignment,
    ManaSource, Payment,
};
use mtg_engine::queries::{
    self, Asked, CastInfo, CostChoice, DivisionAnswer, PlayKind, Shown, TargetQuery,
};
use mtg_engine::scenario::Scenario;
use mtg_engine::target::Target;
use mtg_engine::turn::Step;
use mtg_engine::zone::Zone;
use mtg_engine::*;
use mtg_engine_solver::costs;
use mtg_engine_solver::gaps::{Gaps, product, subsets_capped};
use mtg_engine_solver::targets::target_vectors;
use serde::Deserialize;

#[derive(Deserialize)]
struct Board {
    id: String,
    turn: u32,
    active: u8,
    players: Vec<Seat>,
    script: Vec<Move>,
    #[serde(default)]
    choices: Vec<String>,
    check_at: String,
    #[serde(default)]
    rules: Vec<String>,
    #[serde(default)]
    tests: Vec<String>,
}

#[derive(Deserialize)]
#[serde(default)]
#[derive(Default)]
struct Seat {
    life: i32,
    hand: Vec<String>,
    library: Vec<String>,
    graveyard: Vec<String>,
    exile: Vec<String>,
    command: Vec<String>,
    battlefield: Vec<Permanent>,
    commander_casts: BTreeMap<String, u32>,
    commander_damage: serde_json::Value,
}

#[derive(Deserialize)]
struct Permanent {
    name: String,
    id: Option<String>,
    #[serde(default)]
    tapped: bool,
    #[serde(default)]
    sick: bool,
    #[serde(default)]
    counters: BTreeMap<String, u32>,
    attached_to: Option<String>,
    owner: Option<u8>,
    token: Option<Token>,
}

#[derive(Deserialize)]
struct Token {
    types: String,
    power: i32,
    toughness: i32,
    colors: String,
}

/// One move of a script.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct Move {
    #[serde(rename = "do")]
    what: String,
    seat: u8,
    card: String,
    ability: String,
    targets: Vec<String>,
    x: Option<u32>,
    how: String,
    from: Option<String>,
    in_response_to: Option<String>,
    choices: Vec<String>,
    attackers: Vec<Attack>,
    blocks: Vec<Block>,
    turn: u32,
    step: Option<String>,
    refused: bool,
}

#[derive(Clone, Deserialize)]
struct Attack {
    id: String,
    defender: String,
}

#[derive(Clone, Deserialize)]
struct Block {
    blocker: String,
    attacker: String,
}

/// A card's name as the benchmark compares it: its front face's, a token's
/// without "Token".
fn front(name: &str) -> String {
    let front = name.split(" // ").next().unwrap_or(name);
    front.replace(" Token", "").to_lowercase()
}

/// Whether `card` goes by `name`, as either face or as its Adventure.
fn is_named(card: &CardDefinition, name: &str) -> bool {
    let name = front(name);
    let back = card.back_face_definition().map(|b| front(&b.name));
    let inset = card.inset_spell.as_ref().map(|i| front(&i.name));
    front(&card.name) == name || back.as_ref() == Some(&name) || inset.as_ref() == Some(&name)
}

/// Where a step of a script is in the turn.
fn place(step: Step) -> u32 {
    match step {
        Step::Untap => 0,
        Step::Upkeep => 1,
        Step::Draw => 2,
        Step::PrecombatMain => 3,
        Step::BeginningOfCombat => 4,
        Step::DeclareAttackers => 5,
        Step::DeclareBlockers => 6,
        Step::FirstStrikeCombatDamage | Step::CombatDamage => 7,
        Step::EndOfCombat => 8,
        Step::PostcombatMain => 9,
        Step::End => 10,
        Step::Cleanup => 11,
    }
}

fn place_named(step: &str) -> u32 {
    match step {
        "upkeep" => 1,
        "draw" => 2,
        "main1" => 3,
        "combat_begin" => 4,
        "attackers" => 5,
        "blockers" => 6,
        "damage" => 7,
        "main2" => 9,
        "end" => 10,
        _ => panic!("no step is called {step}"),
    }
}

/// The numbers a script's words spell out ("exile seven cards").
fn number_in(words: &str) -> Option<usize> {
    let numbers = [
        ("two", 2),
        ("twice", 2),
        ("three", 3),
        ("four", 4),
        ("five", 5),
        ("six", 6),
        ("seven", 7),
    ];
    let find = |w: &str| numbers.iter().find(|(n, _)| *n == w).map(|(_, n)| *n);
    words
        .split(|c: char| !c.is_alphanumeric())
        .find_map(|w| find(w).or_else(|| w.parse().ok()))
}

/// How many of `said`'s longer words and numbers are in `text`.
fn shared(said: &str, text: &str) -> usize {
    let plain = |t: &str| -> Vec<String> {
        let parts = t.split(|c: char| !c.is_alphanumeric() && c != '+' && c != '/');
        let parts = parts.filter(|w| !w.is_empty());
        parts
            .map(|w| number_in(w).map_or(w.to_lowercase(), |n| n.to_string()))
            .collect()
    };
    let text = plain(text);
    let number = |w: &String| w.parse::<usize>().is_ok();
    let within = |w: &&String| match number(w) {
        true => text.contains(*w),
        false => w.len() > 3 && text.iter().any(|t| t.contains(w.as_str())),
    };
    // "Seat 0" is who, not how many.
    let said = (0..4).fold(said.to_string(), |said, n| {
        said.replace(&format!("seat {n}"), "")
    });
    plain(&said).iter().filter(within).count()
}

/// Whether `word` is in `text` where a word begins.
fn at_a_word(text: &str, word: &str) -> Option<usize> {
    text.match_indices(word)
        .map(|(at, _)| at)
        .find(|at| !text[..*at].ends_with(|c: char| c.is_alphanumeric()))
}

struct Driver<'a> {
    board: &'a Board,
    s: GameState,
    todo: VecDeque<Move>,
    /// The last move taken, whose words answer what's asked.
    now: Move,
    /// How often each of its words answered something.
    used: HashMap<String, usize>,
    ids: HashMap<String, ObjectId>,
    /// Tokens made since the start, as `seat:name`.
    made: Vec<String>,
    notes: Vec<String>,
    trace: bool,
    last_refusal: String,
}

impl<'a> Driver<'a> {
    fn new(board: &'a Board, trace: bool) -> Result<Self, String> {
        let commander = board.rules.iter().any(|r| r.starts_with("903"))
            || board
                .script
                .iter()
                .any(|m| m.from.as_deref() == Some("command"))
            || board
                .players
                .iter()
                .any(|p| !p.commander_casts.is_empty() || !p.commander_damage.is_null());
        if commander {
            return Err("not loadable: Commander rules (903)".into());
        }
        let card = |name: &String| {
            let card = registry::card_named(name)
                .or_else(|| registry::card_named(name.split(" // ").next().unwrap_or(name)));
            card.ok_or_else(|| format!("not loadable: {name}"))
        };
        for name in &board.tests {
            let card = card(name)?;
            let text = card.oracle_id.as_ref().and_then(registry::oracle_text);
            // What a card says of a commander does nothing here.
            if text.is_some_and(|t| t.to_lowercase().contains("commander")) {
                return Err(format!("not loadable: Commander rules (903): {name}"));
            }
        }
        let mut start = Scenario::new()
            .players(board.players.len())
            .turn(board.turn)
            .active_player(PlayerId(board.active));
        let mut placed: Vec<&Permanent> = vec![];
        for (seat, p) in board.players.iter().enumerate() {
            let seat = PlayerId(seat as u8);
            start = start.life(seat, p.life);
            for c in &p.battlefield {
                let def = match &c.token {
                    Some(t) => {
                        let types: Vec<&str> =
                            t.types.split(' ').filter(|t| *t != "Creature").collect();
                        let colors: Vec<mana::Color> = t
                            .colors
                            .chars()
                            .map(|c| match c {
                                'W' => mana::Color::White,
                                'U' => mana::Color::Blue,
                                'B' => mana::Color::Black,
                                'R' => mana::Color::Red,
                                _ => mana::Color::Green,
                            })
                            .collect();
                        CardDefinition::creature_token(
                            &c.name,
                            &colors,
                            &types,
                            t.power,
                            t.toughness,
                        )
                    }
                    None => card(&c.name)?,
                };
                start = start.permanent(seat, def);
                placed.push(c);
            }
            for c in &p.hand {
                start = start.card_in_hand(seat, card(c)?);
            }
            for c in &p.library {
                start = start.card_in_library(seat, card(c)?);
            }
            for c in &p.graveyard {
                start = start.card_in_graveyard(seat, card(c)?);
            }
            for c in &p.exile {
                start = start.card_in_exile(seat, card(c)?);
            }
            for c in &p.command {
                start = start.card_in_command_zone(seat, card(c)?);
            }
        }
        let mut s = start.build();
        let on_table = s.battlefield.clone();
        let mut ids = HashMap::new();
        for (c, id) in placed.iter().zip(&on_table) {
            if let Some(name) = &c.id {
                ids.insert(name.clone(), *id);
            }
        }
        for (c, id) in placed.iter().zip(&on_table) {
            let to = c.attached_to.as_ref().map(|to| ids[to]);
            let o = s.object_mut(*id).expect("just placed");
            o.tapped = c.tapped;
            o.summoning_sick = c.sick;
            if let Some(owner) = c.owner {
                o.owner = PlayerId(owner);
            }
            if to.is_some() {
                o.attached_to = to;
            }
            for (kind, n) in &c.counters {
                let kind = match kind.as_str() {
                    "+1/+1" => CounterKind::PlusOnePlusOne,
                    "-1/-1" => CounterKind::MinusOneMinusOne,
                    "loyalty" => CounterKind::Loyalty,
                    other => CounterKind::Named(other.into()),
                };
                o.counters.insert(kind, *n);
            }
        }
        Ok(Driver {
            board,
            s,
            todo: board.script.iter().cloned().collect(),
            now: Move::default(),
            used: HashMap::new(),
            ids,
            made: vec![],
            notes: vec![],
            trace,
            last_refusal: String::new(),
        })
    }

    fn say(&self, text: impl FnOnce() -> String) {
        if self.trace {
            eprintln!("  {}", text());
        }
    }

    // ----- the script's words -------------------------------------------------

    fn words(&self) -> Vec<String> {
        let how = Some(&self.now.how).filter(|h| !h.is_empty());
        let all = self
            .now
            .choices
            .iter()
            .chain(how)
            .chain(&self.board.choices);
        all.map(|w| w.to_lowercase()).collect()
    }

    fn says(&self, text: &str) -> bool {
        self.words().iter().any(|w| w.contains(text))
    }

    /// Which of `names` the words name, first the ones named first: by one of
    /// the words at a time, the least used, each name for one of several that
    /// share it unless the words want more ("both", "three").
    fn ranked(&mut self, names: &[String], max: usize) -> Vec<usize> {
        let mut words = self.words();
        words.retain(|w| !w.ends_with(": no"));
        words.sort_by_key(|w| self.used.get(w).copied().unwrap_or(0));
        let mut out: Vec<usize> = vec![];
        for w in words {
            let many = ["both", "two", "three", "seven", "all"]
                .iter()
                .any(|m| at_a_word(&w, m).is_some());
            let mut hits: Vec<(usize, usize)> = vec![];
            for (i, name) in names.iter().enumerate() {
                let name = front(name);
                if name.is_empty() || out.contains(&i) {
                    continue;
                }
                let short = name.split(',').next().unwrap_or(&name);
                let at = at_a_word(&w, &name).or_else(|| at_a_word(&w, short));
                if let Some(at) = at
                    && (many || !hits.iter().any(|(there, _)| *there == at))
                {
                    hits.push((at, i));
                }
            }
            hits.sort();
            hits.truncate(max.saturating_sub(out.len()));
            if !hits.is_empty() {
                *self.used.entry(w).or_default() += 1;
                out.extend(hits.into_iter().map(|(_, i)| i));
                break;
            }
        }
        out
    }

    /// The answer to an offer by `source`: as `agrees`, but what someone else
    /// may pay to stop it isn't a payment of the player's.
    fn accepts(&self, source: &str, question: &str) -> bool {
        let offered = question.split(" unless ").next().unwrap_or(question);
        self.agrees(source, offered)
    }

    /// The answer to a yes-or-no question of `source`: what the words say, or
    /// yes to what's free and no to a payment.
    fn agrees(&self, source: &str, question: &str) -> bool {
        let q = question.to_lowercase();
        let source = front(source);
        let about = format!("pay for {source}:");
        if !source.is_empty()
            && let Some(w) = self.words().iter().find(|w| w.contains(&about))
            && (q.contains("pay") || q.contains("unless"))
        {
            return w.contains(": yes");
        }
        if self.says("never") {
            return false;
        }
        let pays = q.replace("without paying", "for free").contains("pay") || q.contains("unless");
        if pays {
            return self.says(": yes") && !(self.says("pay") && self.says(": no"));
        }
        self.says(": yes") || !self.says(": no") || self.says("pay")
    }

    // ----- the table ------------------------------------------------------------

    fn name_of(&self, id: ObjectId) -> String {
        let shown = self.s.characteristics_arc(id).map(|c| c.name.clone());
        let printed = || self.s.object(id).map(|o| o.card.name.clone());
        shown
            .filter(|n| !n.is_empty())
            .or_else(printed)
            .unwrap_or_default()
    }

    fn name_of_target(&self, t: &Target) -> String {
        match t {
            Target::Object(o) => self.name_of(*o),
            Target::Player(p) => format!("seat {}", p.0),
            Target::Unchosen => String::new(),
        }
    }

    /// What a script's target names now.
    fn target(&self, name: &str) -> Option<Target> {
        self.targets(name).first().copied()
    }

    /// All that `name` may mean: several permanents may share a name.
    fn targets(&self, name: &str) -> Vec<Target> {
        let s = &self.s;
        let among = |ids: &[ObjectId], name: &str| -> Vec<Target> {
            let named = ids
                .iter()
                .filter(|id| front(&self.name_of(**id)) == front(name));
            named.map(|id| Target::Object(*id)).collect()
        };
        if let Some(n) = name.strip_prefix("seat:") {
            let seat = n.parse().ok().map(|n| Target::Player(PlayerId(n)));
            return seat.into_iter().collect();
        }
        if let Some(n) = name.strip_prefix("name:") {
            return among(&s.battlefield, n);
        }
        if let Some(n) = name.strip_prefix("spell:") {
            let spells: Vec<ObjectId> = s
                .objects
                .values()
                .filter(|o| o.zone == Zone::Stack)
                .map(|o| o.id)
                .collect();
            return among(&spells, n);
        }
        if let Some(rest) = name.strip_prefix("graveyard:") {
            let (seat, n) = rest.split_once(':').expect("a seat and a name");
            let seat = PlayerId(seat.parse().expect("a seat"));
            return among(&s.player(seat).graveyard, n);
        }
        let id = self.ids.get(name.strip_prefix("id:").unwrap_or(name));
        id.map(|id| Target::Object(*id)).into_iter().collect()
    }

    fn quiet(&self) -> bool {
        self.s.pending.is_none() && self.s.stack.is_empty()
    }

    /// Whether this is the moment the board is looked at.
    fn at_check(&self) -> bool {
        let start = self.board.turn;
        let (turn, at, quiet) = (self.s.turn.number, place(self.s.turn.step), self.quiet());
        let last = start + self.board.script.iter().map(|m| m.turn).max().unwrap_or(0);
        let attacks = self.board.script.iter().any(|m| m.what == "attack");
        match self.board.check_at.as_str() {
            "after_script" => {
                turn > last || self.todo.is_empty() && quiet && turn == last && (!attacks || at > 8)
            }
            "end_of_turn" => turn > last || quiet && at == 10,
            "next_turn" => turn > start && (quiet && at >= 1 || at > 1),
            "next_main" => turn > start && quiet && at == 3,
            other => {
                let mut parts = other.split(':');
                let (kind, n) = (parts.next(), parts.next().and_then(|n| n.parse().ok()));
                let n: u32 = n.expect("a number");
                if kind == Some("end_of_seat") {
                    let theirs = u32::from(self.s.turn.active_player.0) == n;
                    return turn > start && quiet && theirs && at == 10;
                }
                let step = parts.next().map_or(3, place_named);
                turn > start + n || turn == start + n && at >= step && quiet
            }
        }
    }

    // ----- acting ---------------------------------------------------------------

    /// Applies `action`, keeping count of the tokens it makes.
    fn apply(&mut self, action: &GameAction) -> bool {
        match mtg_engine::apply(&self.s, action.clone(), &ApplyFlags::NONE) {
            Ok(after) => {
                let new = after.objects.values().filter(|o| {
                    !self.s.objects.contains_key(&o.id)
                        && o.zone == Zone::Battlefield
                        && (o.card.is_token || o.is_copy)
                });
                let new: Vec<(u8, String)> = new
                    .map(|o| (o.controller.0, o.card.name.replace(" Token", "")))
                    .collect();
                self.made
                    .extend(new.into_iter().map(|(p, n)| format!("{p}:{n}")));
                self.say(|| format!("{action:?}").chars().take(300).collect());
                self.s = after;
                true
            }
            Err(e) => {
                self.last_refusal = format!("{e} ({e:?})").chars().take(300).collect();
                false
            }
        }
    }

    /// Whether the next move's moment has come (`seat` has priority, or is
    /// asked to attack or block).
    fn due(&self, m: &Move) -> bool {
        let at = place(self.s.turn.step);
        if self.s.turn.number != self.board.turn + m.turn {
            return false;
        }
        let combat = m.what == "attack" || m.what == "block";
        let step = match &m.step {
            Some(step) => Some(place_named(step)),
            None if m.turn > 0 && !combat => Some(3),
            None => None,
        };
        if step.is_some_and(|step| step != at) {
            return false;
        }
        match &m.in_response_to {
            Some(spell) => self.target(&format!("spell:{spell}")).is_some(),
            None => combat || self.s.stack.is_empty(),
        }
    }

    fn begin(&mut self) -> Move {
        let m = self.todo.pop_front().expect("a move to begin");
        self.now = m.clone();
        self.used.clear();
        self.say(|| {
            let what = [&m.card, &m.ability, &m.how].map(|w| w.as_str()).join(" ");
            format!("== {} by seat {}: {what}", m.what, m.seat)
        });
        m
    }

    /// Takes the next move if it can be now; whether it did.
    fn next_move(&mut self, seat: PlayerId) -> bool {
        let Some(m) = self.todo.front().cloned() else {
            return false;
        };
        if PlayerId(m.seat) != seat || !self.due(&m) || matches!(&*m.what, "attack" | "block") {
            return false;
        }
        let before = (self.now.clone(), self.used.clone());
        self.now = m.clone();
        let done = match &*m.what {
            "cast" => self.cast(&m),
            "activate" => self.activate(&m),
            "play_land" => self.play_land(&m),
            "turn_up" => self.turn_up(&m),
            other => panic!("no move is called {other}"),
        };
        if done || m.refused {
            self.begin();
            return done;
        }
        self.say(|| format!("not now: {} {}: {}", m.what, m.card, self.last_refusal));
        (self.now, self.used) = before;
        false
    }

    /// Drops the moves whose moment has passed.
    fn drop_missed(&mut self) {
        while let Some(m) = self.todo.front() {
            let turn = self.board.turn + m.turn;
            if self.s.turn.number <= turn {
                return;
            }
            let what = [&m.card, &m.ability].map(|w| w.as_str()).join(" ");
            self.notes
                .push(format!("not driven: {} {what}", m.what).trim().to_string());
            self.todo.pop_front();
        }
    }

    fn play_land(&mut self, m: &Move) -> bool {
        let lands = queries::playable_lands(&self.s, PlayerId(m.seat)).cards;
        let land = lands.into_iter().find(|l| {
            let card = &self.s.object(l.object).expect("listed").card;
            let back = card.back_face_definition().map(|b| front(&b.name));
            match l.back_face {
                true => back == Some(front(&m.card)),
                false => front(&card.name) == front(&m.card),
            }
        });
        land.is_some_and(|l| self.apply(&l.action))
    }

    fn turn_up(&mut self, m: &Move) -> bool {
        let player = PlayerId(m.seat);
        let mine = self.s.permanents_controlled_by(player);
        let cards = mine.into_iter().filter(|id| {
            let card = self.s.object(*id);
            card.is_some_and(|o| {
                let printed = o.original_card.as_ref().unwrap_or(&o.card);
                o.face_down && (is_named(printed, &m.card) || is_named(&o.card, &m.card))
            })
        });
        let cards: Vec<ObjectId> = cards.collect();
        for option in queries::face_up_options(&self.s, player) {
            if !cards.contains(&option.permanent) {
                continue;
            }
            for additional in self.cost_answers(&option.costs, m.x.unwrap_or(0)) {
                let up = GameAction::turn_face_up(player, option.permanent).payment(Payment {
                    alternative: option.alternative,
                    additional,
                    ..Payment::default()
                });
                if self.pay(up.build()) {
                    return true;
                }
            }
        }
        false
    }

    /// `action` paid for: from the lands the words name, with life where they
    /// say so, or as the engine finds.
    fn pay(&mut self, action: GameAction) -> bool {
        let player = action.player();
        let mut tries = vec![];
        let with_life = self
            .words()
            .iter()
            .any(|w| w.contains("pay") && w.contains("life") && !w.contains(": no"));
        if with_life && let Some(most) = queries::life_payable(&self.s, &action) {
            let mut a = action.clone();
            if let Some(p) = payment_mut(&mut a) {
                p.phyrexian_life = most.count;
            }
            tries.push(a);
        }
        if let Some(w) = self.words().iter().find(|w| w.starts_with("pay with ")) {
            let named = self.s.permanents_controlled_by(player);
            let named = named.into_iter().filter(|id| {
                let name = front(&self.name_of(*id));
                w.contains(&name) && !self.s.object(*id).is_some_and(|o| o.tapped)
            });
            let named: Vec<ObjectId> = named.collect();
            for id in &named {
                self.say(|| format!("pays with {}", self.name_of(*id)));
            }
            let options = queries::mana_sources(&self.s, player);
            let kinds: Vec<Vec<ManaSource>> = named
                .iter()
                .map(|id| {
                    let its = options.iter().filter(|o| o.object == *id);
                    its.flat_map(|o| {
                        let of = |m: Option<ManaType>| ManaSource::new(*id, o.ability, m);
                        match o.options.is_empty() {
                            true => vec![of(None)],
                            false => o.options.iter().map(|m| of(Some(*m))).collect(),
                        }
                    })
                    .collect()
                })
                .collect();
            for sources in product(&kinds).into_iter().take(2_000) {
                let mut a = action.clone();
                if let Some(p) = payment_mut(&mut a) {
                    p.mana_sources = sources;
                }
                if self.apply(&a) {
                    return true;
                }
            }
        }
        tries.push(action);
        for a in tries {
            match queries::auto_payment(&self.s, &a) {
                Ok(paid) if self.apply(&paid) => return true,
                Ok(_) => {}
                Err(why) => self.last_refusal = why,
            }
        }
        false
    }

    /// The ways to answer `choices`, the ones the words fit best first.
    fn cost_answers(&mut self, choices: &[CostChoice], x: u32) -> Vec<Vec<AdditionalCost>> {
        let mut gaps = Gaps::default();
        let per: Vec<Vec<Vec<AdditionalCost>>> = choices
            .iter()
            .map(|c| costs::answers(c, x, &mut gaps))
            .collect();
        let words = self.words().join("; ");
        let several = ["delve", "convoke", "exile seven"];
        let several = several.iter().any(|w| words.contains(w));
        let score = |answer: &Vec<AdditionalCost>| -> i64 {
            let named: Vec<ObjectId> = answer.iter().flat_map(objects_of).collect();
            let said: Vec<i64> = named
                .iter()
                .filter_map(|id| words.find(&front(&self.name_of(*id))))
                .map(|at| at as i64)
                .collect();
            let fits = said.len() as i64;
            let n = named.len() as i64;
            match several {
                true => 1_000 - (n - number_in(&words).unwrap_or(0) as i64).abs() * 10 + fits,
                // Of two that are named, the one named first.
                false => (fits * 100 - n) * 10_000 - said.iter().min().unwrap_or(&0),
            }
        };
        let mut all: Vec<Vec<AdditionalCost>> = product(&per)
            .into_iter()
            .take(20_000)
            .map(|combo| combo.into_iter().flatten().collect())
            .collect();
        all.sort_by_cached_key(|a| -score(a));
        all.truncate(60);
        all
    }

    /// The choices of targets for `query` that are the script's: just those
    /// it names, or, when it names none, those the words do.
    fn aims(&mut self, player: PlayerId, query: &TargetQuery, x: u32) -> Vec<Vec<Target>> {
        let mut gaps = Gaps::default();
        let Some(all) = target_vectors(&self.s, player, query, Some(x), &mut gaps) else {
            return vec![];
        };
        let named: Vec<Vec<Target>> = self.now.targets.iter().map(|t| self.targets(t)).collect();
        let named: Vec<Vec<Target>> = named.into_iter().filter(|t| !t.is_empty()).collect();
        if named.is_empty() {
            return self.by_words(all);
        }
        let named = product(&named);
        let chosen = |v: &Vec<Target>| -> Vec<Target> {
            let some = v.iter().filter(|t| **t != Target::Unchosen);
            some.copied().collect()
        };
        let sorted = |mut v: Vec<Target>| {
            v.sort_by_key(|t| format!("{t:?}"));
            v
        };
        let wanted: Vec<Vec<Target>> = named.iter().cloned().map(sorted).collect();
        let (mut exact, mut same): (Vec<_>, Vec<_>) = all
            .into_iter()
            .filter(|v| wanted.contains(&sorted(chosen(v))))
            .partition(|v| named.contains(&chosen(v)));
        exact.append(&mut same);
        exact
    }

    /// `all`, the choice that names the most of what the words do first, and
    /// then one that names something.
    fn by_words(&mut self, mut all: Vec<Vec<Target>>) -> Vec<Vec<Target>> {
        let words = self.words();
        let score = |v: &Vec<Target>| -> i64 {
            let mut score = 0;
            for t in v {
                let name = front(&self.name_of_target(t));
                if name.is_empty() {
                    continue;
                }
                let hit = words.iter().any(|w| at_a_word(w, &name).is_some());
                score += if hit { 100 } else { 1 };
            }
            score
        };
        all.sort_by_cached_key(|v| -score(v));
        all.truncate(200);
        all
    }

    /// The cards `m` may cast: by its name, from where it says or the hand.
    fn to_cast(&self, m: &Move) -> Vec<ObjectId> {
        let player = PlayerId(m.seat);
        let from = m.from.as_deref();
        let found = queries::candidates(&self.s, player);
        let found = found.into_iter().filter(|(id, zone)| {
            let there = match from {
                Some("graveyard") => matches!(zone, Zone::Graveyard(_)),
                Some("exile") => *zone == Zone::Exile,
                Some("library") => matches!(zone, Zone::Library(_)),
                _ => true,
            };
            there && is_named(&self.s.object(*id).expect("listed").card, &m.card)
        });
        let mut found: Vec<(ObjectId, Zone)> = found.collect();
        found.sort_by_key(|(_, zone)| *zone != Zone::Hand(player));
        found.into_iter().map(|(id, _)| id).collect()
    }

    fn cast(&mut self, m: &Move) -> bool {
        self.last_refusal = "no such card to cast".into();
        self.to_cast(m)
            .into_iter()
            .any(|id| self.cast_card(m, id, None))
    }

    /// Casts `id` as `m` says, for `offered` if an effect lets it be cast.
    fn cast_card(&mut self, m: &Move, id: ObjectId, offered: Option<AlternativeCost>) -> bool {
        use AlternativeCost as A;
        let how = m.how.to_lowercase();
        let card = self.s.object(id).expect("there").card.clone();
        let back = card
            .back_face_definition()
            .is_some_and(|b| front(&b.name) == front(&m.card) && !b.is_land());
        let adventure = how.contains("adventure")
            || card
                .inset_spell
                .as_ref()
                .is_some_and(|i| front(&i.name) == front(&m.card));
        let Ok(info) = queries::cast_info(&self.s, id, back) else {
            return false;
        };
        let info = match &info.adventure {
            Some(a) if adventure => (*a.info).clone(),
            _ => info,
        };
        let ways: Vec<Option<A>> = match &*how {
            _ if offered.is_some() => vec![offered],
            h if h.contains("flashback") => vec![Some(A::Flashback)],
            h if h.contains("escape") => vec![Some(A::Escape)],
            h if h.contains("overload") => vec![Some(A::Overload)],
            h if h.contains("bestow") => vec![Some(A::Bestow)],
            h if h.contains("evoke") => vec![Some(A::Evoke)],
            h if h.contains("face down") => vec![Some(A::Morph), Some(A::Disguise)],
            h if h.contains("without paying") || h.starts_with("exile") => {
                vec![Some(A::Printed), Some(A::WithoutPayingManaCost)]
            }
            _ => {
                let mut ways = vec![None];
                ways.extend(info.keyword_costs.iter().map(|k| Some(k.alternative)));
                if info.alternative.is_some() && m.from.is_some() {
                    ways.push(Some(A::Printed));
                }
                ways
            }
        };
        let permissions: Vec<(Option<ObjectId>, CastInfo)> = std::iter::once((None, info.clone()))
            .chain(
                info.permissions
                    .iter()
                    .map(|p| (Some(p.source), (*p.info).clone())),
            )
            .collect();
        let kicked = how.contains("kicked");
        let kicker = kicked.then(|| AdditionalCost::Kicker {
            times: number_in(&how).unwrap_or(1) as u32,
        });
        let x = m.x.unwrap_or(0);
        for way in ways {
            for (permission, info) in &permissions {
                let modes = self.modes(info, &how);
                let keyword = info
                    .keyword_costs
                    .iter()
                    .find(|k| Some(k.alternative) == way);
                let mut asks = info.costs.clone();
                asks.extend(keyword.into_iter().flat_map(|k| k.costs.clone()));
                if offered.is_some()
                    && let Some(pending) = queries::pending_cast(&self.s)
                {
                    asks.extend(pending.costs);
                }
                for paid in self.cost_answers(&asks, x) {
                    for (mode, modes) in &modes {
                        let mut query = TargetQuery::spell(id)
                            .mode(*mode)
                            .modes(modes.clone())
                            .kicked(kicked)
                            .back_face(back)
                            .overloaded(way == Some(A::Overload))
                            .bestowed(way == Some(A::Bestow))
                            .adventure(adventure);
                        query.x = Some(x);
                        let face_down = matches!(way, Some(A::Morph | A::Disguise));
                        let aims = match face_down {
                            true => vec![vec![]],
                            false => self.aims(PlayerId(m.seat), &query, x),
                        };
                        if aims.is_empty() {
                            self.last_refusal = "no targets like that".into();
                        }
                        for targets in aims.into_iter().take(12) {
                            let additional = paid.iter().cloned().chain(kicker.clone()).collect();
                            let a = GameAction::cast(PlayerId(m.seat), id)
                                .x(x)
                                .mode(*mode)
                                .modes(modes.clone())
                                .targets(targets)
                                .back_face(back)
                                .adventure(adventure)
                                .permission(*permission)
                                .payment(Payment {
                                    additional,
                                    alternative: way,
                                    alternative_instance: keyword.and_then(|k| k.instance),
                                    ..Payment::default()
                                })
                                .build();
                            if self.pay(a) {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        false
    }

    /// The modes to try, the ones the words fit best first.
    fn modes(&mut self, info: &CastInfo, how: &str) -> Vec<(Option<usize>, Vec<usize>)> {
        if info.modes == 0 {
            return vec![(None, vec![])];
        }
        if how.contains("both modes") {
            return vec![(None, (0..info.modes).collect())];
        }
        let most = info.choose.max(info.more_modes.unwrap_or(0)).max(1) as usize;
        let least = info.choose_min.unwrap_or(info.choose).max(1) as usize;
        let mut sets = subsets_capped(info.modes, least, most, 1_000);
        let fits: Vec<usize> = info.mode_labels.iter().map(|l| self.fit(l)).collect();
        sets.sort_by_key(|set| {
            std::cmp::Reverse(set.iter().filter_map(|i| fits.get(*i)).sum::<usize>())
        });
        let named = |set: Vec<usize>| match set[..] {
            [one] => vec![(Some(one), vec![]), (None, vec![one])],
            _ => vec![(None, set)],
        };
        sets.into_iter().flat_map(named).collect()
    }

    /// How many of the script's longer words and numbers are in `text`.
    fn fit(&self, text: &str) -> usize {
        self.words().iter().map(|w| shared(w, text)).sum()
    }

    /// The same, less those of what the script says no to.
    fn wants(&self, text: &str) -> i64 {
        let words = self.words();
        let fits = words.iter().map(|w| match w.ends_with(": no") {
            true => -(shared(w, text) as i64),
            false => shared(w, text) as i64,
        });
        fits.sum()
    }

    fn activate(&mut self, m: &Move) -> bool {
        let player = PlayerId(m.seat);
        self.last_refusal = "no such ability".into();
        if m.ability.starts_with("Suspend") {
            let options = queries::suspend_options(&self.s, player);
            let card = options.iter().find(|o| front(&o.name) == front(&m.card));
            return card.is_some_and(|o| {
                let a = GameAction::suspend(player, o.card).build();
                self.pay(a)
            });
        }
        let plain = |t: &str| t.to_lowercase().replace('\u{2212}', "-");
        let wanted = plain(&m.ability);
        let mut found: Vec<(i64, ObjectId, usize)> = vec![];
        let mine = queries::candidates(&self.s, player).into_iter();
        let mine = mine.map(|(id, _)| id);
        let there: Vec<ObjectId> = self.s.battlefield.iter().copied().chain(mine).collect();
        for id in there {
            let printed = self
                .s
                .object(id)
                .is_some_and(|o| is_named(&o.card, &m.card));
            if !printed && front(&self.name_of(id)) != front(&m.card) {
                continue;
            }
            for info in queries::abilities_for(&self.s, id, player, None) {
                let texts = [
                    plain(info.text.as_deref().unwrap_or("")),
                    plain(&info.label),
                    plain(&info.description),
                ];
                let fit = |text: &String| {
                    let words = wanted.split(|c: char| !c.is_alphanumeric());
                    let shared = words.filter(|w| w.len() > 3 && text.contains(w)).count() as i64;
                    let whole = match () {
                        _ if text.starts_with(&wanted) => 120,
                        _ if text.contains(&wanted) => 100,
                        _ => 0,
                    };
                    let cost = wanted.split(':').next().unwrap_or("");
                    let cost = cost.len() < 5 && text.starts_with(&format!("{cost}:"));
                    whole + shared * 6 + if cost { 60 } else { 0 }
                };
                let best = texts.iter().map(fit).max().unwrap_or(0);
                if best > 0 {
                    found.push((-best, id, info.index));
                }
            }
        }
        found.sort();
        found
            .into_iter()
            .any(|(_, id, index)| self.activate_this(m, id, index))
    }

    fn activate_this(&mut self, m: &Move, id: ObjectId, index: usize) -> bool {
        let player = PlayerId(m.seat);
        let x = m.x.unwrap_or(0);
        let infos = queries::abilities_for(&self.s, id, player, m.x);
        let Some(info) = infos.into_iter().find(|i| i.index == index) else {
            return false;
        };
        let modes: Vec<Option<usize>> = match info.modes.len() {
            0 => vec![None],
            n => (0..n).map(Some).collect(),
        };
        let mut mana: Vec<Option<ManaType>> = info.mana_options.iter().copied().map(Some).collect();
        mana.push(None);
        for paid in self.cost_answers(&info.costs, x) {
            for mode in &modes {
                let query = TargetQuery::ability(id, index).mode(*mode);
                let aims = self.aims(player, &query, x);
                if aims.is_empty() {
                    self.last_refusal = "no targets like that".into();
                }
                for targets in aims.into_iter().take(12) {
                    for mana in &mana {
                        let mut a = GameAction::activate(player, id, index)
                            .targets(targets.clone())
                            .x(x)
                            .mana_choice(*mana)
                            .payment(Payment {
                                additional: paid.clone(),
                                ..Payment::default()
                            });
                        if let Some(mode) = mode {
                            a = a.mode(*mode);
                        }
                        if self.pay(a.build()) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    // ----- answering ------------------------------------------------------------

    /// Answers what's pending. An error if the engine takes no answer.
    fn answer(&mut self) -> Result<(), String> {
        let request = queries::request(&self.s).expect("something is pending");
        let player = request.player;
        let words = request.words.clone();
        let source = words.as_ref().and_then(|w| w.source.clone());
        let source = source.unwrap_or_default();
        let question = words.map(|w| [w.text, w.detail.unwrap_or_default()].join(" "));
        let question = question.unwrap_or_default();
        self.say(|| {
            let asked: String = format!("{:?}", request.asked).chars().take(400).collect();
            format!("? seat {}: {source}: {question} {asked}", player.0)
        });
        let tries = match request.asked {
            Asked::Attackers => return self.attack(player),
            Asked::Blockers { proposed, .. } => return self.block(player, proposed),
            Asked::Play {
                cards,
                lands,
                may_decline,
                ..
            } => return self.play_offered(player, &source, &question, cards, lands, may_decline),
            Asked::Payment { costs, .. } => {
                return self.pay_asked(player, &source, &question, &costs);
            }
            asked => self.answers(player, &source, &question, asked),
        };
        let n = tries.len();
        for a in tries {
            if self.apply(&a) {
                return Ok(());
            }
        }
        let why = &self.last_refusal;
        Err(format!("no answer of {n} to: {source}: {question}: {why}"))
    }

    fn answers(
        &mut self,
        player: PlayerId,
        source: &str,
        question: &str,
        asked: Asked,
    ) -> Vec<GameAction> {
        let option = |option| GameAction::ChooseOption { player, option };
        let objects = |objects| GameAction::ChooseObjects { player, objects };
        let aim = |targets| GameAction::ChooseTargets { player, targets };
        let name = |name| GameAction::ChooseName { player, name };
        match asked {
            Asked::Mulligan { .. } => vec![GameAction::KeepHand { player }],
            Asked::Objects {
                from,
                min,
                max,
                or_none,
                ..
            } => {
                let names: Vec<String> = from.iter().map(|o| self.name_of(*o)).collect();
                let mut picked = self.ranked(&names, max);
                let mut out = vec![];
                // With nothing said, a free card is taken.
                let q = question.to_lowercase();
                let gain = ["onto the battlefield", "your hand"]
                    .iter()
                    .any(|t| q.contains(t));
                if picked.is_empty() && min == 0 && gain && self.agrees(source, question) {
                    picked.extend(0..max.min(from.len()));
                }
                if picked.is_empty() && (or_none || min == 0) && !self.agrees(source, question) {
                    out.push(objects(vec![]));
                }
                for i in 0..from.len() {
                    if picked.len() < min && !picked.contains(&i) {
                        picked.push(i);
                    }
                }
                out.push(objects(picked.iter().map(|i| from[*i]).collect()));
                let any = subsets_capped(from.len(), min, max, 5_000);
                out.extend(
                    any.into_iter()
                        .map(|set| objects(set.into_iter().map(|i| from[i]).collect())),
                );
                out
            }
            Asked::Option {
                options,
                labels,
                shows,
            } => {
                let label = |o: &usize| match shows.get(*o) {
                    Some(Shown::Object(id)) => self.name_of(*id),
                    Some(Shown::Player(p)) => format!("seat {}", p.0),
                    _ => labels.get(*o).cloned().unwrap_or_default(),
                };
                let names: Vec<String> = options.iter().map(label).collect();
                let first = match names.iter().position(|n| n == "Yes") {
                    Some(yes) if self.accepts(source, question) => vec![yes],
                    Some(_) => names.iter().position(|n| n == "No").into_iter().collect(),
                    None => {
                        let mut named = self.ranked(&names, 1);
                        if named.is_empty() {
                            let fits: Vec<i64> = names.iter().map(|n| self.wants(n)).collect();
                            let best = fits.iter().copied().max().unwrap_or(0);
                            named.extend(fits.iter().position(|f| *f == best));
                        }
                        named
                    }
                };
                let rest = 0..options.len();
                first
                    .into_iter()
                    .chain(rest)
                    .map(|i| option(options[i]))
                    .collect()
            }
            Asked::Several { labels } => {
                let fits = labels.iter().map(|l| self.fit(l));
                let sum = fits.enumerate().filter(|(_, f)| *f > 0);
                let sum: usize = sum.map(|(i, _)| 1 << i).sum();
                [sum, 1]
                    .into_iter()
                    .filter(|n| *n > 0)
                    .map(option)
                    .collect()
            }
            Asked::Name { names, labels } => {
                let first = self.ranked(&labels, 1).first().copied().unwrap_or(0);
                vec![name(names[first].clone())]
            }
            Asked::CardName { .. } => {
                let words = self.words();
                let words = words.iter().filter_map(|w| registry::card_name(w));
                words.chain(["Forest".to_string()]).map(name).collect()
            }
            Asked::Number {
                min, max, or_zero, ..
            } => {
                let said = self.words().iter().find_map(|w| number_in(w));
                let zero = or_zero.then_some(0);
                let most = max.unwrap_or(min + 20) as usize;
                let all = zero.into_iter().chain(min as usize..=most);
                said.into_iter().chain(all).map(option).collect()
            }
            Asked::Division {
                among,
                amount,
                answer,
            } => {
                let names: Vec<String> =
                    among.iter().map(|(t, _)| self.name_of_target(t)).collect();
                let mut order = self.ranked(&names, names.len());
                order.extend(
                    (0..among.len())
                        .filter(|i| !order.contains(i))
                        .collect::<Vec<_>>(),
                );
                let mut left = amount;
                let mut named: Vec<Target> = vec![];
                for i in order {
                    let n = left.min(among[i].1);
                    named.extend(std::iter::repeat_n(among[i].0, n as usize));
                    left -= n;
                }
                let ids = named.iter().filter_map(|t| match t {
                    Target::Object(o) => Some(*o),
                    _ => None,
                });
                vec![match answer {
                    DivisionAnswer::Objects => objects(ids.collect()),
                    DivisionAnswer::Targets => aim(named),
                }]
            }
            Asked::CombatDamage {
                amount,
                among,
                trample_to,
                as_though_unblocked,
                divided_among,
                ..
            } => {
                let mut left = amount;
                let mut assignment: Vec<DamageAssignment> = vec![];
                for (blocker, lethal) in &among {
                    let amount = left.min(*lethal);
                    left -= amount;
                    assignment.push(DamageAssignment {
                        target: Target::Object(*blocker),
                        amount,
                    });
                }
                match trample_to.or(as_though_unblocked) {
                    Some(target) => assignment.push(DamageAssignment {
                        target,
                        amount: left,
                    }),
                    None => match assignment.last_mut() {
                        Some(last) => last.amount += left,
                        None => assignment.extend(divided_among.first().map(|target| {
                            DamageAssignment {
                                target: *target,
                                amount,
                            }
                        })),
                    },
                }
                vec![GameAction::AssignCombatDamage { player, assignment }]
            }
            Asked::Targets { keep, .. } => {
                let keeps = !self.says("new target");
                let mut gaps = Gaps::default();
                let query = TargetQuery::pending();
                let all = target_vectors(&self.s, player, &query, None, &mut gaps);
                let all = all.unwrap_or_default();
                let named: Vec<Target> = self
                    .now
                    .targets
                    .iter()
                    .filter_map(|t| self.target(t))
                    .collect();
                let is = |v: &&Vec<Target>| !named.is_empty() && **v == named;
                // A trigger of the move itself: its targets are the script's.
                let of_the_move = front(source) == front(&self.now.card);
                let scripted: Vec<Vec<Target>> = all
                    .iter()
                    .filter(is)
                    .filter(|_| of_the_move)
                    .cloned()
                    .collect();
                let keep = keep.filter(|_| keeps);
                let by_words = self.by_words(all);
                let all = keep.into_iter().chain(scripted).chain(by_words);
                all.map(aim).collect()
            }
            Asked::AnyOf { among } => {
                let names: Vec<String> = among.iter().map(|t| self.name_of_target(t)).collect();
                let picked = self.ranked(&names, names.len());
                let all = self.agrees(source, question) && picked.is_empty();
                let picked = match all {
                    true => among.clone(),
                    false => picked.iter().map(|i| among[*i]).collect(),
                };
                vec![aim(picked), aim(vec![])]
            }
            Asked::ManaAbility {
                permanents,
                may_stop,
            } => {
                let mut out = vec![];
                for id in permanents {
                    for info in queries::abilities_for(&self.s, id, player, None) {
                        if info.mana_ability {
                            let a = queries::activation_action(&self.s, player, id, info.index);
                            out.extend(a);
                        }
                    }
                }
                out.extend(may_stop.then(|| option(0)));
                out
            }
            Asked::Attackers
            | Asked::Blockers { .. }
            | Asked::Play { .. }
            | Asked::Payment { .. } => unreachable!("answered before"),
        }
    }

    /// A cost to pay or not.
    fn pay_asked(
        &mut self,
        player: PlayerId,
        source: &str,
        question: &str,
        costs: &[CostChoice],
    ) -> Result<(), String> {
        let pays = |payment| GameAction::PayCost { player, payment };
        if self.agrees(source, &format!("pay {question}")) {
            for additional in self.cost_answers(costs, 0) {
                let payment = Payment {
                    additional,
                    ..Payment::default()
                };
                if self.pay(pays(Some(payment))) {
                    return Ok(());
                }
            }
        }
        match self.apply(&pays(None)) || self.pay(pays(Some(Payment::default()))) {
            true => Ok(()),
            false => Err(format!("neither paid nor not: {source}: {question}")),
        }
    }

    /// A card an effect lets be played.
    fn play_offered(
        &mut self,
        player: PlayerId,
        source: &str,
        question: &str,
        cards: Vec<ObjectId>,
        lands: Vec<ObjectId>,
        may_decline: bool,
    ) -> Result<(), String> {
        if self.agrees(source, &question.replace("paying", "")) || !may_decline {
            let alternative = queries::pending_cast(&self.s).and_then(|p| p.alternative);
            let said = self.now.clone();
            for id in cards {
                let m = Move {
                    seat: player.0,
                    card: self
                        .s
                        .object(id)
                        .map(|o| o.card.name.clone())
                        .unwrap_or_default(),
                    ..Move::default()
                };
                // Its targets are in the words, not the move's own.
                self.now.targets.clear();
                let done = self.cast_card(&m, id, alternative);
                self.now.targets = said.targets.clone();
                if done {
                    return Ok(());
                }
            }
            for land in lands {
                if self.apply(&GameAction::play_land(player, land).build()) {
                    return Ok(());
                }
            }
        }
        match self.apply(&GameAction::ChooseOption { player, option: 0 }) {
            true => Ok(()),
            false => Err(format!("no way to cast: {source}: {}", self.last_refusal)),
        }
    }

    fn attack(&mut self, player: PlayerId) -> Result<(), String> {
        let ready = self.todo.front().filter(|m| {
            m.what == "attack"
                && PlayerId(m.seat) == player
                && self.s.turn.number == self.board.turn + m.turn
        });
        if let Some(m) = ready.cloned() {
            self.now = m.clone();
            self.used.clear();
            let attackers: Vec<AttackDeclaration> = m
                .attackers
                .iter()
                .filter_map(|a| {
                    let Some(Target::Object(attacker)) = self.target(&a.id) else {
                        return None;
                    };
                    let target = match self.target(&a.defender)? {
                        Target::Player(p) => AttackTarget::Player(p),
                        Target::Object(o) => AttackTarget::Planeswalker(o),
                        Target::Unchosen => return None,
                    };
                    Some(AttackDeclaration { attacker, target })
                })
                .collect();
            let mut a = GameAction::declare_attackers(player, attackers.clone());
            if self.says("exert") {
                let words = self.words();
                let named = |id: ObjectId| {
                    let name = front(&self.name_of(id));
                    words.iter().any(|w| w.contains(&format!("exert {name}")))
                };
                let exerted: Vec<ObjectId> = attackers.iter().map(|a| a.attacker).collect();
                let any = exerted.iter().any(|id| named(*id));
                for id in exerted {
                    if !any || named(id) {
                        a = a.exert(id);
                    }
                }
            }
            let a = a.build();
            let done = attackers.len() == m.attackers.len()
                && (self.apply(&a) || self.agrees("", "pay") && self.pay(a));
            if done || m.refused {
                self.begin();
            } else {
                self.say(|| format!("can't attack: {}", self.last_refusal));
            }
            if done {
                return Ok(());
            }
        }
        // As few as may: none, or as the engine must have it.
        if self.apply(&GameAction::declare_attackers(player, vec![]).build()) {
            return Ok(());
        }
        let options = queries::attack_options(&self.s, player);
        let options: Vec<Vec<AttackDeclaration>> = options
            .iter()
            .map(|o| {
                let to = o.targets.iter().map(|target| AttackDeclaration {
                    attacker: o.attacker,
                    target: *target,
                });
                to.collect()
            })
            .collect();
        for n in 1..=options.len() {
            for set in subsets_capped(options.len(), n, n, 500) {
                let some: Vec<Vec<AttackDeclaration>> =
                    set.iter().map(|i| options[*i].clone()).collect();
                for attack in product(&some).into_iter().take(500) {
                    if self.apply(&GameAction::declare_attackers(player, attack).build()) {
                        return Ok(());
                    }
                }
            }
        }
        Err(format!("no attack is legal: {}", self.last_refusal))
    }

    fn block(&mut self, player: PlayerId, proposed: Vec<BlockDeclaration>) -> Result<(), String> {
        if !proposed.is_empty() {
            let a = GameAction::declare_blockers(player, proposed).build();
            if self.pay(a) {
                return Ok(());
            }
        }
        let ready = self.todo.front().filter(|m| {
            m.what == "block"
                && PlayerId(m.seat) == player
                && self.s.turn.number == self.board.turn + m.turn
        });
        if let Some(m) = ready.cloned() {
            let object = |name: &str| match self.target(name) {
                Some(Target::Object(o)) => Some(o),
                _ => None,
            };
            let blocks: Vec<BlockDeclaration> = m
                .blocks
                .iter()
                .filter_map(|b| {
                    Some(BlockDeclaration {
                        blocker: object(&b.blocker)?,
                        attacker: object(&b.attacker)?,
                    })
                })
                .collect();
            let all = blocks.len() == m.blocks.len();
            let done = all && self.apply(&GameAction::declare_blockers(player, blocks).build());
            if done || m.refused {
                self.begin();
            } else {
                self.say(|| format!("can't block: {}", self.last_refusal));
            }
            if done {
                return Ok(());
            }
        }
        if self.apply(&GameAction::declare_blockers(player, vec![]).build()) {
            return Ok(());
        }
        let options = queries::block_options(&self.s, player);
        for o in options {
            for attacker in o.attackers {
                let block = BlockDeclaration {
                    blocker: o.blocker,
                    attacker,
                };
                if self.apply(&GameAction::declare_blockers(player, vec![block]).build()) {
                    return Ok(());
                }
            }
        }
        Err(format!("no block is legal: {}", self.last_refusal))
    }

    // ----- playing it out ---------------------------------------------------------

    fn run(&mut self) -> Result<(), String> {
        for _ in 0..3_000 {
            self.drop_missed();
            if self.s.is_finished() || self.at_check() {
                for m in &self.todo {
                    if !self.s.is_finished() {
                        self.notes.push(
                            format!("not driven: {} {}", m.what, m.card)
                                .trim()
                                .to_string(),
                        );
                    }
                }
                return Ok(());
            }
            if self.s.pending.is_some() {
                self.answer()?;
                continue;
            }
            let Some(player) = self.s.priority else {
                return Err("nobody has priority and nothing is asked".into());
            };
            if self.next_move(player) {
                continue;
            }
            if self.s.is_finished() || self.at_check() {
                continue;
            }
            if !self.apply(&GameAction::pass(player)) {
                return Err(format!("can't pass: {}", self.last_refusal));
            }
        }
        Err("the game doesn't get there".into())
    }

    /// The table in the benchmark's form (its docs/output.md).
    fn table(&self, seconds: f64) -> serde_json::Value {
        let s = &self.s;
        let names = |ids: &[ObjectId]| -> Vec<String> {
            let cards = ids.iter().filter_map(|id| s.object(*id));
            cards.map(|o| o.card.name.clone()).collect()
        };
        let seat = |p: &mtg_engine::player::Player| {
            let owned = |ids: &[ObjectId]| -> Vec<ObjectId> {
                let owns = |id: &&ObjectId| s.object(**id).is_some_and(|o| o.owner == p.id);
                ids.iter().filter(owns).copied().collect()
            };
            let castable: Vec<String> = queries::playable_cards(s, p.id)
                .cards
                .iter()
                .filter(|c| c.kind == PlayKind::Spell)
                .filter_map(|c| s.object(c.object).map(|o| o.card.name.clone()))
                .collect();
            let table: Vec<serde_json::Value> = s
                .permanents_controlled_by(p.id)
                .into_iter()
                .map(|id| {
                    let o = s.object(id).expect("a permanent");
                    let counters: Vec<String> = o
                        .counters
                        .iter()
                        .filter(|(_, n)| **n > 0)
                        .map(|(kind, n)| {
                            let kind = match kind {
                                CounterKind::PlusOnePlusOne => "P1P1".into(),
                                CounterKind::MinusOneMinusOne => "M1M1".into(),
                                other => other.key().to_uppercase(),
                            };
                            format!("{kind} x {n}")
                        })
                        .collect();
                    let shown = s.characteristics_arc(id).map(|c| c.name.clone());
                    serde_json::json!({
                        "name": shown.unwrap_or_default().replace(" Token", ""),
                        "counters": format!("[{}]", counters.join(", ")),
                        "token": o.card.is_token || o.is_copy,
                        "tapped": o.tapped,
                        "creature": s.is_creature(id),
                        "power": s.power(id).unwrap_or(0),
                        "toughness": s.toughness(id).unwrap_or(0),
                    })
                })
                .collect();
            serde_json::json!({
                "in_game": match &s.status {
                    // The game is over: only who won it is still in it.
                    GameStatus::Finished { winner } => *winner == Some(p.id),
                    _ => p.in_game(),
                },
                "life": p.life,
                "hand": names(&p.hand),
                "library": names(&p.library),
                "graveyard": names(&p.graveyard),
                "exile": names(&owned(&s.exile)),
                "command": names(&owned(&s.command)),
                "castable": castable,
                "battlefield": table,
            })
        };
        let seats: Vec<serde_json::Value> = s.players.iter().map(seat).collect();
        serde_json::json!({
            "id": self.board.id,
            "seed": 1,
            "active": s.turn.active_player.0,
            "seconds": seconds,
            "seats": seats,
        })
    }
}

/// The objects an entry of a payment names.
fn objects_of(cost: &AdditionalCost) -> Vec<ObjectId> {
    use AdditionalCost as A;
    match cost {
        A::Sacrifice(o) | A::Discard(o) | A::Reveal(o) | A::Exile(o) | A::Return(o) => vec![*o],
        A::Tap(all) | A::Convoke(all) | A::Delve(all) | A::Improvise(all) => all.clone(),
        A::RemoveCountersOfKind(all) => all.iter().map(|(o, _, _)| *o).collect(),
        _ => vec![],
    }
}

fn payment_mut(a: &mut GameAction) -> Option<&mut Payment> {
    match a {
        GameAction::CastSpell { payment, .. }
        | GameAction::ActivateAbility { payment, .. }
        | GameAction::Suspend { payment, .. }
        | GameAction::TurnFaceUp { payment, .. }
        | GameAction::DeclareAttackers { payment, .. } => Some(payment),
        GameAction::PayCost { payment, .. } => payment.as_mut(),
        _ => None,
    }
}

/// Plays one board, printing what the benchmark's scorer reads.
fn play(board: &Board, trace: bool) {
    let id = &board.id;
    let begun = Instant::now();
    let played = catch_unwind(AssertUnwindSafe(|| {
        let mut driver = Driver::new(board, trace)?;
        let done = driver.run();
        let seconds = begun.elapsed().as_secs_f64();
        if let Err(why) = done {
            driver.notes.push(format!("stopped: {why}"));
        }
        println!("BOARD\t{}", driver.table(seconds));
        println!("TOKENS\t{id}\t1\t{}", driver.made.join(","));
        for note in &driver.notes {
            println!("NOTE\t{id}\t1\t{}", note.replace(['\t', '\n'], " "));
        }
        Ok::<(), String>(())
    }));
    match played {
        Ok(Ok(())) => {}
        Ok(Err(why)) => println!("ERROR\t{id}\t{why}"),
        Err(_) => println!("ERROR\t{id}\ta panic"),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: boards <boards/rules.json> [board id ...]");
        std::process::exit(2);
    };
    let wanted: Vec<String> = args.collect();
    let text = std::fs::read_to_string(&path).expect("the file of boards");
    let boards: Vec<Board> = serde_json::from_str(&text).expect("boards");
    let trace = std::env::var("TRACE").is_ok();
    mtg_engine::cards::compiled_cards();
    // Some cards' definitions nest deeply.
    let games = std::thread::Builder::new().stack_size(64 << 20);
    let games = games.spawn(move || {
        for board in &boards {
            if wanted.is_empty() || wanted.contains(&board.id) {
                play(board, trace);
            }
        }
    });
    games.expect("a thread").join().expect("panics are caught");
}
