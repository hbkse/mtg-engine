//! Plays games at random from positions of random cards of every set, and
//! reports each state that breaks a rule that always holds, with the last
//! actions that led there: a card lost or made out of nothing, a token off
//! the battlefield, a creature left with lethal damage, an effect that
//! outlives its turn, a game that goes on otherwise once saved and loaded, a
//! panic.
//!
//! ```text
//! cargo run --release -p mtg-engine-solver --features jemalloc --example random_games -- <seconds> <first seed>
//!   SHOW=1   play the first seed's game alone and print its actions
//! ```
//!
//! Player 0 makes any move the solver lists (`moves`); player 1 plays what
//! the queries offer them, each as offered or at targets drawn at random,
//! attacks, blocks and answers what they're asked. Now and then a step
//! begins with mana for both. Each finding is printed once. Some
//! are the cards' doing ("the legend rule doesn't apply", "damage doesn't
//! wear off"): read the position before taking it for a mistake. A game whose
//! moves take over 30 seconds or 3 GB to list ends the program, which names
//! the seed: go on from the next.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use mtg_engine::action::AttackDeclaration;
use mtg_engine::card::{CardType, Supertype};
use mtg_engine::scenario::Scenario;
use mtg_engine::state::{self, Decision};
use mtg_engine::target::Target;
use mtg_engine::turn::Step;
use mtg_engine::zone::Zone;
use mtg_engine::*;
use mtg_engine_solver::describe::describe;
use mtg_engine_solver::gaps::Gaps;
use mtg_engine_solver::moves::{Context, moves_with};
use mtg_engine_solver::play::{OPP, YOU, apply, decision_kind, settle, step_index};

/// SplitMix64.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n.max(1) as u64) as usize
    }
}

/// How many cards (not tokens or copies) each player owns, by zone and name.
fn cards(s: &GameState) -> BTreeMap<PlayerId, Vec<String>> {
    let mut owned: BTreeMap<PlayerId, Vec<String>> = BTreeMap::new();
    for o in s.objects.values() {
        // The command zone holds emblems and the like, which aren't cards.
        if o.card.is_token || o.is_copy || o.is_remembered_spell || o.zone == Zone::Command {
            continue;
        }
        // Rules 713.8 / 731.3: what melded or merged is several cards.
        let of_it = match &o.merged {
            Some(m) => m.components.iter().filter(|c| !c.card.is_token).count(),
            None => o.melded.len().max(1),
        };
        let name = format!("{} in {:?}", o.card.name, o.zone);
        let owned = owned.entry(o.owner).or_default();
        owned.extend(std::iter::repeat_n(name, of_it));
    }
    owned
}

/// What breaks a rule in `s`, in words.
fn wrong(s: &GameState) -> Vec<String> {
    let mut out = vec![];
    let mut listed = BTreeSet::new();
    let hidden = s.players.iter().flat_map(|p| {
        [
            (Zone::Library(p.id), &p.library),
            (Zone::Hand(p.id), &p.hand),
            (Zone::Graveyard(p.id), &p.graveyard),
        ]
    });
    let shared = [(Zone::Battlefield, &s.battlefield), (Zone::Exile, &s.exile)];
    // Rule 400.1: an object is in one zone.
    for (zone, ids) in hidden.chain(shared) {
        for id in ids {
            match s.object(*id) {
                _ if !listed.insert(*id) => out.push(format!("{id} is in two zones")),
                None => out.push(format!("{zone:?} lists {id}, which isn't there")),
                Some(o) if o.zone != zone => {
                    out.push(format!(
                        "{} in {:?} listed in {zone:?}",
                        o.card.name, o.zone
                    ));
                }
                _ => {}
            }
        }
    }
    for o in s.objects.values() {
        let name = &o.card.name;
        let in_a_players = match o.zone {
            Zone::Library(p) | Zone::Hand(p) | Zone::Graveyard(p) => Some(p),
            _ => None,
        };
        let has_a_list =
            in_a_players.is_some() || matches!(o.zone, Zone::Battlefield | Zone::Exile);
        // Rule 707.12: a copy waiting to be cast is in no list. Rule 111.7:
        // nor is a token among the cards of a library, until it ceases to exist.
        if has_a_list && !o.is_copy && !o.card.is_token && !listed.contains(&o.id) {
            out.push(format!("{name} in {:?}, which doesn't list it", o.zone));
        }
        if let Some(p) = in_a_players {
            // Rules 400.3 / 400.7 / 122.2.
            if p != o.owner || o.controller != o.owner {
                out.push(format!("{name} in {:?} isn't its owner's", o.zone));
            }
            if o.tapped || o.damage != 0 || o.attached_to.is_some() || o.attacking.is_some() {
                out.push(format!("{name} is like a permanent in {:?}", o.zone));
            }
            if o.counters.values().any(|n| *n > 0) {
                out.push(format!("{name} has counters in {:?}", o.zone));
            }
        }
    }
    // Rule 117.5: state-based actions have been performed once a player has
    // priority.
    if s.pending.is_none() && s.priority.is_some() && !s.is_finished() {
        state_based(s, &mut out);
    }
    out
}

/// What a state-based action (rule 704.5) should have dealt with in `s`.
fn state_based(s: &GameState, out: &mut Vec<String>) {
    for o in s.objects.values() {
        if o.card.is_token && !matches!(o.zone, Zone::Battlefield | Zone::PhasedOut) {
            out.push(format!("token {} in {:?}", o.card.name, o.zone));
        }
    }
    let mut legends: BTreeMap<(PlayerId, String), usize> = BTreeMap::new();
    for o in s.permanents() {
        let Some(c) = s.characteristics_arc(o.id) else {
            continue;
        };
        let name = &c.name;
        let is = |t: &str| c.subtypes.iter().any(|x| x == t);
        let in_combat = o.attacking.is_some() || !o.blocking.is_empty();
        if c.is_creature() {
            let toughness = s.toughness(o.id).unwrap_or(0);
            let lethal = o.damage >= toughness || o.deathtouch_damage;
            if toughness <= 0 {
                out.push(format!("{name} has toughness {toughness}"));
            } else if lethal && !s.has_keyword(o.id, Keyword::Indestructible) {
                out.push(format!("{name} {toughness} has {} damage", o.damage));
            }
            if o.attached_to.is_some() {
                out.push(format!("the creature {name} is attached"));
            }
        } else if in_combat {
            out.push(format!("{name}, no creature, is in combat"));
        }
        if c.has_type(CardType::Planeswalker) && o.counter(&CounterKind::Loyalty) == 0 {
            out.push(format!("{name} has 0 loyalty"));
        }
        if c.has_type(CardType::Instant) || c.has_type(CardType::Sorcery) {
            out.push(format!("{name} is on the battlefield"));
        }
        if is("Aura") && o.attached_to.is_none() && o.attached_to_player.is_none() {
            out.push(format!("{name} is attached to nothing"));
        }
        if let Some(to) = o.attached_to {
            let to_a_creature = s.object(to).is_some_and(|_| s.is_creature(to));
            if s.object(to).is_none() || is("Equipment") && !to_a_creature {
                out.push(format!("{name} is attached to what it can't be"));
            }
        }
        if o.counter(&CounterKind::PlusOnePlusOne) > 0
            && o.counter(&CounterKind::MinusOneMinusOne) > 0
        {
            out.push(format!("{name} has +1/+1 and -1/-1 counters"));
        }
        if c.supertypes.contains(&Supertype::Legendary) && !name.is_empty() {
            *legends.entry((o.controller, name.clone())).or_default() += 1;
        }
        let combat = [Step::BeginningOfCombat, Step::EndOfCombat].map(step_index);
        let combat = (combat[0]..=combat[1]).contains(&step_index(s.turn.step));
        if in_combat && !combat {
            out.push(format!("{name} is in combat in {:?}", s.turn.step));
        }
        if o.attacking.is_some() && (o.controller != s.turn.active_player || !o.blocking.is_empty())
        {
            out.push(format!("{name} attacks and can't"));
        }
    }
    for ((p, name), n) in legends.into_iter().filter(|(_, n)| *n > 1) {
        out.push(format!("player {} has {n} of the legendary {name}", p.0));
    }
}

/// What should have ended between `before` and `after`, in words.
fn outlived(before: &GameState, after: &GameState) -> Vec<String> {
    let mut out = vec![];
    if after.turn.number == before.turn.number
        || after.turn.step != Step::Upkeep
        || after.pending.is_some()
        || !after.stack.is_empty()
    {
        return out;
    }
    // Rule 514.2.
    for o in after.permanents().filter(|o| o.damage > 0) {
        out.push(format!("{} keeps its damage", o.card.name));
    }
    for e in &after.continuous_effects {
        if matches!(
            e.duration,
            state::Duration::UntilEndOfTurn | state::Duration::UntilEndOfCombat
        ) {
            let what: String = format!("{:?}", e.kind).chars().take(200).collect();
            out.push(format!("an effect outlives its turn: {what}"));
        }
    }
    // Rule 514.1.
    let was = before.turn.active_player;
    let hand = after.player(was).hand.len();
    if after.turn.number == before.turn.number + 1
        && after.max_hand_size(was).is_some_and(|max| hand > max)
    {
        out.push(format!("player {} keeps {hand} cards", was.0));
    }
    out
}

/// An answer to what `p` is asked in `s`, where the solver lists none: the
/// first the engine takes. `None` if it takes none of these.
fn answer(s: &GameState, p: PlayerId, dice: &mut Dice) -> Option<GameState> {
    if let Some(Decision::DeclareAttackers { .. }) = &s.pending {
        let mine = s.permanents_controlled_by(p);
        for _ in 0..4 {
            let some = mine.iter().filter(|id| s.is_creature(**id));
            let some = some.filter(|_| dice.below(3) > 0);
            let attacks: Vec<AttackDeclaration> = some
                .map(|id| AttackDeclaration {
                    attacker: *id,
                    target: AttackTarget::Player(YOU),
                })
                .collect();
            let action = GameAction::declare_attackers(p, attacks).build();
            if let Ok(n) = apply(s, action, &flags()) {
                return Some(n);
            }
        }
    }
    if let Ok(n) = settle(s.clone())
        && n != *s
    {
        return Some(n);
    }
    let first = dice.below(3);
    let option = |i| GameAction::ChooseOption {
        player: p,
        option: (i + first) % 6,
    };
    let objects = |objects| GameAction::ChooseObjects { player: p, objects };
    let targets = |targets| GameAction::ChooseTargets { player: p, targets };
    let named = |name: &str| GameAction::ChooseName {
        player: p,
        name: name.into(),
    };
    let zones = s.players.iter().flat_map(|q| [&q.hand, &q.graveyard]);
    let zones = zones.chain([&s.battlefield, &s.exile]);
    let all: Vec<ObjectId> = zones.flatten().copied().collect();
    let hands = s.players.iter().map(|q| &q.hand);
    std::iter::once(GameAction::PayCost {
        player: p,
        payment: None,
    })
    .chain((0..6).map(option))
    .chain([objects(vec![]), targets(vec![])])
    .chain(["Bear Cub", "Elf"].map(named))
    .chain([
        GameAction::declare_attackers(p, vec![]).build(),
        GameAction::declare_blockers(p, vec![]).build(),
    ])
    .chain(all.iter().map(|id| objects(vec![*id])))
    .chain(hands.flat_map(|h| (2..=h.len().min(4)).map(|n| objects(h[..n].to_vec()))))
    .chain(all.iter().map(|id| targets(vec![Target::Object(*id)])))
    .chain([YOU, OPP].map(|q| targets(vec![Target::Player(q)])))
    .find_map(|a| apply(s, a, &flags()).ok())
}

/// No priority is passed for anyone.
fn flags() -> ApplyFlags {
    ApplyFlags::default()
}

/// What `p`, who has priority in `s`, does: something the queries offer, or
/// they pass. The action, and what comes of it.
fn play(
    s: &GameState,
    p: PlayerId,
    dice: &mut Dice,
    wrong: &mut Vec<String>,
) -> (GameAction, Option<GameState>) {
    let pass = GameAction::pass(p);
    if dice.below(2) == 0 {
        let after = apply(s, pass.clone(), &flags()).ok();
        return (pass, after);
    }
    let cards = queries::playable_cards(s, p).cards;
    let mut offered: Vec<GameAction> = cards.into_iter().map(|c| c.action).collect();
    for (id, _) in queries::candidates(s, p)
        .into_iter()
        .chain(s.battlefield.iter().map(|id| (*id, Zone::Battlefield)))
    {
        for ability in queries::abilities_for(s, id, p, None) {
            offered.extend(queries::activation_action(s, p, id, ability.index));
        }
    }
    if offered.is_empty() {
        let after = apply(s, pass.clone(), &flags()).ok();
        return (pass, after);
    }
    let action = offered.swap_remove(dice.below(offered.len()));
    let mut any: Vec<Target> = s.battlefield.iter().map(|id| Target::Object(*id)).collect();
    let spells = s.objects.values().filter(|o| o.zone == Zone::Stack);
    any.extend(spells.map(|o| Target::Object(o.id)));
    any.extend([YOU, OPP].map(Target::Player));
    for _ in 0..4 {
        let mut other = action.clone();
        if let GameAction::CastSpell { targets, .. } | GameAction::ActivateAbility { targets, .. } =
            &mut other
        {
            for t in targets.iter_mut() {
                *t = any[dice.below(any.len())];
            }
        }
        if let Ok(after) = apply(s, other.clone(), &flags()) {
            return (other, Some(after));
        }
    }
    match apply(s, action.clone(), &flags()) {
        Ok(after) => (action, Some(after)),
        Err(e) => {
            wrong.push(format!("offered, and refused ({e:?}): {action:?}"));
            let after = apply(s, pass.clone(), &flags()).ok();
            (pass, after)
        }
    }
}

/// The cards to draw positions from.
struct Cards {
    all: Vec<CardDefinition>,
    /// Those that change how others work (copies, control, replacement and
    /// static effects), where mistakes hide: half of what's drawn.
    meddling: Vec<CardDefinition>,
}

impl Cards {
    fn new() -> Cards {
        let all: Vec<CardDefinition> = cards::compiled_cards()
            .into_iter()
            .filter(|c| !c.is_token && !c.is_meld_back_face())
            .collect();
        let says = ["Cop", "Replace", "GainControl", "Exchange", "Static"];
        let meddles = |c: &&CardDefinition| {
            let c = serde_json::to_string(c).expect("a card serializes");
            says.iter().any(|word| c.contains(&format!("\"{word}")))
        };
        let meddling = all.iter().filter(meddles).cloned().collect();
        Cards { all, meddling }
    }

    fn draw(
        &self,
        n: usize,
        dice: &mut Dice,
        wanted: fn(&CardDefinition) -> bool,
    ) -> Vec<&CardDefinition> {
        std::iter::repeat_with(|| {
            let from = [&self.all, &self.meddling][dice.below(2)];
            &from[dice.below(from.len())]
        })
        .filter(|c| wanted(c))
        .take(n)
        .collect()
    }
}

/// Five permanents, some turned over or with counters, four cards in hand and
/// in the graveyard and twelve in the library for each player, and ten mana
/// for player 0.
fn position(cards: &Cards, dice: &mut Dice, seed: u64) -> GameState {
    let id = |c: &CardDefinition| c.oracle_id.clone().expect("a card has one");
    let stays = |c: &CardDefinition| {
        !c.has_type(CardType::Instant)
            && !c.has_type(CardType::Sorcery)
            && !c.subtypes.iter().any(|t| t == "Aura")
    };
    let mut start = Scenario::new().seed(seed);
    for p in [YOU, OPP] {
        for c in cards.draw(5, dice, stays) {
            // Rule 712.12: a back face that's an instant or sorcery is never up.
            let turns = c.back_face_definition().is_some_and(stays) && dice.below(2) == 0;
            start = match turns {
                true => start.battlefield_transformed(p, &[id(c)]),
                false => start.battlefield(p, &[id(c)]),
            };
            if c.is_creature() && dice.below(3) == 0 {
                start = start.counters(p, &id(c), CounterKind::PlusOnePlusOne, 2);
            }
        }
        let mut any = |n| -> Vec<OracleId> {
            let drawn = cards.draw(n, dice, |_| true);
            drawn.into_iter().map(id).collect()
        };
        start = start
            .life(p, 12)
            .hand(p, &any(4))
            .graveyard(p, &any(4))
            .library(p, &any(12));
    }
    use ManaType::{Black, Blue, Green, Red, White};
    for mana in [White, Blue, Black, Red, Green] {
        start = start.mana(YOU, mana, 2).mana(OPP, mana, 1);
    }
    start.build()
}

/// `action`'s name, card and targets.
fn in_short(action: &GameAction) -> String {
    let all = format!("{action:?}");
    match action {
        GameAction::PassPriority { .. } => "passes".into(),
        _ => all.chars().take(160).collect(),
    }
}

/// Plays `seed`'s game, reporting to `found`, and returns how many states it
/// went through.
fn game(seed: u64, all: &Cards, found: &mut BTreeSet<String>, show: bool) -> u64 {
    let mut dice = Dice(seed);
    let mut s = position(all, &mut dice, seed);
    if show {
        for o in s.objects.values() {
            if !matches!(o.zone, Zone::Library(_)) {
                println!("  player {} {:?}: {}", o.controller.0, o.zone, o.card.name);
            }
        }
    }
    let context = Context::default();
    let begun = Instant::now();
    let mut line: Vec<String> = vec![];
    for step in 0..100 {
        if s.is_finished() || begun.elapsed() > Duration::from_secs(4) {
            return step;
        }
        let asked = s.pending.as_ref();
        let who = asked.map_or(s.priority.unwrap_or(YOU), |d| d.player());
        let mut wrong_moves = vec![];
        let mut next = None;
        let mut same_once_loaded = true;
        if who == YOU {
            let mut moves = moves_with(&s, &context, &mut Gaps::default(), false);
            while next.is_none() && !moves.is_empty() {
                let action = moves.swap_remove(dice.below(moves.len())).action;
                if let Ok(n) = apply(&s, action.clone(), &flags()) {
                    // What a save leaves out, or a cache keeps too long,
                    // would show here.
                    let saved = serde_json::to_string(&s).expect("a state serializes");
                    let loaded: GameState = serde_json::from_str(&saved).expect("and loads");
                    same_once_loaded = loaded == s
                        && apply(&loaded, action.clone(), &flags()).is_ok_and(|m| m == n);
                    let words = describe(&s, &action);
                    line.push(words.unwrap_or_else(|| format!("{action:?}")));
                    next = Some(n);
                }
            }
        }
        if who != YOU && asked.is_none() {
            let (action, after) = play(&s, who, &mut dice, &mut wrong_moves);
            line.push(format!("player {}: {}", who.0, in_short(&action)));
            next = after;
        }
        if let (None, Some(asked)) = (&next, asked) {
            line.push(format!("player {} answers {}", who.0, decision_kind(asked)));
            next = answer(&s, who, &mut dice);
        }
        let Some(mut next) = next else {
            return step;
        };
        // Rule 500.5: mana is gone as a step ends, and few cards make more.
        if next.turn.step != s.turn.step && next.pending.is_none() && dice.below(3) == 0 {
            use ManaType::{Black, Blue, Green, Red, White};
            for p in [YOU, OPP] {
                for mana in [White, Blue, Black, Red, Green] {
                    next.player_mut(p).mana_pool.add(mana, 1);
                }
            }
        }
        if show {
            println!("- {}", line.last().expect("just played"));
        }
        let mut wrong = wrong(&next);
        wrong.append(&mut wrong_moves);
        wrong.extend(outlived(&s, &next));
        if !same_once_loaded {
            wrong.push(format!("the saved game goes on otherwise (step {step})"));
        }
        // Rule 104.2: what the end of the game leaves behind doesn't matter.
        if !next.is_finished() {
            let (had, has) = (cards(&s), cards(&next));
            for (p, had) in &had {
                let has = has.get(p).cloned().unwrap_or_default();
                if had.len() != has.len() {
                    let new: Vec<&String> = has.iter().filter(|c| !had.contains(c)).collect();
                    let gone: Vec<&String> = had.iter().filter(|c| !has.contains(c)).collect();
                    wrong.push(format!(
                        "player {} had {} cards and has {}: {new:?} for {gone:?}",
                        p.0,
                        had.len(),
                        has.len()
                    ));
                }
            }
        }
        for what in wrong {
            if found.insert(what.clone()) {
                let last = &line[line.len().saturating_sub(3)..];
                println!("seed {seed}: {what}\n    after {}", last.join("; "));
            }
        }
        s = next;
    }
    100
}

fn main() {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<u64>());
    let (Some(Ok(seconds)), Some(Ok(first))) = (args.next(), args.next()) else {
        eprintln!("usage: random_games <seconds> <first seed>");
        std::process::exit(2);
    };
    let show = std::env::var("SHOW").is_ok();
    let all = Cards::new();
    let begun = Instant::now();
    static SEED: AtomicU64 = AtomicU64::new(0);
    static SINCE: AtomicU64 = AtomicU64::new(0);
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(200));
            let spent = begun.elapsed().as_secs() - SINCE.load(Relaxed);
            let memory = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
            let pages = memory.split(' ').nth(1).and_then(|n| n.parse::<u64>().ok());
            if spent > 30 || pages.is_some_and(|n| n * 4096 > 3 << 30) {
                println!("seed {} has too many moves to list", SEED.load(Relaxed));
                std::process::exit(1);
            }
        }
    });
    // Some cards' definitions nest deeply.
    let games = std::thread::Builder::new().stack_size(64 << 20);
    let games = games.spawn(move || {
        let (mut seed, mut states) = (first, 0);
        let mut found = BTreeSet::new();
        while seed == first || !show && begun.elapsed().as_secs() < seconds {
            SEED.store(seed, Relaxed);
            SINCE.store(begun.elapsed().as_secs(), Relaxed);
            let played = catch_unwind(AssertUnwindSafe(|| game(seed, &all, &mut found, show)));
            match played {
                Ok(n) => states += n,
                // The panic itself says where.
                Err(_) => println!("seed {seed}: a panic"),
            }
            seed += 1;
        }
        println!(
            "{} games, {states} states, up to seed {}",
            seed - first,
            seed - 1
        );
    });
    games.expect("a thread").join().expect("panics are caught");
}
