//! Random play from random positions with cards of every set, looking for
//! bugs in the engine:
//!
//! ```text
//! cargo run --release -p mtg-engine-solver --features jemalloc --example fuzz -- <seconds> <seed> <folder>
//! ```
//!
//! At every choice it checks that
//! - nothing panics (built with debug assertions, the layers' memo too, and
//!   what a quarter of the moves show of hidden cards);
//! - what `options` finds a player can cast, play or activate (it pays by
//!   itself, not by `auto_payment`) the queries list, and what
//!   `playable_cards` lists is accepted;
//! - what's cast is a spell on the stack, half the time paid with other mana
//!   than it needs: a source that sacrifices, discards or mills something;
//! - no query takes more than `SLOW`;
//! - every card used from outside the hand is among `usable_elsewhere`, with
//!   words for what lets it;
//! - the state is the same after a trip through JSON, and a move makes the
//!   same of both.
//!
//! With a fourth argument it starts at that game of the seed's, as the file
//! of a finding names it.
//!
//! With `FAVOUR=<file>`, a list of oracle ids, one a line, a third of the
//! cards are of those: what to play more of after adding or changing cards.
//!
//! With `FROM=<folder>` of saved puzzles it plays from their positions, one
//! after another, rather than from random ones.
//!
//! With `WORDS=1` it reads what a player is shown instead: at every choice,
//! the question, its options, the log, the stack, the board and what each
//! card in reach can do, for text that's blank, broken or put together wrong.
//!
//! Built with `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true`. Each kind of
//! finding is printed once for each card, its state kept in the folder.
use mtg_engine::cards;
use mtg_engine::queries;
use mtg_engine::visibility::unchecked;
use mtg_engine::*;
use mtg_engine_solver::costs::answers;
use mtg_engine_solver::gaps::Gaps;
use mtg_engine_solver::options::{options, play};
use mtg_engine_solver::payments::payment_mut;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration, Instant};

const SLOW: Duration = Duration::from_millis(1500);
const ACTIONS: usize = 60;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

thread_local! {
    static WORDS: bool = std::env::var("WORDS").is_ok();
    static AT: RefCell<Option<(String, GameState)>> = const { RefCell::new(None) };
}

struct Found {
    folder: String,
    /// The seed and the number of the game.
    game: String,
    seen: BTreeSet<String>,
}
impl Found {
    fn report(&mut self, key: String, detail: &str, s: &GameState, action: Option<&GameAction>) {
        if !self.seen.insert(key.clone()) {
            return;
        }
        let n = self.seen.len();
        let file = format!("{}/{}-{n}.json", self.folder, self.game);
        let _ = std::fs::write(&file, serde_json::to_string(&(&key, action, s)).unwrap());
        let _ = std::fs::write(file.replace(".json", ".txt"), detail);
        println!(
            "{key} | {} | {file}",
            detail.chars().take(400).collect::<String>()
        );
    }
}

fn name(s: &GameState, id: ObjectId) -> String {
    s.object(id).map_or("?".into(), |o| o.card.name.clone())
}

fn check(s: &GameState, options: &[GameAction], found: &mut Found) {
    AT.with(|a| *a.borrow_mut() = Some(("queries".into(), s.clone())));
    let (Some(me), None) = (s.priority, &s.pending) else {
        let start = Instant::now();
        let _ = queries::asked(s);
        if start.elapsed() > SLOW {
            found.report(
                "slow: asked".into(),
                &format!("{:?}", start.elapsed()),
                s,
                None,
            );
        }
        return;
    };
    let start = Instant::now();
    let listed = queries::playable_cards(s, me);
    if start.elapsed() > SLOW {
        let hand: Vec<String> = s.player(me).hand.iter().map(|c| name(s, *c)).collect();
        found.report(
            format!("slow: playable_cards {hand:?}"),
            &format!("{:?}", start.elapsed()),
            s,
            None,
        );
    }
    for c in &listed.cards {
        if let Err(e) = apply_with_cards(
            s,
            c.action.clone(),
            &ApplyFlags::NONE,
            &card_table::Registry,
        ) {
            found.report(
                format!("listed but refused: {}", name(s, c.object)),
                &e.to_string(),
                s,
                Some(&c.action),
            );
        }
    }
    let mut asked = BTreeSet::new();
    for a in options {
        match a {
            GameAction::CastSpell {
                card: CardToPlay::Object(id),
                ..
            }
            | GameAction::PlayLand {
                card: CardToPlay::Object(id),
                ..
            } => {
                if asked.insert((*id, usize::MAX)) && !listed.cards.iter().any(|c| c.object == *id)
                {
                    found.report(
                        format!("not listed: {}", name(s, *id)),
                        &format!("{a:?}"),
                        s,
                        Some(a),
                    );
                }
            }
            GameAction::ActivateAbility {
                source, ability, ..
            } if asked.insert((*source, *ability)) => {
                let start = Instant::now();
                if !queries::can_activate(s, me, *source, *ability) {
                    found.report(
                        format!("not activatable: {} {ability}", name(s, *source)),
                        &format!("{a:?}"),
                        s,
                        Some(a),
                    );
                }
                if start.elapsed() > SLOW {
                    found.report(
                        format!("slow: can_activate {} {ability}", name(s, *source)),
                        &format!("{:?}", start.elapsed()),
                        s,
                        Some(a),
                    );
                }
            }
            _ => {}
        }
    }
    let start = Instant::now();
    let elsewhere = queries::usable_elsewhere(s, me);
    if start.elapsed() > SLOW {
        let took = format!("{:?}", start.elapsed());
        found.report("slow: usable_elsewhere".into(), &took, s, None);
    }
    for u in elsewhere.iter().filter(|u| u.label.is_empty()) {
        let key = format!("no word for its use: {}", name(s, u.object));
        found.report(key, &format!("{u:?}"), s, None);
    }
    for a in options {
        let id = match a {
            GameAction::CastSpell {
                card: CardToPlay::Object(id),
                ..
            }
            | GameAction::PlayLand {
                card: CardToPlay::Object(id),
                ..
            }
            | GameAction::ActivateAbility { source: id, .. } => *id,
            _ => continue,
        };
        let zone = s.object(id).map(|o| o.zone);
        let here = matches!(
            zone,
            None | Some(Zone::Hand(_) | Zone::Battlefield | Zone::Stack)
        );
        if !here && !elsewhere.iter().any(|u| u.object == id) {
            let key = format!("not usable elsewhere: {}", name(s, id));
            found.report(key, &format!("{a:?}"), s, Some(a));
        }
    }
    let _ = queries::board_view(s);
    let _ = queries::stack_view(s, Some(me));
    let _ = queries::effects_view(s, Some(me));
}

/// Every string to show in a client-facing value, with its field.
fn shown(value: &serde_json::Value, field: &str, out: &mut Vec<(String, String)>) {
    const DATA: [&str; 8] = [
        "id",
        "kind",
        "oracle_id",
        "zone",
        "type",
        "mana_cost",
        "cost",
        "name",
    ];
    match value {
        serde_json::Value::String(text) if !DATA.contains(&field) && text.contains(' ') => {
            out.push((field.into(), text.clone()));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|i| shown(i, field, out)),
        serde_json::Value::Object(fields) => fields.iter().for_each(|(k, v)| shown(v, k, out)),
        _ => {}
    }
}

/// What's wrong with how `text` is put together, if anything.
fn odd(text: &str) -> Option<String> {
    // Names and Oracle text that read as odd and are right.
    let text = &[
        "M.O.D.O.K.",
        "Welcome to . . .",
        "Set Phasers to . . .",
        "With Great Power . . .",
        "A.I.M.",
        "Burn, Burn,",
        "X plus one cards",
        "enter as a copy of",
        "Player 1 turns",
    ]
    .iter()
    .fold(text.to_string(), |t, name| t.replace(name, "It"));
    let count = |c: char| text.chars().filter(|x| *x == c).count();
    if count('(') != count(')') || count('"') % 2 == 1 || count('{') != count('}') {
        return Some("brackets or quotes don't pair up".into());
    }
    for bad in [
        "..", ",,", " .", " ;", "( ", " )", "()", ".,", ",.", " :", "::", ";.", ":.",
    ] {
        if text.replace("...", "").contains(bad) {
            return Some(format!("has {bad:?}"));
        }
    }
    let words: Vec<&str> = text.split(' ').collect();
    for w in words.windows(2) {
        let (a, b) = (w[0], w[1]);
        let low = b.to_lowercase();
        let first = low.chars().next().unwrap_or(' ');
        let (la, plain) = (a.to_lowercase(), first.is_alphabetic());
        if plain && a == b && a != "that" {
            return Some(format!("says {a:?} twice"));
        }
        let like_consonant = ["one", "once", "uni", "use", "eu", "ur", "us", "ut", "ub"];
        if la == "a"
            && "aeiou".contains(first)
            && !like_consonant.iter().any(|x| low.starts_with(x))
        {
            return Some(format!("says \"a {b}\""));
        }
        let like_vowel = ["hour", "honor", "x", "heir", "honest"];
        if a == "an"
            && plain
            && !"aeiou".contains(first)
            && !like_vowel.iter().any(|x| low.starts_with(x))
            && b.len() > 1
        {
            return Some(format!("says \"an {b}\""));
        }
        let several = [
            "cards",
            "creatures",
            "counters",
            "tokens",
            "lands",
            "permanents",
            "times",
            "turns",
            "targets",
            "players",
            "opponents",
            "colors",
            "spells",
            "artifacts",
        ];
        if (a == "1" || la == "one") && several.contains(&low.trim_end_matches(['.', ',', ':'])) {
            return Some(format!("says \"{a} {b}\""));
        }
    }
    // "Choose a kind of counter it enters with", "... to remove a time
    // counter from", "... to replace Hydra with": right as they are.
    if text.ends_with(" enters with")
        || text.starts_with("Choose ") && (text.ends_with(" from") || text.ends_with(" with"))
    {
        return None;
    }
    let last = words.last().copied().unwrap_or_default();
    if [
        "of", "to", "the", "a", "an", "and", "or", "with", "from", "by",
    ]
    .contains(&last)
        || last.ends_with(',')
    {
        return Some(format!("ends in {last:?}"));
    }
    None
}

/// Reads what a player is shown in this state.
fn words(s: &GameState, options: &[GameAction], found: &mut Found) {
    use mtg_engine_testing::{assert_json_readable, assert_state_readable, json_not_from_catalog};
    let json = |v: serde_json::Result<serde_json::Value>| v.expect("serializes");
    let mut values: Vec<(String, serde_json::Value)> = vec![];
    let viewers = [Some(PlayerId(0)), Some(PlayerId(1))];
    let mut reach = BTreeSet::new();
    for a in options {
        if let GameAction::CastSpell {
            card: CardToPlay::Object(id),
            ..
        }
        | GameAction::PlayLand {
            card: CardToPlay::Object(id),
            ..
        }
        | GameAction::ActivateAbility { source: id, .. } = a
        {
            reach.insert(*id);
        }
    }
    let all = |s: &GameState| {
        let mut values: Vec<(String, serde_json::Value)> = vec![];
        for v in viewers {
            let mut question = queries::request_for(s, v);
            if let Some(question) = &mut question {
                use queries::Asked;
                if let Asked::Option { labels, .. } | Asked::Several { labels } =
                    &mut question.asked
                {
                    labels.retain(|label| !label.is_empty());
                }
            }
            values.push(("question".into(), json(serde_json::to_value(question))));
            values.push((
                "stack".into(),
                json(serde_json::to_value(queries::stack_view(s, v))),
            ));
            // One without text is in its card's words, or its card's name's
            // ("Energy counter").
            let mut effects = queries::effects_view(s, v);
            effects.retain(|e| !e.text.is_empty() || (e.source_card.is_none() && e.card.is_none()));
            values.push(("effects".into(), json(serde_json::to_value(effects))));
            values.push((
                "turn".into(),
                json(serde_json::to_value(queries::turn_view_for(s, v))),
            ));
        }
        // (One the decision doesn't offer now is blank, and isn't in the order.)
        let labels = queries::choice_labels(s);
        let order = queries::choice_order(s);
        let offered: Vec<&String> = order.iter().filter_map(|i| labels.get(*i)).collect();
        values.push(("option".into(), json(serde_json::to_value(offered))));
        values.push((
            "log".into(),
            json(serde_json::to_value(queries::log_text(s))),
        ));
        values.push((
            "board".into(),
            json(serde_json::to_value(queries::board_view(s))),
        ));
        if let (Some(me), None) = (s.priority, &s.pending) {
            for id in &reach {
                let abilities = queries::abilities_for(s, *id, me, None);
                let of = format!("abilities of {}", name(s, *id));
                values.push((of, json(serde_json::to_value(abilities))));
                if let Ok(info) = queries::cast_info(s, *id, false) {
                    let of = format!("casting {}", name(s, *id));
                    values.push((of, json(serde_json::to_value(info))));
                }
            }
        }
        values
    };
    let what = "words".to_string();
    AT.with(|a| *a.borrow_mut() = Some((what.clone(), s.clone())));
    let tell = |found: &mut Found, message: String| {
        let asker = queries::request(s).and_then(|r| r.asker).map(|a| a.label);
        let key: String = message.chars().take(140).collect();
        found.report(key, &format!("{message}\nasked by {asker:?}"), s, None);
    };
    let message = |e: Box<dyn std::any::Any + Send>| {
        let text = e.downcast_ref::<String>().cloned();
        text.unwrap_or_else(|| "?".into())
    };
    if let Err(e) = catch_unwind(AssertUnwindSafe(|| assert_state_readable("", s))) {
        tell(found, message(e));
    }
    match catch_unwind(AssertUnwindSafe(|| all(s))) {
        Ok(v) => values.extend(v),
        Err(e) => tell(found, message(e)),
    }
    for (what, value) in &values {
        if let Err(e) = catch_unwind(AssertUnwindSafe(|| assert_json_readable(what, value))) {
            tell(found, message(e));
        }
        let mut texts = vec![];
        shown(value, "", &mut texts);
        for (field, text) in texts {
            if let Some(why) = odd(&text) {
                let place = what.split(' ').next().unwrap_or_default();
                tell(found, format!("{why} | {place} {field}: {text}"));
            }
        }
    }
    let marked = mtg_engine::i18n::marking_words(|| catch_unwind(AssertUnwindSafe(|| all(s))));
    for (what, value) in marked.into_iter().flatten() {
        // Of the log and the options each string is one message.
        if let serde_json::Value::Array(items) = &value
            && items.iter().all(|i| i.is_string())
        {
            for text in items.iter().filter_map(|i| i.as_str()) {
                if let Some(why) = mtg_engine_testing::not_from_catalog(text) {
                    tell(found, format!("{what}: {text:?} {why}"));
                }
            }
        }
        for failure in json_not_from_catalog(&what, &value) {
            tell(found, failure);
        }
    }
}

/// The first line that differs in each field of the two states written out,
/// but for what comparing states passes over.
fn differences(a: &GameState, b: &GameState) -> String {
    fn fields(s: &GameState) -> Vec<Vec<String>> {
        let text = format!("{s:#?}");
        let mut lines = text.lines();
        let mut out: Vec<Vec<String>> = vec![vec![]];
        while let Some(line) = lines.next() {
            // `ThisTurn::began_in`.
            match line.trim() {
                "began_in: Some(" => drop(lines.by_ref().take(2).count()),
                "began_in: None," => {}
                _ => {
                    if line.starts_with("    ") && line.as_bytes()[4].is_ascii_lowercase() {
                        out.push(vec![]);
                    }
                    out.last_mut().unwrap().push(line.trim().into());
                }
            }
        }
        out
    }
    let mut out = vec![];
    for (a, b) in fields(a).iter().zip(&fields(b)) {
        let name = a[0].split(':').next().unwrap_or_default();
        if a == b || name == "before_departures" {
            continue;
        }
        let first = a.iter().zip(b).position(|(a, b)| a != b);
        let n = first.unwrap_or(a.len().min(b.len()));
        let around = |lines: &[String]| {
            let from = n.saturating_sub(3).min(lines.len());
            lines[from..lines.len().min(n + 5)].join(" ")
        };
        out.push(format!("{name}: {} // {}", around(a), around(b)));
    }
    out.join("; ")
}

fn random_position(r: &mut Rng, seed: u64, pool: &[OracleId], favoured: &[OracleId]) -> GameState {
    let pick = |want: &dyn Fn(&CardDefinition) -> bool, n: usize, r: &mut Rng| {
        let mut out = vec![];
        while out.len() < n {
            let from = if !favoured.is_empty() && r.below(3) == 0 {
                favoured
            } else {
                pool
            };
            let id = &from[r.below(from.len())];
            if cards::card(id).is_some_and(|c| !c.is_meld_back_face() && want(&c)) {
                out.push(id.clone());
            }
        }
        out
    };
    let mut sc = Scenario::new().seed(seed);
    let basics = [
        cards::ids::PLAINS,
        cards::ids::ISLAND,
        cards::ids::SWAMP,
        cards::ids::MOUNTAIN,
        cards::ids::FOREST,
    ];
    for p in [PlayerId(0), PlayerId(1)] {
        // A game nobody plays Auras or the like in from the start.
        let permanent = |c: &CardDefinition| {
            c.types.iter().any(|t| {
                matches!(
                    t,
                    CardType::Creature
                        | CardType::Artifact
                        | CardType::Enchantment
                        | CardType::Planeswalker
                        | CardType::Land
                )
            }) && !c.subtypes.iter().any(|t| t == "Aura")
        };
        let any = |_: &CardDefinition| true;
        sc = sc
            .battlefield(p, &basics)
            .battlefield(p, &basics[..r.below(6)])
            .battlefield(p, &pick(&permanent, 5, r))
            .hand(p, &pick(&any, 6, r))
            .graveyard(p, &pick(&any, 4, r))
            .library(p, &pick(&any, 15, r));
    }
    sc.build()
}

/// One of the ways to use one of `me`'s sources of mana, with something
/// named for what it costs.
fn mana_source(s: &GameState, me: PlayerId, r: &mut Rng) -> Option<ManaSource> {
    let mut all = queries::mana_sources(s, me);
    all.retain(|m| m.combination == 0 && m.players.is_empty());
    // Those that give something up are the ones to try.
    if r.below(3) != 0 && all.iter().any(|m| m.names_objects()) {
        all.retain(|m| m.names_objects());
    }
    if all.is_empty() {
        return None;
    }
    let m = &all[r.below(all.len())];
    let choice = (m.produces.is_empty() && !m.options.is_empty())
        .then(|| m.options[r.below(m.options.len())]);
    let mut costs = vec![];
    for cost in &m.costs {
        let ways = answers(cost, 0, &mut Gaps::default());
        if !ways.is_empty() {
            costs.extend(ways[r.below(ways.len())].iter().cloned());
        }
    }
    Some(ManaSource::new(m.object, m.ability, choice).paying(costs))
}

/// `a` paid with other mana than it needs, if that's legal: what a source
/// gives up may be what the spell depends on.
fn paid_oddly(s: &GameState, a: &GameAction, r: &mut Rng) -> GameAction {
    let mut a = a.clone();
    let me = a.player();
    for _ in 0..6 {
        let mut b = a.clone();
        let Some(paid) = payment_mut(&mut b) else {
            break;
        };
        let n = paid.mana_sources.len();
        if n == 0 {
            break;
        }
        let Some(new) = mana_source(s, me, r) else {
            break;
        };
        paid.pool = None;
        paid.mana_sources.retain(|x| x.source != new.source);
        // Before or after the rest, and sometimes besides them.
        if paid.mana_sources.len() == n && r.below(4) != 0 {
            paid.mana_sources.remove(r.below(n));
        }
        let at = r.below(paid.mana_sources.len() + 1);
        paid.mana_sources.insert(at, new);
        AT.with(|x| *x.borrow_mut() = Some((format!("{b:?}"), s.clone())));
        if unchecked(|| play(s, b.clone())).is_some() {
            a = b;
        }
    }
    a
}

/// Rule 601.2i: once cast, a card is a spell on the stack, whatever its
/// costs gave up.
fn is_on_the_stack(next: &GameState, a: &GameAction) -> bool {
    let GameAction::CastSpell {
        card: CardToPlay::Object(id),
        ..
    } = a
    else {
        return true;
    };
    next.pending.is_some()
        || next.is_finished()
        || next.stack.iter().any(|e| {
            let spell = next.object(e.source_object());
            e.is_spell() && spell.is_some_and(|o| o.came_from(*id))
        })
}

fn game(r: &mut Rng, mut s: GameState, found: &mut Found) -> usize {
    for n in 0..ACTIONS {
        AT.with(|a| *a.borrow_mut() = Some(("options".into(), s.clone())));
        let start = Instant::now();
        let all = unchecked(|| options(&s));
        if start.elapsed() > SLOW * 4 {
            let what = s.pending.as_ref().map_or("priority".into(), |p| {
                format!("{p:?}").chars().take(60).collect::<String>()
            });
            found.report(
                format!("slow: options at {what}"),
                &format!("{:?}", start.elapsed()),
                &s,
                None,
            );
        }
        if all.is_empty() {
            return n;
        }
        if WORDS.with(|w| *w) {
            unchecked(|| words(&s, &all, found));
            let next = unchecked(|| play(&s, all[r.below(all.len())].clone()));
            let Some(next) = next else { return n };
            s = next;
            continue;
        }
        unchecked(|| check(&s, &all, found));
        let mut saved = None;
        if n % 8 == 0 {
            let text = serde_json::to_string(&s).unwrap();
            let back: Result<GameState, _> = serde_json::from_str(&text);
            if back.as_ref().ok() != Some(&s) {
                let lost = match &back {
                    Ok(back) => differences(&s, back),
                    Err(e) => e.to_string(),
                };
                let key = format!("JSON: {}", lost.split(':').next().unwrap_or_default());
                found.report(key, &lost, &s, None);
            }
            saved = back.ok();
        }
        let passes = |a: &GameAction| matches!(a, GameAction::PassPriority { .. });
        let mut a = &all[r.below(all.len())];
        if passes(a) && r.below(3) != 0 {
            a = &all[r.below(all.len())];
        }
        let odd = (r.below(2) == 0).then(|| paid_oddly(&s, a, r));
        let a = odd.as_ref().unwrap_or(a);
        AT.with(|x| *x.borrow_mut() = Some((format!("{a:?}"), s.clone())));
        // What the move shows of hidden cards takes long to check.
        let next = if n % 4 == 0 {
            play(&s, a.clone())
        } else {
            unchecked(|| play(&s, a.clone()))
        };
        let Some(next) = next else {
            found.report("option refused".into(), &format!("{a:?}"), &s, Some(a));
            return n;
        };
        if !is_on_the_stack(&next, a) {
            found.report("cast, but no spell".into(), &format!("{a:?}"), &s, Some(a));
        }
        if let Some(saved) = saved {
            let again = unchecked(|| play(&saved, a.clone()));
            if again.as_ref() != Some(&next) {
                let lost = again.map_or("refused".into(), |again| differences(&next, &again));
                let key = format!(
                    "not the same from JSON: {}",
                    lost.split(':').next().unwrap_or_default()
                );
                found.report(key, &format!("{lost} [{a:?}]"), &s, Some(a));
            }
        }
        s = next;
    }
    ACTIONS
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (seconds, seed): (u64, u64) = (args[0].parse().unwrap(), args[1].parse().unwrap());
    std::fs::create_dir_all(&args[2]).unwrap();
    let pool: Vec<OracleId> = cards::implemented().into_iter().map(|(id, _)| id).collect();
    let favoured: Vec<OracleId> = std::env::var("FAVOUR").map_or(vec![], |file| {
        let list = std::fs::read_to_string(file).unwrap();
        list.lines().map(OracleId::new).collect()
    });
    let saved: Vec<GameState> = std::env::var("FROM").map_or(vec![], |folder| {
        let files = std::fs::read_dir(folder).unwrap();
        let mut files: Vec<_> = files.map(|f| f.unwrap().path()).collect();
        files.retain(|f| f.extension().is_some_and(|e| e == "json"));
        files.sort();
        let position = |file: &std::path::PathBuf| {
            let text = std::fs::read_to_string(file).unwrap();
            let draft: serde_json::Value = serde_json::from_str(&text).unwrap();
            serde_json::from_value(draft["state"].clone()).unwrap()
        };
        files.iter().map(position).collect()
    });
    let mut found = Found {
        folder: args[2].clone(),
        game: String::new(),
        seen: BTreeSet::new(),
    };
    std::panic::set_hook(Box::new(|i| {
        AT.with(|a| {
            if let Ok(mut a) = a.try_borrow_mut()
                && let Some((what, _)) = a.as_mut()
            {
                let at = i
                    .location()
                    .map_or(String::new(), |l| format!("{}:{}", l.file(), l.line()));
                let why = i
                    .payload_as_str()
                    .unwrap_or("?")
                    .chars()
                    .take(20000)
                    .collect::<String>();
                *what = format!(
                    "{at} {why} [{}]",
                    what.chars().take(200).collect::<String>()
                );
            }
        });
    }));
    let start = Instant::now();
    let first: u64 = args.get(3).map_or(0, |n| n.parse().unwrap());
    let (mut games, mut actions) = (first, 0);
    while start.elapsed() < Duration::from_secs(seconds) {
        let one = seed.wrapping_mul(1_000_003).wrapping_add(games);
        found.game = format!("{seed}-{games}");
        match catch_unwind(AssertUnwindSafe(|| {
            let mut r = Rng(one);
            let s = match saved.is_empty() {
                true => random_position(&mut r, one, &pool, &favoured),
                false => saved[(seed + games) as usize % saved.len()].clone(),
            };
            game(&mut r, s, &mut found)
        })) {
            Ok(n) => actions += n,
            Err(_) => {
                if let Some((what, s)) = AT.with(|a| a.borrow_mut().take()) {
                    let at = what.split(' ').next().unwrap_or("").to_string();
                    found.report(format!("panic: {at}"), &what, &s, None);
                }
            }
        }
        games += 1;
    }
    println!(
        "{} games, {actions} actions, {} findings",
        games - first,
        found.seen.len()
    );
}
