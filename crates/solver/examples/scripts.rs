//! Plays scripted tests: who has what where, who does what when, and what
//! must hold then. A script names cards and gives the answers in order, as
//! another engine's tests do, without saying which question each is for;
//! so every way to play it is looked for, those that use the script's
//! answers in order first, and a script holds if one of them ends as it says.
//!
//! ```text
//! cargo run --release -p mtg-engine-solver --example scripts -- tests.jsonl [name...] > out.jsonl
//! ```
//!
//! One script a line: `setup` (`["addCard", zone, player, name, count, tapped]`,
//! `["setLife", player, n]`), `acts` in order (`["castSpell", turn, step,
//! player, name, targets, ...]`, `["setChoice", player, answer]`, ...), `stop`
//! (`[turn, step]`) and `checks` (`["assertLife", player, n]`, ...). One line
//! out for each: `ok`, or what failed in the way that came closest, and that
//! way in words.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::time::{Duration, Instant};

use mtg_engine::ability::{Ability, StaticAbility};
use mtg_engine::action::{BlockDeclaration, ReplacementOrder};
use mtg_engine::card::{CardType, SplitHalf};
use mtg_engine::effect::Amount;
use mtg_engine::queries::{self, Asked};
use mtg_engine::scenario::Scenario;
use mtg_engine::target::{ObjectFilter, Target};
use mtg_engine::turn::Step;
use mtg_engine::*;
use mtg_engine_solver::describe::describe;
use mtg_engine_solver::gaps::{Gaps, permutations_capped};
use mtg_engine_solver::moves::{Context, mana_ability_answers, moves_with};
use mtg_engine_solver::play::{OrderTriggers, order_triggers_in, resolve_order, trigger_groups};
use serde_json::{Value, json};

const SEATS: [PlayerId; 2] = [PlayerId(0), PlayerId(1)];
/// What a way of playing on costs when the script has nothing for it.
const UNSAID: u32 = 2;

fn step_of(name: &str) -> usize {
    match name {
        "UNTAP" => 0,
        "UPKEEP" => 1,
        "DRAW" => 2,
        "PRECOMBAT_MAIN" => 3,
        "BEGIN_COMBAT" => 4,
        "DECLARE_ATTACKERS" => 5,
        "DECLARE_BLOCKERS" => 6,
        "FIRST_COMBAT_DAMAGE" => 7,
        "COMBAT_DAMAGE" => 8,
        "END_COMBAT" => 9,
        "POSTCOMBAT_MAIN" => 10,
        "END_TURN" => 11,
        _ => 12,
    }
}

fn step_number(s: Step) -> usize {
    mtg_engine_solver::play::step_index(s)
}

fn front(name: &str) -> &str {
    let front = name.split(" // ").next().unwrap_or(name);
    front.strip_suffix(" Token").unwrap_or(front)
}

/// Lowercase words, a card's own name and "this creature" both `~`.
fn words(text: &str, name: &str) -> Vec<String> {
    let mut t = text.replace("{this}", "~").to_lowercase();
    for (html, plain) in [("<i>", ""), ("</i>", ""), ("&mdash;", " "), ("<br>", " ")] {
        t = t.replace(html, plain);
    }
    if !name.is_empty() {
        t = t.replace(&name.to_lowercase(), "~");
        let short = name.split([',']).next().unwrap_or(name).to_lowercase();
        t = t.replace(&short, "~");
    }
    for k in [
        "creature",
        "artifact",
        "land",
        "enchantment",
        "permanent",
        "card",
        "planeswalker",
        "equipment",
        "aura",
        "vehicle",
        "token",
        "spell",
        "source",
    ] {
        t = t.replace(&format!("this {k}"), "~");
    }
    t.replace('—', " ")
        .replace('−', "-")
        .replace(" it ", " ~ ")
        .split(|c: char| c.is_whitespace() || c == ',' || c == ':' || c == '.' || c == '(')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// How much of `said` begins `text`, out of 100.
fn alike(said: &[String], text: &[String]) -> u32 {
    if said.is_empty() {
        return 0;
    }
    let mut same = 0;
    for (i, w) in said.iter().enumerate() {
        match text.get(i) {
            Some(t) if t == w => same += 100,
            Some(t) if i + 1 == said.len() && t.starts_with(w.as_str()) => same += 100,
            _ if text.iter().take(said.len() + 4).any(|t| t == w) => same += 60,
            _ => {}
        }
    }
    same / said.len() as u32
}

#[derive(Clone, Debug)]
struct Act {
    kind: String,
    turn: u32,
    step: usize,
    player: PlayerId,
    args: Vec<Value>,
}

struct Script {
    acts: Vec<Act>,
    attacks: Vec<Act>,
    blocks: Vec<Act>,
    checks: Vec<Vec<Value>>,
    stop: (u32, usize),
    /// `Name@alias`: what each alias names.
    aliases: BTreeMap<String, (ObjectId, String)>,
}

/// What was done on the way to a state, the last first.
struct Line {
    text: String,
    before: Option<Rc<Line>>,
}

/// The answers not yet used of a player.
#[derive(Clone, Default)]
struct Said {
    choices: Vec<String>,
    targets: Vec<String>,
    modes: Vec<String>,
}

/// A way of playing so far, and what comes next in it.
#[derive(Clone)]
struct Node {
    s: Rc<GameState>,
    next: Option<Rc<GameAction>>,
    done: Rc<BTreeSet<usize>>,
    said: [Rc<Said>; 2],
    /// Triggered abilities whose order was settled.
    ordered: Rc<BTreeSet<ObjectId>>,
    line: Option<Rc<Line>>,
    cost: u32,
    depth: u32,
}

impl Node {
    fn note(&mut self, text: String) {
        let before = self.line.take();
        self.line = Some(Rc::new(Line { text, before }));
    }

    fn line(&self) -> Vec<String> {
        let mut out = vec![];
        let mut at = self.line.as_deref();
        while let Some(l) = at {
            out.push(l.text.clone());
            at = l.before.as_deref();
        }
        out.reverse();
        out
    }
}

/// One thing an answer names.
enum Item {
    Object(ObjectId),
    Player(PlayerId),
    /// An option, its number, and whether it's the yes of a yes and a no.
    Label(String, usize, Option<bool>),
    Number(usize),
    Mode(usize),
}

fn shown_name(s: &GameState, id: ObjectId) -> String {
    let shown = s.characteristics_arc(id).map(|c| c.name.clone());
    let printed = || s.object(id).map(|o| o.card.name.clone());
    shown.or_else(printed).unwrap_or_default()
}

/// Whether `said` is the object's name, any part of it, or an alias of it.
fn names(script: &Script, s: &GameState, said: &str, id: ObjectId) -> bool {
    let mut said = said
        .trim_end_matches("[no copy]")
        .trim_end_matches("[only copy]");
    if let Some(alias) = said.strip_prefix('@') {
        let Some((object, name)) = script.aliases.get(alias) else {
            return false;
        };
        if *object == id {
            return true;
        }
        if s.object(*object).is_some() && s.battlefield.contains(object) {
            return false;
        }
        said = name;
    }
    let said = &bare(said.split('@').next().unwrap_or(said));
    let shown = bare(&shown_name(s, id));
    if shown == *said || front(&shown) == front(said) {
        return true;
    }
    if s.battlefield.contains(&id) {
        return shown.split(" // ").any(|n| n == said);
    }
    let printed = s.object(id).map(|o| bare(&o.card.name)).unwrap_or_default();
    printed.split(" // ").any(|n| n == said)
}

/// A name without its accents.
fn bare(name: &str) -> String {
    let plain = |c: char| match c {
        'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ñ' => 'n',
        'Û' => 'U',
        'Ü' => 'U',
        'É' => 'E',
        c => c,
    };
    name.chars().map(plain).collect()
}

fn is_player(said: &str, p: PlayerId) -> bool {
    let said = said.strip_prefix("targetPlayer=").unwrap_or(said);
    said == if p.0 == 0 { "PlayerA" } else { "PlayerB" }
}

const NOTHING: [&str; 4] = ["[target_skip]", "[choice_skip]", "[mode_skip]", "No"];

fn says(script: &Script, s: &GameState, t: &str, item: &Item) -> bool {
    match item {
        Item::Object(id) => names(script, s, t, *id),
        Item::Player(p) => is_player(t, *p),
        Item::Number(n) | Item::Mode(n) => t.strip_prefix("X=").unwrap_or(t).parse() == Ok(*n),
        Item::Label(label, _, yes) => {
            let (a, b) = (t.to_lowercase(), label.to_lowercase());
            match yes {
                Some(true) if t == "Yes" => return true,
                Some(false) if t == "No" => return true,
                _ => {}
            }
            a == b
                || (b.len() > 2 && a.starts_with(&b))
                || (a.len() > 2 && b.contains(&a))
                || (a.len() > 12 && alike(&words(t, ""), &words(label, "")) > 70)
        }
    }
}

/// Uses up what `said` says of `items`: how many of them, and how many
/// answers before those were passed over.
fn use_up(script: &Script, s: &GameState, said: &Said, items: &[Item]) -> (usize, u32, Said) {
    let mut left = said.clone();
    let (mut used, mut over) = (0, 0);
    for item in items {
        if let Item::Mode(n) | Item::Label(_, n, _) = item {
            let wanted = (n + 1).to_string();
            if let Some(i) = left.modes.iter().position(|t| *t == wanted) {
                left.modes.remove(i);
                used += 1;
                over += u32::from(i > 0);
                continue;
            }
        }
        let choice_first = matches!(item, Item::Label(..) | Item::Number(_));
        for k in 0..2 {
            let queue = match (k == 0) == choice_first {
                true => &mut left.choices,
                false => &mut left.targets,
            };
            if let Some(i) = queue.iter().position(|t| says(script, s, t, item)) {
                queue.remove(i);
                used += 1;
                over += u32::from(i > 0);
                break;
            }
        }
    }
    if items.is_empty() {
        for queue in [&mut left.targets, &mut left.choices] {
            if queue.first().is_some_and(|t| NOTHING.contains(&t.as_str())) {
                queue.remove(0);
                used += 1;
                break;
            }
        }
    }
    (used, over, left)
}

fn target_items(ts: &[Target]) -> Vec<Item> {
    ts.iter()
        .filter_map(|t| match t {
            Target::Object(o) => Some(Item::Object(*o)),
            Target::Player(p) => Some(Item::Player(*p)),
            Target::Unchosen => None,
        })
        .collect()
}

/// The objects a payment names besides mana.
fn cost_items(costs: &[action::AdditionalCost]) -> Vec<Item> {
    let yes = || Item::Label("Yes".into(), 99, Some(true));
    use action::AdditionalCost as A;
    let mut out = vec![];
    for c in costs {
        match c {
            A::Sacrifice(o)
            | A::Discard(o)
            | A::Reveal(o)
            | A::Behold(o)
            | A::Exile(o)
            | A::Return(o)
            | A::PutIntoGraveyard(o)
            | A::Unattach(o)
            | A::Blight(o)
            | A::Choose(o)
            | A::Harmonize(o)
            | A::Emerge(o)
            | A::Offering(o)
            | A::Casualty(o)
            | A::Splice(o) => out.push(Item::Object(*o)),
            A::Tap(v) | A::Convoke(v) | A::Delve(v) => {
                out.extend(v.iter().map(|o| Item::Object(*o)))
            }
            A::Kicker { times } | A::Repeatable { times, .. } | A::Replicate { times, .. } => {
                (0..*times).for_each(|_| out.push(yes()))
            }
            A::KickerAt(_) | A::Offspring(_) | A::Gift(_) | A::Conspire(_) => out.push(yes()),
            _ => {}
        }
    }
    out
}

/// What an answer to the pending decision names.
fn items(asked: Option<&Asked>, a: &GameAction) -> Vec<Item> {
    match a {
        GameAction::ChooseTargets { targets, .. } => target_items(targets),
        GameAction::ChooseObjects { objects, .. } => {
            objects.iter().map(|o| Item::Object(*o)).collect()
        }
        GameAction::ChooseName { name, .. } => vec![Item::Label(name.clone(), 99, None)],
        GameAction::ChooseOption { option, .. } => match asked {
            Some(Asked::Option {
                options,
                labels,
                shows,
            }) => match shows.get(*option) {
                Some(queries::Shown::Object(id)) => vec![Item::Object(*id)],
                Some(queries::Shown::Player(p)) => vec![Item::Player(*p)],
                _ => {
                    let label = labels.get(*option).cloned().unwrap_or_default();
                    let yes = (options.len() == 2 && *option < 2).then_some(*option == 1);
                    vec![Item::Label(label, *option, yes)]
                }
            },
            Some(Asked::Several { labels }) => labels
                .iter()
                .enumerate()
                .filter(|(i, _)| option >> i & 1 == 1)
                .map(|(i, l)| Item::Label(l.clone(), i, None))
                .collect(),
            Some(Asked::Number { .. }) => vec![Item::Number(*option)],
            _ => vec![Item::Label("No".into(), 99, Some(false))],
        },
        GameAction::PayCost { payment, .. } => match payment {
            None => vec![Item::Label("No".into(), 99, Some(false))],
            Some(p) => {
                let mut v = vec![Item::Label("Yes".into(), 99, Some(true))];
                v.extend(cost_items(&p.additional));

                v
            }
        },
        GameAction::CastSpell { card, .. } => {
            let mut v: Vec<Item> = card.object().map(Item::Object).into_iter().collect();
            v.extend(way_items(a));
            v
        }
        GameAction::PlayLand { card, .. } => card.object().map(Item::Object).into_iter().collect(),
        _ => vec![],
    }
}

/// What a cast or an activation chooses besides its card: modes, X, targets,
/// costs.
fn way_items(a: &GameAction) -> Vec<Item> {
    let mut v = vec![];
    match a {
        GameAction::CastSpell {
            targets,
            x,
            payment,
            mode,
            modes,
            ..
        } => {
            v.extend(mode.iter().chain(modes).map(|m| Item::Mode(*m)));
            if *x > 0 {
                v.push(Item::Number(*x as usize));
            }
            v.extend(target_items(targets));
            v.extend(cost_items(&payment.additional));
        }
        GameAction::ActivateAbility {
            targets,
            x,
            payment,
            mode,
            mana_choice,
            ..
        } => {
            v.extend(mode.iter().map(|m| Item::Mode(*m)));
            if *x > 0 {
                v.push(Item::Number(*x as usize));
            }
            v.extend(target_items(targets));
            v.extend(cost_items(&payment.additional));
            if let Some(m) = mana_choice {
                v.push(Item::Label(format!("{m:?}"), 99, None));
            }
        }
        _ => {}
    }
    v
}

/// What a move of a player's is called, and its source's name: `Cast` and
/// the card's name for a spell, with the words of how it's cast.
fn called(s: &GameState, p: PlayerId, a: &GameAction) -> (Vec<String>, String, Option<ObjectId>) {
    match a {
        GameAction::CastSpell {
            card,
            payment,
            back_face,
            adventure,
            half,
            fused,
            ..
        } => {
            let id = card.object();
            let name = id.and_then(|id| s.object(id)).map(|o| o.card.name.clone());
            let name = name.unwrap_or_default();
            // The other face, the Adventure or the like has its own name.
            let card = id.and_then(|id| s.object(id)).map(|o| o.card.clone());
            let other = card.and_then(|c| {
                let inset = c.inset_spell.as_ref().map(|i| i.name.clone());
                inset.or(c.double_faced.as_ref().map(|d| d.other_face.name.clone()))
            });
            let mut parts: Vec<&str> = name.split(" // ").collect();
            if let (1, Some(other)) = (parts.len(), &other) {
                parts.push(other);
            }
            use action::AlternativeCost as W;
            let turned = matches!(
                payment.alternative,
                Some(W::Disturb | W::MoreThanMeetsTheEye)
            );
            let second = *back_face || *adventure || turned || *half == Some(SplitHalf::Right);
            let part = match second {
                true => parts.get(1).copied().unwrap_or("").to_string(),
                false if *fused => format!("fused {name}"),
                false => parts[0].to_string(),
            };
            let how = payment
                .alternative
                .map(|a| format!("{a:?}"))
                .unwrap_or_default();
            (vec![format!("Cast {part}"), how], name, id)
        }
        GameAction::PlayLand {
            card, back_face, ..
        } => {
            let id = card.object();
            let card = id.and_then(|id| s.object(id)).map(|o| o.card.clone());
            let other = card.as_ref().and_then(|c| c.double_faced.as_ref());
            let name = match other.filter(|_| *back_face) {
                Some(other) => other.other_face.name.clone(),
                None => card.map(|c| c.name.clone()).unwrap_or_default(),
            };
            let name = name
                .split(" // ")
                .nth(usize::from(*back_face))
                .unwrap_or(&name);
            (vec![format!("Play {name}")], name.to_string(), id)
        }
        GameAction::Unlock { door, .. } => {
            let half = format!("{door:?}").to_lowercase();
            (vec![format!("unlock the {half} half")], String::new(), None)
        }
        GameAction::ActivateAbility {
            source, ability, ..
        } => {
            let name = shown_name(s, *source);
            let of = queries::abilities_for(s, *source, p, None);
            let info = of.into_iter().find(|i| i.index == *ability);
            let texts =
                info.map(|i| vec![i.label.clone(), i.text.unwrap_or_default(), i.description]);
            (texts.unwrap_or_default(), name, Some(*source))
        }
        GameAction::TurnFaceUp { permanent, .. } => {
            let text = "Turn this face-down permanent face up".to_string();
            (vec![text], shown_name(s, *permanent), Some(*permanent))
        }
        other => {
            let said = describe(s, other).unwrap_or_default();
            let said = said
                .split_once(": ")
                .map(|x| x.1.to_string())
                .unwrap_or(said);
            (vec![said], String::new(), None)
        }
    }
}

/// How far `a` is from what the script calls `said` (0: it is that).
fn far(script: &Script, s: &GameState, p: PlayerId, said: &str, a: &GameAction) -> Option<u32> {
    if matches!(a, GameAction::PassPriority { .. }) {
        return None;
    }
    let (texts, name, source) = called(s, p, a);
    if let Some(spell) = said.strip_prefix("Cast ") {
        if !matches!(a, GameAction::CastSpell { .. }) {
            return None;
        }
        let split = [" using ", " with "].iter().find_map(|w| {
            let (card, how) = spell.split_once(w)?;
            registry::card_named(spell)
                .is_none()
                .then_some((card, Some(how)))
        });
        let (card, how) = split.unwrap_or((spell, None));
        let part = texts[0].strip_prefix("Cast ").unwrap_or("");
        let right = match card.starts_with('@') {
            true => source.is_some_and(|id| names(script, s, card, id)),
            false => {
                part == card
                    || part == format!("fused {card}")
                    || (name.contains(" // ") && name == card)
                    || (card.len() > 3 && part.starts_with(card))
            }
        };
        if !right {
            return None;
        }
        let way = texts[1].to_lowercase();
        return Some(match how {
            None => 2 * u32::from(!way.is_empty() && !way.contains("without")),
            Some(how) => {
                let first = how.to_lowercase().replace(['-', ' '], "");
                let word = how.split(' ').next().unwrap_or("").to_lowercase();
                match way.contains(&first)
                    || way.contains(&word)
                    || first.contains(&way) && !way.is_empty()
                {
                    true => 0,
                    false => 5,
                }
            }
        });
    }
    if let Some(land) = said.strip_prefix("Play ") {
        let play = matches!(a, GameAction::PlayLand { .. });
        let right = play
            && match land.starts_with('@') {
                true => source.is_some_and(|id| names(script, s, land, id)),
                false => name == land,
            };
        return right.then_some(0);
    }
    if let GameAction::Unlock { .. } = a {
        return said.to_lowercase().contains(&texts[0]).then_some(0);
    }
    if !matches!(
        a,
        GameAction::CastSpell { .. } | GameAction::ActivateAbility { .. }
    ) && let Some(word) = texts[0].split(' ').next()
        && said.to_lowercase().starts_with(&word.to_lowercase())
    {
        return Some(0);
    }
    let mut said = said;
    if said.starts_with('@') {
        let (alias, rest) = said.split_once(' ')?;
        if !source.is_some_and(|id| names(script, s, alias, id)) {
            return None;
        }
        said = rest;
    }
    let turns = said.contains("face up") || said.contains(": Turn");
    if turns || matches!(a, GameAction::TurnFaceUp { .. }) {
        let both = turns && matches!(a, GameAction::TurnFaceUp { .. });
        return both.then_some(0);
    }
    if let GameAction::CastSpell { payment, .. } = a {
        // An ability of the card in a graveyard, a hand or exile that lets it
        // be cast is named by the ability ("Flashback {2}").
        let word = said.split(' ').next()?.to_lowercase();
        let way = format!("{:?}", payment.alternative?).to_lowercase();
        return way.contains(&word.replace('-', "")).then_some(0);
    }
    let want = words(said, &name);
    let best = texts.iter().map(|t| alike(&want, &words(t, &name))).max()?;
    (best >= 55).then_some((100 - best) / 12)
}

/// An action with each object it names as it looks.
fn looks(s: &GameState, a: &GameAction) -> String {
    let look = |id: ObjectId| match s.object(id) {
        Some(o) => format!(
            "{} {:?} {:?} {} {} {:?} {:?} {:?} {}",
            shown_name(s, id),
            o.zone,
            s.permanents_controlled_by(SEATS[0]).contains(&id),
            o.tapped,
            o.damage,
            o.counters,
            o.attached_to,
            s.power(id),
            o.summoning_sick,
        ),
        None => format!("#{}", id.0),
    };
    let mut out = describe(s, a).unwrap_or_default();
    let mut v = vec![];
    match a {
        GameAction::CastSpell {
            card,
            permanent_type,
            ..
        } => {
            v.extend(card.object());
            out.push_str(&format!("{permanent_type:?}"));
            out.push_str(&format!("{:?}", called(s, a.player(), a).0));
        }
        GameAction::ActivateAbility { source, .. } => v.push(*source),
        GameAction::DeclareAttackers { attackers, .. } => {
            v.extend(attackers.iter().map(|a| a.attacker))
        }
        GameAction::DeclareBlockers { blockers, .. } => {
            v.extend(blockers.iter().flat_map(|b| [b.blocker, b.attacker]))
        }
        GameAction::ChooseObjects { objects, .. } => v.extend(objects),
        GameAction::ChooseTargets { targets, .. } => {
            v.extend(targets.iter().filter_map(|t| match t {
                Target::Object(o) => Some(*o),
                _ => None,
            }))
        }
        _ => {}
    }
    for item in way_items(a) {
        if let Item::Object(o) = item {
            v.push(o);
        }
    }
    v.into_iter().for_each(|id| {
        out.push('|');
        out.push_str(&look(id));
    });
    out
}

// ----- what must hold ---------------------------------------------------------

fn seat(v: &Value) -> Option<PlayerId> {
    match v["player"].as_str()? {
        "A" => Some(SEATS[0]),
        _ => Some(SEATS[1]),
    }
}

/// A name in the script; a face-down object's is empty.
fn name_in(v: &Value) -> Option<String> {
    if v["empty"].is_string() {
        return Some(String::new());
    }
    v.as_str().map(str::to_string)
}

fn plain(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_lowercase()
}

fn counter_is(k: &CounterKind, said: &str) -> bool {
    match (k, said) {
        (CounterKind::PlusOnePlusOne, "P1P1" | "+1/+1") => true,
        (CounterKind::MinusOneMinusOne, "M1M1" | "-1/-1") => true,
        _ => plain(k.key()) == plain(said),
    }
}

fn keyword_of(ability: &str) -> Option<Keyword> {
    let word = ability.strip_suffix("Ability")?;
    serde_json::from_value(json!(word)).ok()
}

struct Table<'a> {
    script: &'a Script,
    s: &'a GameState,
}

impl Table<'_> {
    fn permanents(&self, p: Option<PlayerId>, name: Option<&str>) -> Vec<ObjectId> {
        let mine = |id: &&ObjectId| {
            p.is_none_or(|p| self.s.permanents_controlled_by(p).contains(id))
                && self.s.object(**id).is_some_and(|o| o.phased_out.is_none())
                && name.is_none_or(|n| match n {
                    "" => shown_name(self.s, **id).is_empty(),
                    n => self.named(n, **id),
                })
        };
        self.s.battlefield.iter().filter(mine).copied().collect()
    }

    /// Named so now (a permanent's name as it is, a card's in any part).
    fn named(&self, said: &str, id: ObjectId) -> bool {
        names(self.script, self.s, said, id)
    }

    fn count(&self, of: &[ObjectId], name: Option<&str>) -> i64 {
        of.iter()
            .filter(|id| name.is_none_or(|n| self.named(n, **id)))
            .count() as i64
    }

    /// Whether check `c` (its name, and what it's about from `args` on) holds;
    /// `None` if it can't be told here.
    fn holds(
        &self,
        kind: &str,
        args: &[Value],
        moves: &mut dyn FnMut(PlayerId) -> Vec<GameAction>,
    ) -> Option<Result<(), String>> {
        let s = self.s;
        let checked = kind.starts_with("check");
        let kind = kind
            .trim_start_matches("assert")
            .trim_start_matches("check");
        let p = args.first().and_then(seat);
        let rest = if p.is_some() { &args[1..] } else { args };
        let name = rest.first().and_then(name_in);
        let n = name.as_deref();
        let last = args.last()?;
        let same = |is: i64| -> Option<Result<(), String>> {
            let want = last.as_i64()?;
            Some(if is == want {
                Ok(())
            } else {
                Err(format!("is {is}"))
            })
        };
        let truth = |is: bool, want: bool| {
            Some(if is == want {
                Ok(())
            } else {
                Err(format!("is {is}"))
            })
        };
        let first = || -> Result<ObjectId, String> {
            let own = self.permanents(p, n);
            own.first().copied().ok_or("no such permanent".to_string())
        };
        macro_rules! found {
            () => {
                match first() {
                    Ok(id) => id,
                    Err(e) => return Some(Err(e)),
                }
            };
        }
        match kind {
            "Life" => same(s.player(p?).life as i64),
            "PermanentCount" | "TokenCount" => {
                // `checkPermanentCount(player, whose, name, count)`.
                if let Some(whose) = rest.first().and_then(seat) {
                    let name = rest.get(1).and_then(name_in);
                    return same(self.permanents(Some(whose), name.as_deref()).len() as i64);
                }
                let mut own = self.permanents(p, n);
                if kind == "TokenCount" {
                    own.retain(|id| s.object(*id).is_some_and(|o| o.card.is_token));
                }
                same(own.len() as i64)
            }
            "HandCount" | "HandCardCount" => same(self.count(&s.player(p?).hand, n)),
            "GraveyardCount" => same(self.count(&s.player(p?).graveyard, n)),
            "LibraryCount" => same(self.count(&s.player(p?).library, n)),
            "ExileCount" => {
                // `checkExileCount` counts both players' cards.
                let of = |id: &ObjectId| {
                    s.object(*id)
                        .is_some_and(|o| checked || p.is_none_or(|p| o.owner == p))
                };
                let own: Vec<ObjectId> = s.exile.iter().copied().filter(of).collect();
                same(self.count(&own, n))
            }
            "PowerToughness" | "PT" => {
                let own = self.permanents(p, n);
                let (w, t) = (rest.get(1)?.as_i64()?, rest.get(2)?.as_i64()?);
                let is: Vec<(i64, i64)> = own
                    .iter()
                    .map(|id| {
                        (
                            s.power(*id).unwrap_or(0) as i64,
                            s.toughness(*id).unwrap_or(0) as i64,
                        )
                    })
                    .collect();
                Some(match is.contains(&(w, t)) {
                    true => Ok(()),
                    false => Err(format!("are {is:?}")),
                })
            }
            "CounterCount" | "PermanentCounters" => {
                // Of a player, or of the first permanent with that name.
                if p.is_some() && rest.len() == 2 {
                    let said = rest[0]["name"].as_str()?;
                    let is = s
                        .player(p?)
                        .counters
                        .iter()
                        .filter(|(k, _)| plain(k.key()).starts_with(&plain(said)));
                    return same(is.map(|(_, n)| *n as i64).sum());
                }
                let said = rest.get(1)?;
                let said = said["name"].as_str().or(said.as_str())?;
                let of = |id: &ObjectId| {
                    let all = &s.object(*id).expect("a permanent").counters;
                    all.iter()
                        .filter(|(k, _)| counter_is(k, said))
                        .map(|(_, n)| *n as i64)
                        .sum::<i64>()
                };
                let is: Vec<i64> = self.permanents(p, n).iter().map(of).collect();
                if is.is_empty() {
                    return Some(Err("no such permanent".into()));
                }
                match is.contains(&last.as_i64()?) {
                    true => Some(Ok(())),
                    false => Some(Err(format!("are {is:?}"))),
                }
            }
            "Tapped" => {
                let want = last.as_bool()?;
                let own = self.permanents(p, n);
                if own.is_empty() {
                    return Some(Err("no such permanent".into()));
                }
                truth(
                    own.iter().all(|id| s.object(*id).unwrap().tapped == want),
                    true,
                )
            }
            "TappedCount" | "PermanentTapped" => {
                let (name, tapped) = match rest.first().and_then(seat) {
                    Some(_) => (rest.get(1).and_then(name_in), rest.get(2)?.as_bool()?),
                    None => (name.clone(), rest.get(1)?.as_bool()?),
                };
                let whose = rest.first().and_then(seat).or(p);
                let own = self.permanents(whose, name.as_deref());
                same(
                    own.iter()
                        .filter(|id| s.object(**id).unwrap().tapped == tapped)
                        .count() as i64,
                )
            }
            "Type" | "NotType" => {
                let id = found!();
                let c = s.characteristics_arc(id)?;
                let t: CardType =
                    serde_json::from_value(json!(title(rest.get(1)?["name"].as_str()?))).ok()?;
                let has = c.has_type(t);
                if let Some(sub) = rest.get(2).and_then(|x| x["name"].as_str()) {
                    return truth(has && self.has_subtype(id, sub), true);
                }
                truth(has, kind == "Type" && last.as_bool().unwrap_or(true))
            }
            "Subtype" | "NotSubtype" | "SubType" => {
                let id = found!();
                let has = self.has_subtype(id, rest.get(1)?["name"].as_str()?);
                truth(has, kind != "NotSubtype" && last.as_bool().unwrap_or(true))
            }
            "Ability" => {
                let k = keyword_of(rest.get(1)?["ability"].as_str()?)?;
                let want = rest.get(2)?.as_bool()?;
                let own = self.permanents(p, n);
                if own.is_empty() {
                    return Some(Err("no such permanent".into()));
                }
                // Any of them has it, or none does.
                truth(own.iter().any(|id| s.has_keyword(*id, k)), want)
            }
            "Color" => {
                let id = found!();
                let c = s.characteristics_arc(id)?;
                let said = rest.get(1)?;
                let letters = match said["name"].as_str() {
                    Some("WHITE") => "W",
                    Some("BLUE") => "U",
                    Some("BLACK") => "B",
                    Some("RED") => "R",
                    Some("GREEN") => "G",
                    Some(_) => return None,
                    None => said.as_str()?,
                };
                let of = |l: char| match l {
                    'W' => Some(Color::White),
                    'U' => Some(Color::Blue),
                    'B' => Some(Color::Black),
                    'R' => Some(Color::Red),
                    'G' => Some(Color::Green),
                    _ => None,
                };
                let all: Option<Vec<Color>> = letters.chars().map(of).collect();
                truth(all?.iter().all(|k| c.colors.contains(k)), last.as_bool()?)
            }
            "Attacking" => truth(s.object(found!())?.is_attacking(), last.as_bool()?),
            "AttachedTo" => {
                let to = name_in(rest.get(1)?)?;
                // `p` controls what it's attached to.
                let hosts = self.permanents(p, Some(&to));
                let on = self.permanents(None, n).iter().any(|id| {
                    let to = s.object(*id).and_then(|o| o.attached_to);
                    to.is_some_and(|x| hosts.contains(&x))
                });
                truth(on, last.as_bool()?)
            }
            "WonTheGame" => truth(self.winner() == Some(p), true),
            "LostTheGame" => truth(self.winner().is_some_and(|w| w != p), true),
            "HasNotWonTheGame" => truth(self.winner() == Some(p), false),
            "HasNotLostTheGame" => truth(self.winner().is_some_and(|w| w != p), false),
            "PlayerInGame" => {
                let whose = rest.first().and_then(seat)?;
                truth(
                    self.winner().is_none_or(|w| w == Some(whose)),
                    last.as_bool()?,
                )
            }
            "StackSize" => same(s.stack.len() as i64),
            "DamageReceived" | "Damage" => {
                let is: Vec<i64> = self
                    .permanents(p, n)
                    .iter()
                    .map(|id| s.object(*id).unwrap().damage as i64)
                    .collect();
                match is.is_empty() || is.contains(&last.as_i64()?) {
                    true => Some(Ok(())),
                    false => Some(Err(format!("are {is:?}"))),
                }
            }
            "PlayableAbility" => {
                let want = last.as_bool()?;
                let p = p?;
                if n == Some("Morph") {
                    return None;
                }
                let mut all = moves(p);
                let mut gaps = Gaps::default();
                let own = s.permanents_controlled_by(p);
                all.extend(mana_ability_answers(s, p, &own, &mut gaps));
                let legal = |a: &&GameAction| {
                    mtg_engine_solver::play::apply(s, (*a).clone(), &ApplyFlags::NONE).is_ok()
                };
                let is = all
                    .iter()
                    .filter(|a| far(self.script, s, p, n.unwrap_or(""), a).is_some())
                    .filter(legal)
                    .filter_map(|a| far(self.script, s, p, n?, a))
                    .min();
                truth(is.is_some_and(|d| d == 0 || want), want)
            }
            "ManaPool" => {
                let pool = &s.player(p?).mana_pool;
                let kind = match rest.first()?["name"].as_str().or(rest.first()?.as_str())? {
                    "WHITE" | "W" => ManaType::White,
                    "BLUE" | "U" => ManaType::Blue,
                    "BLACK" | "B" => ManaType::Black,
                    "RED" | "R" => ManaType::Red,
                    "GREEN" | "G" => ManaType::Green,
                    "COLORLESS" | "C" => ManaType::Colorless,
                    _ => return None,
                };
                same(pool.get(kind) as i64)
            }
            "BasePowerToughness" => None,
            "Monarch" => truth(s.monarch == rest.first().and_then(seat), true),
            _ => None,
        }
    }

    fn has_subtype(&self, id: ObjectId, said: &str) -> bool {
        let c = self.s.characteristics_arc(id).expect("a permanent");
        c.subtypes.iter().any(|t| plain(t) == plain(said))
            || (c.all_creature_types
                && mtg_engine::subtypes::CREATURE_TYPES
                    .iter()
                    .any(|t| plain(t) == plain(said)))
    }

    fn winner(&self) -> Option<Option<PlayerId>> {
        match &self.s.status {
            GameStatus::Finished { winner } => Some(*winner),
            _ => None,
        }
    }
}

/// `CREATURE` as `Creature`.
fn title(word: &str) -> String {
    let (a, b) = word.split_at(1);
    a.to_string() + &b.to_lowercase()
}

// ----- playing ----------------------------------------------------------------

struct Player<'a> {
    script: &'a Script,
    /// Whether every way to pay mana is tried.
    all_payments: bool,
    heap: BinaryHeap<(Reverse<u32>, u32, Reverse<usize>)>,
    nodes: Vec<Option<Node>>,
    /// The way that came closest: how many checks failed, which, its line.
    best: Option<(usize, Vec<String>, Vec<String>)>,
    /// Why ways ended before their end, the cheapest first found.
    dead: Vec<(usize, u32, String, Vec<String>)>,
    unknown: BTreeSet<String>,
}

impl Player<'_> {
    fn push(&mut self, n: Node) {
        self.heap
            .push((Reverse(n.cost), n.depth, Reverse(self.nodes.len())));
        self.nodes.push(Some(n));
    }

    fn dies(&mut self, n: &Node, why: String) {
        if self.dead.len() < 200 {
            self.dead.push((n.done.len(), n.cost, why, n.line()));
        }
    }

    fn moves_of(&self, s: &GameState, p: PlayerId) -> Vec<GameAction> {
        let mut gaps = Gaps::default();
        let mut ctx = Context::of(s);
        ctx.you = p;
        ctx.one_payment = !self.all_payments;
        moves_with(s, &ctx, &mut gaps, false)
            .into_iter()
            .map(|m| m.action)
            .collect()
    }

    /// One way after another, the most as said first, until one holds.
    fn play(&mut self, start: Node, most: usize, until: Instant) -> usize {
        self.push(start);
        let mut n = 0;
        while let Some((_, _, Reverse(i))) = self.heap.pop() {
            n += 1;
            if n > most || Instant::now() > until {
                break;
            }
            let node = self.nodes[i].take().expect("each once");
            if self.follow(node, until) {
                return n;
            }
        }
        n
    }

    /// Plays `n` on until there's something to choose; true if it holds at
    /// the end.
    fn follow(&mut self, mut n: Node, until: Instant) -> bool {
        loop {
            if let Some(a) = n.next.take() {
                let s = mtg_engine_solver::play::apply(&n.s, (*a).clone(), &ApplyFlags::NONE);
                match s {
                    Ok(s) => {
                        self.other_orders(&n, &a, &s);
                        n.s = Rc::new(s);
                    }
                    Err(e) => {
                        self.dies(&n, format!("refused: {e}"));
                        return false;
                    }
                }
            }
            n.depth += 1;
            if n.depth > 4000 || Instant::now() > until {
                self.dies(&n, "too long".into());
                return false;
            }
            let s = n.s.clone();
            let (turn, step) = (s.turn.number, step_number(s.turn.step));
            let over = s.is_finished() || (turn, step) > self.script.stop;
            if over {
                return self.end(&n);
            }
            if s.pending.is_some() {
                let mut next = self.answers(&n);
                match next.len() {
                    0 => {
                        self.dies(&n, "no answer".into());
                        return false;
                    }
                    1 => {
                        n = next.remove(0);
                        continue;
                    }
                    _ => {
                        next.into_iter().for_each(|x| self.push(x));
                        return false;
                    }
                }
            }
            let Some(p) = s.priority else {
                self.dies(&n, "nobody has priority".into());
                return false;
            };
            // Abilities that triggered together go on the stack in any order.
            let mut new_group = None;
            for q in SEATS {
                for g in trigger_groups(&s, q) {
                    let order = resolve_order(&s, &g);
                    if !order.iter().any(|id| n.ordered.contains(id)) {
                        new_group = Some((q, order));
                    }
                }
            }
            if let Some((q, order)) = new_group {
                let mut done = (*n.ordered).clone();
                done.extend(order.iter().copied());
                n.ordered = Rc::new(done);
                for (i, other) in permutations_capped(&order, 24).into_iter().enumerate() {
                    let o = OrderTriggers {
                        player: q,
                        order: other.clone(),
                    };
                    let Ok(next) = order_triggers_in(&s, &o) else {
                        continue;
                    };
                    let mut m = n.clone();
                    m.s = Rc::new(next);
                    if other != order {
                        m.cost += 1;
                        m.note(format!("order triggers another way ({i})"));
                    }
                    self.push(m);
                }
                return false;
            }
            match self.act(&mut n, p) {
                Next::Same => continue,
                Next::Dead(why) => {
                    self.dies(&n, why);
                    return false;
                }
                Next::Ways(ways) => {
                    ways.into_iter().for_each(|x| self.push(x));
                    return false;
                }
                Next::Pass => {
                    let left = |a: &Act| (a.turn, a.step) == (turn, step);
                    let more = self
                        .script
                        .acts
                        .iter()
                        .enumerate()
                        .any(|(i, a)| left(a) && !n.done.contains(&i));
                    if (turn, step) == self.script.stop && s.stack.is_empty() && !more {
                        return self.end(&n);
                    }
                    n.next = Some(Rc::new(GameAction::pass(p)));
                }
            }
        }
    }

    /// Rule 616.1e: the ways `a` goes with its replacement effects in
    /// another order, one more choice of it at a time.
    fn other_orders(&mut self, n: &Node, a: &GameAction, after: &GameState) {
        let chosen = match a {
            GameAction::WithReplacementOrder {
                replacement_order, ..
            } => replacement_order.clone(),
            _ => vec![],
        };
        let from = chosen.last().map_or(0, |o| o.choice + 1);
        for c in after.replacement_choices.iter().filter(|c| c.index >= from) {
            let all: Vec<usize> = (0..c.effects.len()).collect();
            let said = |i: usize| {
                let own = &n.said[c.player.0 as usize].choices;
                let source = c.effects[i].source;
                let said = |t: &String| {
                    let name = t.split('*').next().unwrap_or(t);
                    source.is_some_and(|id| names(self.script, &n.s, name, id))
                };
                own.iter().take(3).any(said)
            };
            let mut more = vec![];
            for order in permutations_capped(&all, 24) {
                if order == c.order {
                    continue;
                }
                let mut m = n.clone();
                m.cost += if said(order[0]) { 1 } else { 2 };
                m.note(format!("replacement effects in the order {order:?}"));
                let mut orders = chosen.clone();
                orders.push(ReplacementOrder {
                    choice: c.index,
                    order,
                });
                m.next = Some(Rc::new(a.clone().replacement_order(orders)));
                more.push(m);
            }
            more.into_iter().for_each(|m| self.push(m));
        }
    }

    /// What `p`, with priority, does next.
    fn act(&mut self, n: &mut Node, p: PlayerId) -> Next {
        let s = n.s.clone();
        let (turn, step) = (s.turn.number, step_number(s.turn.step));
        let script = self.script;
        let finish = |n: &mut Node, i: usize| {
            let mut done = (*n.done).clone();
            done.insert(i);
            n.done = Rc::new(done);
        };
        for (i, a) in script.acts.iter().enumerate() {
            if a.player != p || (a.turn, a.step) != (turn, step) || n.done.contains(&i) {
                continue;
            }
            match a.kind.as_str() {
                "wait" | "waitOne" => {
                    if s.stack.is_empty() {
                        finish(n, i);
                        continue;
                    }
                    if a.kind == "waitOne" {
                        finish(n, i);
                    }
                    return Next::Pass;
                }
                "addCounters" => {
                    let table = Table { script, s: &s };
                    let Some(id) = name_in(&a.args[0])
                        .and_then(|c| table.permanents(None, Some(&c)).first().copied())
                    else {
                        return Next::Dead("no permanent to put counters on".into());
                    };
                    let kind = match a.args[1]["name"].as_str().unwrap_or("") {
                        "P1P1" => CounterKind::PlusOnePlusOne,
                        "M1M1" => CounterKind::MinusOneMinusOne,
                        "LOYALTY" => CounterKind::Loyalty,
                        k => CounterKind::Named(k.to_lowercase().replace('_', " ")),
                    };
                    let mut next = (*s).clone();
                    let had = next.object_mut(id).expect("a permanent");
                    *had.counters.entry(kind).or_insert(0) +=
                        a.args[2].as_u64().unwrap_or(1) as u32;
                    n.s = Rc::new(next);
                    finish(n, i);
                    return Next::Same;
                }
                "concede" => {
                    finish(n, i);
                    n.next = Some(Rc::new(GameAction::Concede { player: p }));
                    return Next::Same;
                }
                k if k.starts_with("check") => {
                    finish(n, i);
                    let table = Table { script, s: &s };
                    let mut args = a.args.clone();
                    args.insert(0, json!({ "player": if p.0 == 0 { "A" } else { "B" } }));
                    match table.holds(k, &args, &mut |p| self.moves_of(&s, p)) {
                        None => {
                            self.unknown.insert(k.to_string());
                        }
                        Some(Ok(())) => {}
                        Some(Err(e)) => return Next::Dead(format!("{k} {}: {e}", json!(a.args))),
                    }
                    return Next::Same;
                }
                _ => {}
            }
            if !self.may_now(&s, a, p) {
                return Next::Pass;
            }
            let ways = self.ways(n, i, a, p);
            if ways.is_empty() {
                if n.said[p.0 as usize]
                    .choices
                    .first()
                    .is_some_and(|c| c == "[skip_failed_command]")
                {
                    let mut said = (*n.said[p.0 as usize]).clone();
                    said.choices.remove(0);
                    n.said[p.0 as usize] = Rc::new(said);
                    finish(n, i);
                    return Next::Same;
                }
                if a.kind == "activateManaAbility" {
                    finish(n, i);
                    return Next::Same;
                }
                return Next::Dead(format!("can't {} {}", a.kind, json!(a.args)));
            }
            return Next::Ways(ways);
        }
        Next::Pass
    }

    /// Whether what an act waits for (`spellOnStack=...`) is so.
    fn may_now(&self, s: &GameState, a: &Act, p: PlayerId) -> bool {
        // A face-down spell is meant by the name of its card.
        let spell = |name: &str| {
            let cards = s.stack.iter().filter_map(|e| match e.source {
                mtg_engine::stack::StackSource::Spell(id) => s.object(id),
                _ => None,
            });
            cards
                .into_iter()
                .any(|o| o.card.name.split(" // ").any(|n| n == name))
        };
        let on_stack = |name: &str, copy: bool| {
            if !copy && spell(name) {
                return true;
            }
            queries::stack_view(s, None).iter().any(|i| {
                let text = i.text.clone().unwrap_or_default();
                let source = i.source_name.clone().unwrap_or_default();
                (i.label.contains(name)
                    || text.replace(['\u{2212}'], "-").contains(name)
                    || source == name
                    || alike(&words(name, &source), &words(&text, &source)) > 80)
                    && (!copy || i.copy)
            })
        };
        let Some(when) = a.args.get(2).filter(|w| w.is_array()) else {
            return true;
        };
        let name = when[1].as_str().unwrap_or("");
        let name = name.strip_prefix("stack ability (").unwrap_or(name);
        let name = name.strip_prefix("Cast ").unwrap_or(name);
        match when[0].as_str().unwrap_or("") {
            "on" => on_stack(name, false),
            "copy" => on_stack(name, true),
            "top" => {
                let top = queries::stack_view(s, None).into_iter().last();
                let said = words(name, "");
                top.is_some_and(|i| {
                    let text = i.text.clone().unwrap_or_default();
                    let source = i.source_name.clone().unwrap_or_default();
                    text.contains(name)
                        || i.label.contains(name)
                        || source == name
                        || alike(&said, &words(&text, &source)) > 80
                })
            }
            "not" => !on_stack(name, false),
            "mana" => s.player(p).mana_pool.total() as u64 >= when[1].as_u64().unwrap_or(0),
            _ => true,
        }
    }

    /// The ways to do act `i`.
    fn ways(&mut self, n: &Node, i: usize, a: &Act, p: PlayerId) -> Vec<Node> {
        let s = &*n.s;
        let what = a.args[0].as_str().unwrap_or("");
        let mut actions = match a.kind.as_str() {
            "activateManaAbility" => vec![],
            _ => self.moves_of(s, p),
        };
        if a.kind.starts_with("activate") {
            let mut gaps = Gaps::default();
            let mut from: Vec<ObjectId> = s.permanents_controlled_by(p);
            from.extend(s.player(p).hand.iter().chain(&s.player(p).graveyard));
            actions.extend(mana_ability_answers(s, p, &from, &mut gaps));
        }
        let said = match a.kind.as_str() {
            "castSpell" => format!("Cast {what}"),
            "playLand" => format!("Play {what}"),
            _ => what.to_string(),
        };
        let mut found: Vec<(u32, GameAction, Rc<Said>)> = vec![];
        let own = &n.said[p.0 as usize];
        let aimed: Option<Vec<String>> = a.args.get(1).and_then(|t| t.as_array()).map(|t| {
            t.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        });
        for action in actions {
            let far = match (a.kind.as_str(), &action) {
                ("playLand", GameAction::PlayLand { .. }) => far(self.script, s, p, &said, &action),
                ("playLand", _) => None,
                ("castSpell", GameAction::CastSpell { .. }) => {
                    far(self.script, s, p, &said, &action)
                }
                ("castSpell", _) => None,
                _ => far(self.script, s, p, &said, &action),
            };
            let Some(far) = far else { continue };
            // The targets it's said with, then what's left of the answers.
            let mut with = (**own).clone();
            if let Some(aimed) = &aimed {
                let mut all = vec![];
                for t in aimed {
                    match t.strip_prefix("mode=").and_then(|m| m.split_at_checked(1)) {
                        Some((m, t)) => {
                            if !with.modes.contains(&m.to_string()) {
                                with.modes.insert(0, m.to_string());
                            }
                            all.push(t.to_string());
                        }
                        None => all.push(t.clone()),
                    }
                }
                with.targets = all.into_iter().chain(with.targets).collect();
            }
            let before = with.targets.len();
            let items = way_items(&action);
            let (used, over, left) = use_up(self.script, s, &with, &items);
            let mut cost = far + UNSAID * (items.len() - used) as u32 + over;
            if let Some(aimed) = &aimed {
                let used = before - left.targets.len();
                cost += 3 * aimed.len().saturating_sub(used) as u32;
            }
            found.push((cost, action, Rc::new(left)));
        }
        let mut done = (*n.done).clone();
        done.insert(i);
        self.nodes_of(n, p, found, Some(Rc::new(done)))
    }

    /// `found`, the nearest first, as nodes after `n`.
    fn nodes_of(
        &self,
        n: &Node,
        p: PlayerId,
        mut found: Vec<(u32, GameAction, Rc<Said>)>,
        done: Option<Rc<BTreeSet<usize>>>,
    ) -> Vec<Node> {
        found.sort_by_key(|f| f.0);
        // Of ways that only tell apart things that look the same, one.
        let mut seen = BTreeSet::new();
        found.retain(|(_, action, _)| seen.insert(looks(&n.s, action)));
        let least = found.first().map_or(0, |f| f.0);
        let only = found.len() == 1;
        found.truncate(60);
        let mut out = vec![];
        for (k, (cost, action, said)) in found.into_iter().enumerate() {
            let mut m = n.clone();
            m.cost += cost - least + u32::from(k > 0) + if done.is_some() { least } else { 0 };
            m.said[p.0 as usize] = said;
            if let Some(done) = &done {
                m.done = done.clone();
            }
            if !only || done.is_some() {
                let text = describe(&n.s, &action).unwrap_or("pass".into());
                m.note(format!("T{} P{} {text}", n.s.turn.number, p.0));
            }
            m.next = Some(Rc::new(action));
            out.push(m);
        }
        out
    }

    fn answers(&mut self, n: &Node) -> Vec<Node> {
        let s = &*n.s;
        let asked = queries::asked(s);
        let p = s.pending.as_ref().expect("asked").player();
        match &asked {
            Some(Asked::Attackers) => return self.attacks(n, p),
            Some(Asked::Blockers { .. }) => return self.blocks(n, p),
            _ => {}
        }
        let actions = self.moves_of(s, p);
        let own = &n.said[p.0 as usize];
        let mut found = vec![];
        let mut actions = actions;
        if let Some(Asked::CardName { .. }) = asked {
            let known = |name: &&String| name.len() > 3 && !name.starts_with("X=");
            let said = own.choices.iter().filter(known).take(4);
            actions.extend(said.map(|name| GameAction::ChooseName {
                player: p,
                name: name.clone(),
            }));
        }
        // As many of the objects as are named, in that order: there may be too
        // many ways to have them all.
        if let Some(Asked::Objects { from, max, .. }) = &asked {
            let mut picked: Vec<ObjectId> = vec![];
            for name in own.targets.iter().chain(&own.choices) {
                let named =
                    |id: &&ObjectId| !picked.contains(id) && names(self.script, s, name, **id);
                let next = from.iter().find(named).copied();
                picked.extend(next.filter(|_| picked.len() < *max));
            }
            if picked.len() > 1 {
                actions.push(GameAction::ChooseObjects {
                    player: p,
                    objects: picked,
                });
            }
        }
        let most = actions.iter().map(|a| items(asked.as_ref(), a).len()).max();
        for (i, action) in actions.into_iter().enumerate() {
            let mut items = items(asked.as_ref(), &action);
            // An X paid is the mana put up beyond the rest of the cost.
            if let Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { mana, .. },
                ..
            }) = &s.pending
                && mana.x_count() > 0
                && let GameAction::PayCost {
                    payment: Some(paid),
                    ..
                } = &action
            {
                let x = (paid.mana_sources.len()).saturating_sub(mana.mana_value() as usize);
                items.push(Item::Number(x));
            }
            let (used, over, left) = use_up(self.script, s, own, &items);
            let mut cost = UNSAID * (items.len() - used) as u32 + over;
            // Nothing said: all of them or none, before some.
            if used == 0 && items.len() > 1 && Some(items.len()) == most {
                cost = 1;
            }
            // As many as said are taken, and yes is said if nothing is.
            let more =
                own.targets.len() + own.choices.len() - left.targets.len() - left.choices.len();
            cost = (cost + 40).saturating_sub(2 * more.min(20) as u32);
            if let [Item::Label(_, _, Some(false))] = items[..]
                && used == 0
            {
                cost += 1;
            }
            if let GameAction::AssignCombatDamage { .. } = action
                && i == 0
            {
                cost += 1;
            }
            found.push((cost, action, Rc::new(left)));
        }
        self.nodes_of(n, p, found, None)
    }

    fn attacks(&self, n: &Node, p: PlayerId) -> Vec<Node> {
        let s = &*n.s;
        let said: Vec<&Act> = self
            .script
            .attacks
            .iter()
            .filter(|a| a.player == p && a.turn == s.turn.number)
            .collect();
        let mut wanted: Vec<(ObjectId, Option<Value>)> = vec![];
        for a in said.iter().filter(|a| a.kind == "attack") {
            let name = name_in(&a.args[0]).unwrap_or_default();
            let taken: Vec<ObjectId> = wanted.iter().map(|w| w.0).collect();
            let options = queries::attack_options(s, p);
            let of: Vec<ObjectId> = options.iter().map(|o| o.attacker).collect();
            if let Some(id) = self.pick(s, p, &name, &of, &taken) {
                wanted.push((id, a.args.get(1).cloned()));
            }
        }
        let attackers: BTreeSet<ObjectId> = wanted.iter().map(|w| w.0).collect();
        let mut found = vec![];
        let own = n.said[p.0 as usize].clone();
        for action in self.moves_of(s, p) {
            let GameAction::DeclareAttackers {
                attackers: all,
                exert,
                enlist,
                bands,
                ..
            } = &action
            else {
                continue;
            };
            let is: BTreeSet<ObjectId> = all.iter().map(|a| a.attacker).collect();
            let mut cost = 2 * is.symmetric_difference(&attackers).count() as u32;
            cost += (exert.len() + enlist.len() + bands.len()) as u32;
            for a in all {
                let to = wanted
                    .iter()
                    .find(|w| w.0 == a.attacker)
                    .and_then(|w| w.1.clone());
                let right = match (&a.target, to) {
                    (AttackTarget::Player(_), None) => true,
                    (AttackTarget::Player(_), Some(v)) => seat(&v).is_some(),
                    (AttackTarget::Planeswalker(o) | AttackTarget::Battle(o), Some(v)) => {
                        name_in(&v).is_some_and(|x| names(self.script, s, &x, *o))
                    }
                    _ => false,
                };
                cost += 2 * u32::from(!right);
            }
            found.push((cost, action, own.clone()));
        }
        self.nodes_of(n, p, found, None)
    }

    /// The creature a script means by `name` (`Name:1` the second of them).
    fn pick(
        &self,
        s: &GameState,
        p: PlayerId,
        name: &str,
        of: &[ObjectId],
        taken: &[ObjectId],
    ) -> Option<ObjectId> {
        let (name, nth) = match name.rsplit_once(':') {
            Some((a, k)) if k.parse::<usize>().is_ok() => (a, k.parse().ok()),
            _ => (name, None),
        };
        let table = Table {
            script: self.script,
            s,
        };
        let all = table.permanents(Some(p), Some(name));
        if let Some(k) = nth {
            return all.get::<usize>(k).copied();
        }
        let free = |id: &&ObjectId| of.contains(id) && !taken.contains(id);
        all.iter()
            .find(free)
            .or_else(|| all.iter().find(|id| of.contains(id)))
            .copied()
    }

    fn blocks(&self, n: &Node, p: PlayerId) -> Vec<Node> {
        let s = &*n.s;
        let said = self
            .script
            .blocks
            .iter()
            .filter(|a| a.kind == "block" && a.player == p && a.turn == s.turn.number);
        let options = queries::block_options(s, p);
        let can: Vec<ObjectId> = options.iter().map(|o| o.blocker).collect();
        let enemy = SEATS[1 - p.0 as usize];
        let attacking: Vec<ObjectId> = s
            .battlefield
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.is_attacking()))
            .collect();
        let mut blocks: Vec<BlockDeclaration> = vec![];
        for a in said {
            let (b, t) = (
                name_in(&a.args[0]).unwrap_or_default(),
                name_in(&a.args[1]).unwrap_or_default(),
            );
            let taken: Vec<ObjectId> = blocks.iter().map(|b| b.blocker).collect();
            let hit: Vec<ObjectId> = blocks.iter().map(|b| b.attacker).collect();
            if let (Some(blocker), Some(attacker)) = (
                self.pick(s, p, &b, &can, &taken),
                self.pick(s, enemy, &t, &attacking, &hit),
            ) {
                blocks.push(BlockDeclaration { blocker, attacker });
            }
        }
        let mut ways = vec![blocks.clone()];
        for o in &options {
            for a in &o.attackers {
                ways.push(vec![BlockDeclaration {
                    blocker: o.blocker,
                    attacker: *a,
                }]);
                // What must block may do so with what's said.
                if !blocks.is_empty() && !blocks.iter().any(|b| b.blocker == o.blocker) {
                    let mut more = blocks.clone();
                    more.push(BlockDeclaration {
                        blocker: o.blocker,
                        attacker: *a,
                    });
                    ways.push(more);
                }
            }
        }
        // Every creature that can block blocks the first attacker.
        if let Some(first) = attacking.first() {
            let all = options.iter().filter(|o| o.attackers.contains(first));
            let all = all.map(|o| BlockDeclaration {
                blocker: o.blocker,
                attacker: *first,
            });
            ways.push(all.collect());
        }
        if !blocks.is_empty() {
            for k in 0..blocks.len() {
                let mut fewer = blocks.clone();
                fewer.remove(k);
                ways.push(fewer);
            }
        }
        let own = n.said[p.0 as usize].clone();
        let found = ways.into_iter().enumerate().filter_map(|(k, w)| {
            let a = GameAction::declare_blockers(p, w).build();
            let a = queries::auto_payment(s, &a).unwrap_or(a);
            mtg_engine_solver::play::apply(s, a.clone(), &ApplyFlags::NONE).ok()?;
            Some((3 * u32::from(k > 0), a, own.clone()))
        });
        self.nodes_of(n, p, found.collect(), None)
    }

    /// The end of a way: whether everything holds.
    fn end(&mut self, n: &Node) -> bool {
        let table = Table {
            script: self.script,
            s: &n.s,
        };
        let mut failed = vec![];
        let (turn, step) = (n.s.turn.number, step_number(n.s.turn.step));
        let left = self.script.acts.iter().enumerate();
        for (_, a) in left.filter(|(i, a)| {
            !n.done.contains(i) && !a.kind.starts_with("wait") && (a.turn, a.step) < (turn, step)
        }) {
            failed.push(format!("not done: {} {}", a.kind, json!(a.args)));
        }
        let s = n.s.clone();
        for c in &self.script.checks {
            let kind = c[0].as_str().unwrap_or("");
            match table.holds(kind, &c[1..], &mut |p| self.moves_of(&s, p)) {
                None => {
                    self.unknown.insert(kind.to_string());
                }
                Some(Ok(())) => {}
                Some(Err(e)) => failed.push(format!("{}: {e}", json!(c))),
            }
        }
        let ok = failed.is_empty();
        if self.best.as_ref().is_none_or(|b| failed.len() < b.0) {
            self.best = Some((failed.len(), failed, n.line()));
        }
        ok
    }
}

enum Next {
    Same,
    Pass,
    Dead(String),
    Ways(Vec<Node>),
}

// ----- scripts ----------------------------------------------------------------

/// The answer in words: `A^B` is two.
fn answers(v: &Value) -> Vec<String> {
    match v {
        Value::Bool(b) => vec![if *b { "Yes" } else { "No" }.into()],
        Value::Number(n) => vec![format!("X={n}")],
        Value::String(t) => t.split('^').map(str::to_string).collect(),
        Value::Object(_) => match v["player"].as_str() {
            Some(p) => vec![format!("Player{p}")],
            None if v["empty"].is_string() => vec![String::new()],
            None => vec![v["name"].as_str().unwrap_or("").to_string()],
        },
        _ => vec![],
    }
}

fn read(v: &Value, seat_of: &mut [Said; 2]) -> Result<Script, String> {
    let stop = &v["stop"];
    let mut script = Script {
        acts: vec![],
        attacks: vec![],
        blocks: vec![],
        checks: v["checks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| c.as_array().cloned())
            .collect(),
        stop: (
            stop[0].as_u64().unwrap_or(1) as u32,
            step_of(stop[1].as_str().unwrap_or("")),
        ),
        aliases: BTreeMap::new(),
    };
    for a in v["acts"].as_array().into_iter().flatten() {
        let a = a.as_array().ok_or("an act")?;
        let kind = a[0].as_str().unwrap_or("").to_string();
        let args = &a[1..];
        let who = |i: usize| args.get(i).and_then(seat);
        let times = |i: usize| args.get(i).and_then(Value::as_u64).unwrap_or(1) as usize;
        match kind.as_str() {
            "setChoice" | "addTarget" | "setModeChoice" | "setChoiceAmount" | "addTargetAmount" => {
                let p = who(0).ok_or("whose answer")?;
                let said = &mut seat_of[p.0 as usize];
                match kind.as_str() {
                    "setModeChoice" => said.modes.extend(answers(&args[1])),
                    "setChoiceAmount" => args[1..]
                        .iter()
                        .for_each(|n| said.choices.extend(answers(n))),
                    "setChoice" => {
                        (0..times(2)).for_each(|_| said.choices.extend(answers(&args[1])))
                    }
                    _ => (0..times(2)).for_each(|_| said.targets.extend(answers(&args[1]))),
                }
                continue;
            }
            "setFlipCoinResult" | "setDieRollResult" => return Err("chance".into()),
            "attack" | "block" | "attackSkip" | "blockSkip" => {
                let turn = args[0].as_u64().unwrap_or(1) as u32;
                let act = Act {
                    kind: kind.clone(),
                    turn,
                    step: 5,
                    player: who(1).ok_or("whose attack")?,
                    args: args[2..].to_vec(),
                };
                match kind.starts_with("attack") {
                    true => script.attacks.push(act),
                    false => script.blocks.push(act),
                }
                continue;
            }
            "checkAttackers" | "checkBlockers" | "checkMayAttackDefender" => continue,
            _ => {}
        }
        let turn = args[0].as_u64().unwrap_or(1) as u32;
        let step = step_of(args[1]["name"].as_str().unwrap_or(""));
        let add = |script: &mut Script, kind: &str, player: PlayerId, args: Vec<Value>| {
            script.acts.push(Act {
                kind: kind.to_string(),
                turn,
                step,
                player,
                args,
            });
        };
        if kind == "waitStackResolved" {
            let of = match who(2) {
                Some(p) => vec![p],
                None => SEATS.to_vec(),
            };
            let (one, n) = match args.last() {
                Some(Value::Bool(true)) => ("waitOne", 1),
                Some(Value::Number(k)) if args.len() > 2 => ("waitOne", k.as_u64().unwrap_or(1)),
                _ => ("wait", 1),
            };
            for _ in 0..n {
                of.iter().for_each(|p| add(&mut script, one, *p, vec![]));
            }
            continue;
        }
        let p = who(2).ok_or("whose act")?;
        let rest = &args[3..];
        match kind.as_str() {
            "castSpell" | "activateAbility" => {
                let mut to: Option<Vec<String>> = None;
                let mut when = Value::Null;
                let mut wait = false;
                let mut at = 1;
                match rest.get(1) {
                    Some(Value::Bool(b)) => wait = *b,
                    Some(v) if v["player"].is_string() => {
                        to = Some(answers(v));
                        if let Some(k) = rest.get(2).and_then(Value::as_u64) {
                            when = json!(["mana", k]);
                        }
                    }
                    Some(v @ (Value::String(_) | Value::Object(_))) => {
                        to = Some(answers(v));
                        at = 2;
                    }
                    Some(Value::Null) => at = 2,
                    _ => {}
                }
                if at == 2 {
                    let more = &rest[2..];
                    if kind == "activateAbility"
                        && more.len() >= 2
                        && more.iter().all(Value::is_string)
                    {
                        to.get_or_insert_default()
                            .extend(more.iter().flat_map(answers));
                    } else if let Some(Value::Bool(b)) = more.first() {
                        wait = *b;
                    } else if let (Some(Value::Null), Some(top)) =
                        (more.first(), more.get(1).and_then(Value::as_str))
                    {
                        when = json!(["top", top]);
                    } else if let Some(name) = more
                        .first()
                        .and_then(Value::as_str)
                        .filter(|n| !n.is_empty())
                    {
                        let how = match more.get(1).and_then(|c| c["name"].as_str()) {
                            Some("WHILE_NOT_ON_STACK") => "not",
                            Some("WHILE_COPY_ON_STACK") => "copy",
                            _ => "on",
                        };
                        when = json!([how, name]);
                    }
                }
                let to = to
                    .map(|t| {
                        t.into_iter()
                            .filter(|x| x != "NO_TARGET")
                            .collect::<Vec<_>>()
                    })
                    .filter(|t| !t.is_empty());
                let mut what = name_in(&rest[0]).unwrap_or_default();
                if kind == "castSpell"
                    && registry::card_named(&what).is_none()
                    && let Some(card) = card_named(&what)
                {
                    what = card.name.clone();
                }
                add(&mut script, &kind, p, vec![json!(what), json!(to), when]);
                if wait {
                    add(&mut script, "wait", p, vec![]);
                }
            }
            "activateManaAbility" => {
                let n = rest.get(1).and_then(Value::as_u64).unwrap_or(1);
                (0..n).for_each(|_| add(&mut script, &kind, p, vec![rest[0].clone()]));
            }
            "playLand" => {
                let what = name_in(&rest[0]).unwrap_or_default();
                let named = registry::card_named(&what).or_else(|| card_named(&what));
                let printed = named
                    .map(|c| c.name.clone())
                    .filter(|n| !n.contains(" // "));
                let what = match printed {
                    Some(name) if name.is_ascii() == what.is_ascii() => what,
                    Some(name) => name,
                    None => what,
                };
                add(&mut script, &kind, p, vec![json!(what)]);
            }
            _ => add(&mut script, &kind, p, rest.to_vec()),
        }
    }
    Ok(script)
}

/// The card of that name, whatever its accents and capitals.
fn card_named(name: &str) -> Option<CardDefinition> {
    use std::sync::OnceLock;
    static ALL: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    let bare = |name: &str| -> String {
        let plain = |c: char| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            c => c,
        };
        name.to_lowercase().chars().map(plain).collect()
    };
    registry::card_named(name).or_else(|| {
        let all = ALL.get_or_init(|| {
            let all = registry::implemented();
            all.into_iter()
                .map(|(_, name)| (bare(&name), name))
                .collect()
        });
        registry::card_named(all.get(&bare(name))?)
    })
}

fn set_up(v: &Value, script: &mut Script) -> Result<GameState, String> {
    let mut sc = Scenario::new()
        .turn(0)
        .active_player(SEATS[1])
        .turns_taken(SEATS[0], 0)
        .turns_taken(SEATS[1], 0)
        .step(Step::End)
        .seed(1);
    let mut no_library = [false; 2];
    let mut library: [Vec<CardDefinition>; 2] = [vec![], vec![]];
    let mut aliases: Vec<(String, String, usize, usize)> = vec![];
    // Each card's place in the order they get their ids in: by zone.
    let mut zones: BTreeMap<(String, usize), usize> = BTreeMap::new();
    let mut tapped: Vec<(usize, usize)> = vec![];
    for c in v["setup"].as_array().into_iter().flatten() {
        let c = c.as_array().ok_or("a card")?;
        match c[0].as_str().unwrap_or("") {
            "setLife" => {
                sc = sc.life(
                    seat(&c[1]).ok_or("whose life")?,
                    c[2].as_i64().unwrap_or(20) as i32,
                );
                continue;
            }
            "removeAllCardsFromLibrary" => {
                no_library[seat(&c[1]).ok_or("whose library")?.0 as usize] = true;
                continue;
            }
            "addCard" => {}
            _ => continue,
        }
        let zone = c[1]["name"].as_str().unwrap_or("").to_string();
        let p = seat(&c[2]).ok_or("whose card")?;
        let said = c[3].as_str().ok_or("a card's name")?;
        let (name, alias) = said
            .split_once('@')
            .map_or((said, None), |(n, a)| (n, Some(a)));
        let name = match name.split_once('-') {
            Some((set, rest))
                if set.len() <= 4
                    && set
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                    && registry::card_named(name).is_none() =>
            {
                rest
            }
            _ => name,
        };
        let count = c.get(4).and_then(Value::as_u64).unwrap_or(1);
        let def = card_named(name).ok_or(format!("no card {name}"))?;
        for k in 0..count {
            let at = zones.entry((zone.clone(), p.0 as usize)).or_insert(0);
            if let Some(alias) = alias {
                let alias = if count == 1 {
                    alias.to_string()
                } else {
                    format!("{alias}.{}", k + 1)
                };
                aliases.push((alias, zone.clone(), p.0 as usize, *at));
            }
            match zone.as_str() {
                "BATTLEFIELD" => {
                    if c.get(5) == Some(&json!(true)) {
                        tapped.push((p.0 as usize, *at));
                    }
                    let back = def.double_faced.as_ref().map(|d| d.other_face.name.clone());
                    if back.as_deref() == Some(name) {
                        let id = def.oracle_id.clone().ok_or("a card's id")?;
                        sc = sc.battlefield_transformed(p, &[id]);
                        *at += 1;
                        continue;
                    }
                    sc = sc.permanent(p, def.clone());
                }
                "HAND" => sc = sc.card_in_hand(p, def.clone()),
                "GRAVEYARD" => sc = sc.card_in_graveyard(p, def.clone()),
                "EXILED" => sc = sc.card_in_exile(p, def.clone()),
                "LIBRARY" => library[p.0 as usize].insert(0, def.clone()),
                z => return Err(format!("a card in {z}")),
            }
            *at += 1;
        }
    }
    let known = |name: &str| registry::card_named(name);
    let filler = known("Mountain").ok_or("no Mountain")?;
    for p in SEATS {
        let i = p.0 as usize;
        for c in &library[i] {
            sc = sc.card_in_library(p, c.clone());
        }
        if !no_library[i] {
            for _ in 0..40 {
                sc = sc.card_in_library(p, filler.clone());
            }
        }
    }
    let mut s = sc.build();
    for id in s.battlefield.clone() {
        let o = s.object_mut(id).expect("just placed");
        o.summoning_sick = false;
        // What it enters with, if that's a number.
        for a in o.card.abilities.clone().iter() {
            if let Ability::Static(StaticAbility::EntersWithCounters {
                filter,
                counter,
                count: Amount::Fixed(n),
                condition: None,
            }) = a
                && *filter == ObjectFilter::attached_self()
            {
                *o.counters.entry(counter.clone()).or_insert(0) += (*n).max(0) as u32;
            }
        }
    }
    let of = |s: &GameState, p: usize| -> Vec<ObjectId> {
        let own = |id: &&ObjectId| s.object(**id).is_some_and(|o| o.owner == SEATS[p]);
        s.battlefield.iter().filter(own).copied().collect()
    };
    for (p, i) in tapped {
        let id = of(&s, p)[i];
        s.object_mut(id).expect("just placed").tapped = true;
    }
    for (alias, zone, p, i) in aliases {
        let ids = match zone.as_str() {
            "BATTLEFIELD" => of(&s, p),
            "HAND" => s.players[p].hand.clone(),
            "GRAVEYARD" => s.players[p].graveyard.clone(),
            _ => continue,
        };
        if let Some(id) = ids.get(i) {
            script.aliases.insert(alias, (*id, shown_name(&s, *id)));
        }
    }
    Ok(s)
}

fn run(v: &Value, most: usize, secs: u64, all_payments: bool) -> Value {
    let id = v["id"].clone();
    let mut said = [Said::default(), Said::default()];
    let made = read(v, &mut said).and_then(|mut script| Ok((set_up(v, &mut script)?, script)));
    let (s, script) = match made {
        Ok(x) => x,
        Err(e) => return json!({ "id": id, "left out": e }),
    };
    let mut player = Player {
        script: &script,
        all_payments,
        heap: BinaryHeap::new(),
        nodes: vec![],
        best: None,
        dead: vec![],
        unknown: BTreeSet::new(),
    };
    let start = Node {
        s: Rc::new(s),
        next: None,
        done: Rc::default(),
        said: said.map(Rc::new),
        ordered: Rc::default(),
        line: None,
        cost: 0,
        depth: 0,
    };
    let t = Instant::now();
    let n = player.play(start, most, t + Duration::from_secs(secs));
    let ms = t.elapsed().as_millis() as u64;
    let mut out =
        json!({ "id": id, "file": v["file"], "ways": n, "ms": ms, "unknown": player.unknown });
    match player.best {
        Some((0, _, line)) => {
            out["ok"] = json!(true);
            out["line"] = json!(line);
        }
        Some((_, failed, line)) => {
            out["ok"] = json!(false);
            out["failed"] = json!(failed);
            out["line"] = json!(line);
        }
        None => out["ok"] = json!(false),
    }
    if out["ok"] == json!(false) {
        player.dead.sort_by_key(|d| (Reverse(d.0), d.1));
        player.dead.truncate(3);
        out["ended"] = json!(player.dead);
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, only @ ..] = &args[..] else {
        eprintln!("usage: scripts <tests.jsonl> [name...]");
        std::process::exit(2);
    };
    let text = std::fs::read_to_string(path).expect("the scripts");
    let env = |k: &str, or: u64| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(or)
    };
    let (most, secs, part, parts) = (
        env("WAYS", 400),
        env("SECS", 10),
        env("PART", 0),
        env("PARTS", 1),
    );
    let only = only.to_vec();
    let from = env("FROM", 0);
    mtg_engine::cards::compiled_cards();
    let (say, heard) = std::sync::mpsc::channel();
    // Some cards' definitions nest deeply.
    let all = std::thread::Builder::new().stack_size(256 << 20);
    let all = all.spawn(move || {
        for (i, line) in text.lines().enumerate().skip(from as usize) {
            let v: Value = serde_json::from_str(line).expect("a script");
            let id = v["id"].as_str().unwrap_or("").to_string();
            if i as u64 % parts != part || (!only.is_empty() && !only.contains(&id)) {
                continue;
            }
            let _ = say.send((i, id.clone(), None));
            let played = catch_unwind(AssertUnwindSafe(|| {
                let first = run(&v, most as usize, secs, false);
                match first["ok"] == json!(false) {
                    true => {
                        let again = run(&v, most as usize, secs, true);
                        let better = again["ok"] == json!(true) || first["failed"].is_null();
                        if better { again } else { first }
                    }
                    false => first,
                }
            }));
            let out = played.unwrap_or_else(|_| json!({ "id": id, "ok": false, "panic": true }));
            let _ = say.send((i, id, Some(out)));
        }
    });
    all.expect("a thread");
    let mut at = (0, String::new());
    loop {
        match heard.recv_timeout(Duration::from_secs(4 * secs)) {
            Ok((_, _, Some(out))) => println!("{out}"),
            Ok((i, id, None)) => {
                eprintln!("at {i} {id}");
                at = (i, id)
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            // One question alone takes too long: a new process goes on after it.
            Err(_) => {
                println!("{}", json!({ "id": at.1, "ok": false, "slow": true }));
                use std::os::unix::process::CommandExt;
                let mut again = std::process::Command::new(std::env::current_exe().expect("this"));
                let again = again.args(std::env::args().skip(1));
                panic!("{}", again.env("FROM", (at.0 + 1).to_string()).exec());
            }
        }
    }
}
