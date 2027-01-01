//! Makes positions of random cards, plays a few random moves from each, and
//! writes it all down with the table after every move, for another engine to
//! play the same and compare: where the two differ, one of them is wrong,
//! and the Comprehensive Rules say which.
//!
//! ```text
//! cargo run --release -p mtg-engine-solver --example random_positions -- <count> <first seed> <data/sets/xxx.json>... > positions.jsonl
//! ```
//!
//! One position a line. Cards are named by their front face, players `P0`
//! and `P1`. No two cards of a position but its basic lands share a name, so
//! that a name says which is meant. Every step has the answers its questions
//! got, in order, and `after`, the table once the stack is empty again,
//! without what's phased out. Mana isn't part of it: both players have ten of
//! each type before each move and none after it.

use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};

use mtg_engine::action::{
    AdditionalCost, AttackDeclaration, BlockDeclaration, DamageAssignment, Payment,
};
use mtg_engine::card::CardType;
use mtg_engine::queries::{self, Asked, CostChoice, DivisionAnswer, Shown, TargetQuery};
use mtg_engine::scenario::Scenario;
use mtg_engine::target::Target;
use mtg_engine::turn::Step;
use mtg_engine::*;
use mtg_engine_solver::costs;
use mtg_engine_solver::gaps::{Gaps, product};
use mtg_engine_solver::targets::target_vectors;
use serde_json::{Value, json};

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

    fn pick<T: Clone>(&mut self, of: &[T]) -> Option<T> {
        (!of.is_empty()).then(|| of[self.below(of.len())].clone())
    }

    fn shuffle<T>(&mut self, of: &mut [T]) {
        for i in (1..of.len()).rev() {
            of.swap(i, self.below(i + 1));
        }
    }
}

const SEATS: [PlayerId; 2] = [PlayerId(0), PlayerId(1)];
const TYPES: [ManaType; 6] = [
    ManaType::White,
    ManaType::Blue,
    ManaType::Black,
    ManaType::Red,
    ManaType::Green,
    ManaType::Colorless,
];
/// Abilities whose presence is compared.
const KEYWORDS: [(Keyword, &str); 13] = [
    (Keyword::Flying, "flying"),
    (Keyword::FirstStrike, "first strike"),
    (Keyword::DoubleStrike, "double strike"),
    (Keyword::Deathtouch, "deathtouch"),
    (Keyword::Haste, "haste"),
    (Keyword::Hexproof, "hexproof"),
    (Keyword::Indestructible, "indestructible"),
    (Keyword::Lifelink, "lifelink"),
    (Keyword::Menace, "menace"),
    (Keyword::Reach, "reach"),
    (Keyword::Trample, "trample"),
    (Keyword::Vigilance, "vigilance"),
    (Keyword::Defender, "defender"),
];

fn front(name: &str) -> String {
    let front = name.split(" // ").next().unwrap_or(name);
    front.strip_suffix(" Token").unwrap_or(front).to_string()
}

struct Game {
    s: GameState,
    dice: Dice,
    /// The answers given since the last step.
    answers: Vec<Value>,
}

impl Game {
    fn name(&self, id: ObjectId) -> String {
        let shown = self.s.characteristics_arc(id).map(|c| c.name.clone());
        let printed = || self.s.object(id).map(|o| o.card.name.clone());
        let name = shown.filter(|n| !n.is_empty()).or_else(printed);
        front(&name.unwrap_or_default())
    }

    fn target(&self, t: &Target) -> String {
        match t {
            Target::Object(o) => self.name(*o),
            Target::Player(p) => format!("P{}", p.0),
            Target::Unchosen => String::new(),
        }
    }

    /// Whose permanent each is and how it looks, to tell it from another of
    /// its name.
    fn exact(&self, ids: impl IntoIterator<Item = ObjectId>) -> Vec<String> {
        let of = |id: ObjectId| match self.s.battlefield.contains(&id) {
            true => {
                let theirs = self.s.permanents_controlled_by(SEATS[1]).contains(&id);
                format!("P{} {}", u8::from(theirs), self.permanent(id))
            }
            false => String::new(),
        };
        ids.into_iter().map(of).collect()
    }

    fn exact_targets(&self, targets: &[Target]) -> Vec<String> {
        let some = targets.iter().filter(|t| **t != Target::Unchosen);
        let of = |t: &Target| match t {
            Target::Object(id) => self.exact([*id]).remove(0),
            _ => String::new(),
        };
        some.map(of).collect()
    }

    fn apply(&mut self, a: GameAction) -> Result<(), String> {
        match mtg_engine::apply(&self.s, a, &ApplyFlags::NONE) {
            Ok(s) => {
                self.s = s;
                Ok(())
            }
            Err(e) => Err(e.to_string()),
        }
    }

    /// `a`, which mana in the pool pays for.
    fn pay(&mut self, a: GameAction) -> bool {
        queries::auto_payment(&self.s, &a).is_ok_and(|a| self.apply(a).is_ok())
    }

    fn set_mana(&mut self, n: u32) {
        for p in SEATS {
            let pool = &mut self.s.player_mut(p).mana_pool;
            pool.clear();
            TYPES.iter().for_each(|t| pool.add(*t, n));
        }
    }

    // ----- answering ------------------------------------------------------------

    fn answer(&mut self) -> Result<(), String> {
        let request = queries::request(&self.s).ok_or("nothing can answer")?;
        let p = request.player;
        let words = request.words.clone();
        let question = words.map(|w| [w.text, w.detail.unwrap_or_default()].join(" "));
        let question = question.unwrap_or_default();
        for _ in 0..40 {
            let Some((action, said)) = self.random_answer(p, &request.asked) else {
                break;
            };
            if let Some(action) = action
                && self.apply(action).is_ok()
            {
                let mut said = said;
                said["seat"] = json!(p.0);
                said["question"] = json!(question);
                self.answers.push(said);
                return Ok(());
            }
        }
        Err(format!("no answer to: {question}"))
    }

    /// An answer drawn at random, and what it says.
    fn random_answer(
        &mut self,
        player: PlayerId,
        asked: &Asked,
    ) -> Option<(Option<GameAction>, Value)> {
        let option = |option| Some(GameAction::ChooseOption { player, option });
        let objects = |objects| Some(GameAction::ChooseObjects { player, objects });
        let aim = |targets| Some(GameAction::ChooseTargets { player, targets });
        Some(match asked {
            Asked::Objects { from, min, max, .. } => {
                let mut from = from.clone();
                self.dice.shuffle(&mut from);
                let most = (*max).min(from.len());
                let n = min + self.dice.below(most.saturating_sub(*min) + 1);
                from.truncate(n);
                let names: Vec<String> = from.iter().map(|o| self.name(*o)).collect();
                let exact = self.exact(from.iter().copied());
                let said = json!({ "kind": "objects", "picks": names, "exact": exact });
                (objects(from), said)
            }
            Asked::Option {
                options,
                labels,
                shows,
            } => {
                let i = self.dice.below(options.len());
                let o = options[i];
                let label = match shows.get(o) {
                    Some(Shown::Object(id)) => self.name(*id),
                    Some(Shown::Player(p)) => format!("P{}", p.0),
                    _ => labels.get(o).cloned().unwrap_or_default(),
                };
                let said = json!({
                    "kind": "option", "picks": [label], "index": i, "of": options.len(),
                });
                (option(o), said)
            }
            Asked::Several { labels } => {
                let i = self.dice.below(labels.len());
                let said = json!({ "kind": "option", "picks": [labels[i]], "index": i });
                (option(1 << i), said)
            }
            Asked::Name { names, labels } => {
                let i = self.dice.below(names.len());
                let name = names[i].clone();
                let said = json!({ "kind": "option", "picks": [labels[i]], "index": i });
                (Some(GameAction::ChooseName { player, name }), said)
            }
            Asked::CardName { .. } => {
                let name = self.name(*self.s.battlefield.last()?);
                let said = json!({ "kind": "option", "picks": [name] });
                (Some(GameAction::ChooseName { player, name }), said)
            }
            Asked::Number {
                min, max, or_zero, ..
            } => {
                let most = max.unwrap_or(min + 3).min(min + 3);
                let mut n = *min as usize + self.dice.below((most - min) as usize + 1);
                if *or_zero && self.dice.below(3) == 0 {
                    n = 0;
                }
                (option(n), json!({ "kind": "number", "number": n }))
            }
            Asked::Division {
                among,
                amount,
                answer,
            } => {
                let mut left: Vec<(Target, u32)> = among.clone();
                let mut all: Vec<Target> = vec![];
                for _ in 0..*amount {
                    let open: Vec<usize> = (0..left.len()).filter(|i| left[*i].1 > 0).collect();
                    let i = self.dice.pick(&open)?;
                    left[i].1 -= 1;
                    all.push(left[i].0);
                }
                let names: Vec<String> = all.iter().map(|t| self.target(t)).collect();
                let ids = all.iter().filter_map(|t| match t {
                    Target::Object(o) => Some(*o),
                    _ => None,
                });
                let action = match answer {
                    DivisionAnswer::Objects => objects(ids.collect()),
                    DivisionAnswer::Targets => aim(all.clone()),
                };
                (action, json!({ "kind": "division", "picks": names }))
            }
            Asked::CombatDamage {
                amount,
                among,
                trample_to,
                as_though_unblocked,
                ..
            } => {
                let mut left = *amount;
                let mut assignments: Vec<DamageAssignment> = vec![];
                for (to, lethal) in among {
                    let amount = left.min(*lethal);
                    left -= amount;
                    let target = Target::Object(*to);
                    assignments.push(DamageAssignment { target, amount });
                }
                match trample_to.or(*as_though_unblocked) {
                    Some(target) => assignments.push(DamageAssignment {
                        target,
                        amount: left,
                    }),
                    None => assignments.last_mut()?.amount += left,
                }
                let action = GameAction::AssignCombatDamage {
                    player,
                    assignment: assignments,
                };
                (Some(action), json!({ "kind": "damage" }))
            }
            Asked::Targets { .. } => {
                let mut gaps = Gaps::default();
                let all =
                    target_vectors(&self.s, player, &TargetQuery::pending(), None, &mut gaps)?;
                let targets = self.dice.pick(&all)?;
                let names = self.targets(&targets);
                let exact = self.exact_targets(&targets);
                let said = json!({ "kind": "targets", "picks": names, "exact": exact });
                (aim(targets), said)
            }
            Asked::AnyOf { among } => {
                let some: Vec<Target> = among
                    .iter()
                    .filter(|_| self.dice.below(2) == 0)
                    .copied()
                    .collect();
                let names = self.targets(&some);
                let exact = self.exact_targets(&some);
                let said = json!({ "kind": "objects", "picks": names, "exact": exact });
                (aim(some), said)
            }
            Asked::Payment { costs, .. } => {
                let paid = self.costs(costs, 0);
                match paid.filter(|_| self.dice.below(2) == 0) {
                    Some(additional) => {
                        let ids = Self::paid_with(&additional);
                        let names: Vec<String> = ids.iter().map(|id| self.name(*id)).collect();
                        let exact = self.exact(ids);
                        let payment = Payment {
                            additional,
                            ..Payment::default()
                        };
                        let a = GameAction::PayCost {
                            player,
                            payment: Some(payment),
                        };
                        let a = queries::auto_payment(&self.s, &a).ok();
                        let said =
                            json!({ "kind": "pay", "yes": true, "picks": names, "exact": exact });
                        (a, said)
                    }
                    None => {
                        let a = GameAction::PayCost {
                            player,
                            payment: None,
                        };
                        (Some(a), json!({ "kind": "pay", "yes": false }))
                    }
                }
            }
            // Cast or play nothing it's offered: how it would be cast is as
            // much to say as a move of its own.
            Asked::Play { .. } | Asked::ManaAbility { .. } => {
                (option(0), json!({ "kind": "play", "yes": false }))
            }
            Asked::Attackers => {
                let a = GameAction::declare_attackers(player, vec![]).build();
                (Some(a), json!({ "kind": "attack" }))
            }
            Asked::Blockers { .. } => {
                let a = GameAction::declare_blockers(player, vec![]).build();
                (Some(a), json!({ "kind": "block" }))
            }
            Asked::Mulligan { .. } => return None,
        })
    }

    fn targets(&self, targets: &[Target]) -> Vec<String> {
        let some = targets.iter().filter(|t| **t != Target::Unchosen);
        some.map(|t| self.target(t)).collect()
    }

    /// One way to answer `choices`.
    fn costs(&mut self, choices: &[CostChoice], x: u32) -> Option<Vec<AdditionalCost>> {
        let mut gaps = Gaps::default();
        let per: Vec<Vec<Vec<AdditionalCost>>> = choices
            .iter()
            .map(|c| {
                let mut all = costs::answers(c, x, &mut gaps);
                self.dice.shuffle(&mut all);
                all.truncate(4);
                all
            })
            .collect();
        let all = product(&per);
        Some(self.dice.pick(&all)?.into_iter().flatten().collect())
    }

    fn paid_with(costs: &[AdditionalCost]) -> Vec<ObjectId> {
        use AdditionalCost as A;
        let ids = costs.iter().flat_map(|c| match c {
            A::Sacrifice(o) | A::Discard(o) | A::Reveal(o) | A::Exile(o) | A::Return(o) => {
                vec![*o]
            }
            A::Tap(all) => all.clone(),
            A::RemoveCountersOfKind(all) => all.iter().map(|(o, _, _)| *o).collect(),
            _ => vec![],
        });
        ids.collect()
    }

    // ----- moves ----------------------------------------------------------------

    /// A move of `p`'s, made: what it was. `None` if none was found.
    fn random_move(&mut self, p: PlayerId) -> Option<Value> {
        let lands = queries::playable_lands(&self.s, p).cards;
        if self.dice.below(4) == 0
            && let Some(l) = self.dice.pick(&lands)
            && !l.back_face
        {
            let name = self.name(l.object);
            if self.apply(l.action).is_ok() {
                return Some(json!({ "do": "land", "card": name }));
            }
        }
        for _ in 0..8 {
            let done = match self.dice.below(2) {
                0 => self.random_cast(p),
                _ => self.random_ability(p),
            };
            if done.is_some() {
                return done;
            }
        }
        None
    }

    fn random_cast(&mut self, p: PlayerId) -> Option<Value> {
        let hand = self.s.player(p).hand.clone();
        let id = self.dice.pick(&hand)?;
        if self.s.object(id)?.card.is_land() {
            return None;
        }
        let name = self.name(id);
        let info = queries::cast_info(&self.s, id, false).ok()?;
        let x = if info.has_x {
            self.dice.below(4) as u32
        } else {
            0
        };
        let mode = (info.modes > 0).then(|| self.dice.below(info.modes));
        if info.modes > 0 && info.choose_min.unwrap_or(info.choose) > 1 {
            return None;
        }
        let paid = self.costs(&info.costs, x)?;
        let mut query = TargetQuery::spell(id).mode(mode);
        query.x = Some(x);
        let mut gaps = Gaps::default();
        let all = target_vectors(&self.s, p, &query, Some(x), &mut gaps)?;
        let targets = self.dice.pick(&all)?;
        let names = self.targets(&targets);
        let ids = Self::paid_with(&paid);
        let costs: Vec<String> = ids.iter().map(|id| self.name(*id)).collect();
        let exact = [self.exact_targets(&targets), self.exact(ids)];
        // What a cost asks besides objects isn't written down.
        if paid.iter().any(|c| {
            !matches!(
                c,
                AdditionalCost::Sacrifice(_)
                    | AdditionalCost::Discard(_)
                    | AdditionalCost::Exile(_)
                    | AdditionalCost::Return(_)
                    | AdditionalCost::Reveal(_)
            )
        }) {
            return None;
        }
        let a = GameAction::cast(p, id)
            .x(x)
            .mode(mode)
            .targets(targets)
            .payment(Payment {
                additional: paid,
                ..Payment::default()
            })
            .build();
        self.pay(a).then(|| {
            json!({
                "do": "cast", "card": name, "targets": names, "costs": costs, "x": x,
                "mode": mode, "targets exact": exact[0], "costs exact": exact[1],
            })
        })
    }

    fn random_ability(&mut self, p: PlayerId) -> Option<Value> {
        let mine = self.s.permanents_controlled_by(p);
        let id = self.dice.pick(&mine)?;
        let abilities = queries::abilities_for(&self.s, id, p, None);
        let abilities: Vec<_> = abilities.into_iter().filter(|a| !a.mana_ability).collect();
        let info = self.dice.pick(&abilities)?;
        let x = if info.has_x {
            self.dice.below(4) as u32
        } else {
            0
        };
        let mode = (!info.modes.is_empty()).then(|| self.dice.below(info.modes.len()));
        let paid = self.costs(&info.costs, x)?;
        let query = TargetQuery::ability(id, info.index).mode(mode);
        let mut gaps = Gaps::default();
        let all = target_vectors(&self.s, p, &query, Some(x), &mut gaps)?;
        let targets = self.dice.pick(&all)?;
        let names = self.targets(&targets);
        let ids = Self::paid_with(&paid);
        let costs: Vec<String> = ids.iter().map(|id| self.name(*id)).collect();
        let exact = [self.exact_targets(&targets), self.exact(ids)];
        let name = self.name(id);
        let mut a = GameAction::activate(p, id, info.index)
            .targets(targets)
            .x(x)
            .payment(Payment {
                additional: paid,
                ..Payment::default()
            });
        if let Some(mode) = mode {
            a = a.mode(mode);
        }
        let text = info.text.clone().unwrap_or(info.description.clone());
        self.pay(a.build()).then(|| {
            json!({
                "do": "activate", "card": name, "ability": text, "targets": names,
                "costs": costs, "x": x, "mode": mode,
                "targets exact": exact[0], "costs exact": exact[1],
            })
        })
    }

    fn random_attack(&mut self, p: PlayerId) -> Result<Vec<Value>, String> {
        let options = queries::attack_options(&self.s, p);
        for t in 0..8 {
            let mut attacks = vec![];
            for o in &options {
                if t < 7
                    && self.dice.below(3) > 0
                    && let Some(target) = self.dice.pick(&o.targets)
                {
                    let attacker = o.attacker;
                    attacks.push(AttackDeclaration { attacker, target });
                }
            }
            let said = attacks.iter().map(|a| {
                let to = match a.target {
                    AttackTarget::Player(p) => format!("P{}", p.0),
                    AttackTarget::Planeswalker(o) | AttackTarget::Battle(o) => self.name(o),
                    AttackTarget::Nothing { .. } => String::new(),
                };
                let exact = self.exact([a.attacker]);
                json!({ "attacker": self.name(a.attacker), "defender": to, "exact": exact[0] })
            });
            let said: Vec<Value> = said.collect();
            let a = GameAction::declare_attackers(p, attacks).build();
            if self.apply(a).is_ok() {
                return Ok(said);
            }
        }
        Err("no attack is legal".into())
    }

    fn random_block(&mut self, p: PlayerId) -> Result<Vec<Value>, String> {
        let options = queries::block_options(&self.s, p);
        for t in 0..8 {
            let mut blocked = BTreeSet::new();
            let mut blocks = vec![];
            for o in &options {
                if t < 7
                    && self.dice.below(2) == 0
                    && let Some(attacker) = self.dice.pick(&o.attackers)
                    && blocked.insert(attacker)
                {
                    let blocker = o.blocker;
                    blocks.push(BlockDeclaration { blocker, attacker });
                }
            }
            let said = blocks.iter().map(|b| {
                let exact = self.exact([b.blocker, b.attacker]);
                json!({
                    "blocker": self.name(b.blocker), "attacker": self.name(b.attacker),
                    "exact": exact[0], "attacker exact": exact[1],
                })
            });
            let said: Vec<Value> = said.collect();
            if self
                .apply(GameAction::declare_blockers(p, blocks).build())
                .is_ok()
            {
                return Ok(said);
            }
        }
        Err("no block is legal".into())
    }

    // ----- the table ------------------------------------------------------------

    fn table(&self) -> Value {
        let s = &self.s;
        let sorted = |ids: &[ObjectId]| {
            let of = |id: &ObjectId| s.object(*id).map(|o| front(&o.card.name));
            let mut names: Vec<String> = ids.iter().filter_map(of).collect();
            names.sort();
            names
        };
        let seat = |p: PlayerId| {
            let pl = s.player(p);
            let owned: Vec<ObjectId> = s
                .exile
                .iter()
                .copied()
                .filter(|id| s.object(*id).is_some_and(|o| o.owner == p))
                .collect();
            let library = pl.library.iter().filter_map(|id| s.object(*id));
            let library: Vec<String> = library.map(|o| front(&o.card.name)).collect();
            let mut table: Vec<String> = s
                .permanents_controlled_by(p)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.phased_out.is_none()))
                .map(|id| self.permanent(id))
                .collect();
            table.sort();
            let counters: Vec<String> = pl
                .counters
                .iter()
                .filter(|(_, n)| **n > 0)
                .map(|(k, n)| format!("{} {n}", k.key().to_lowercase()))
                .collect();
            json!({
                "life": pl.life, "counters": counters, "hand": sorted(&pl.hand),
                "library": library, "graveyard": sorted(&pl.graveyard),
                "exile": sorted(&owned), "battlefield": table,
            })
        };
        let over = match &s.status {
            GameStatus::Finished { winner } => json!(winner.map(|w| w.0)),
            _ => Value::Null,
        };
        json!({
            "turn": s.turn.number, "over": s.is_finished(), "winner": over,
            "seats": SEATS.map(seat),
        })
    }

    /// A permanent in words: what the two engines must agree on.
    fn permanent(&self, id: ObjectId) -> String {
        let s = &self.s;
        let o = s.object(id).expect("a permanent");
        let c = s.characteristics_arc(id).expect("a permanent");
        let mut parts = vec![self.name(id)];
        if c.is_creature() {
            let (p, t) = (s.power(id).unwrap_or(0), s.toughness(id).unwrap_or(0));
            parts.push(format!("{p}/{t}"));
        }
        let types = [
            (CardType::Artifact, "artifact"),
            (CardType::Creature, "creature"),
            (CardType::Enchantment, "enchantment"),
            (CardType::Land, "land"),
            (CardType::Planeswalker, "planeswalker"),
        ];
        let has = types.iter().filter(|(t, _)| c.has_type(*t));
        parts.extend(has.map(|(_, t)| t.to_string()));
        let mut colors: Vec<String> = c.colors.iter().map(|c| format!("{c:?}")).collect();
        colors.sort();
        parts.push(format!("[{}]", colors.join(" ").to_lowercase()));
        if c.is_creature() {
            let has = KEYWORDS.iter().filter(|(k, _)| s.has_keyword(id, *k));
            parts.extend(has.map(|(_, k)| k.to_string()));
        }
        let counters = o.counters.iter().filter(|(_, n)| **n > 0);
        parts.extend(counters.map(|(k, n)| match k {
            CounterKind::PlusOnePlusOne => format!("+1/+1 x{n}"),
            CounterKind::MinusOneMinusOne => format!("-1/-1 x{n}"),
            k => format!("{} x{n}", k.key().to_lowercase().replace('_', " ")),
        }));
        if o.tapped {
            parts.push("tapped".into());
        }
        if o.damage > 0 && c.is_creature() {
            parts.push(format!("damage {}", o.damage));
        }
        if o.card.is_token || o.is_copy {
            parts.push("token".into());
        }
        if let Some(to) = o.attached_to {
            parts.push(format!("on {}", self.name(to)));
        }
        parts.join(", ")
    }

    // ----- a game -----------------------------------------------------------------

    /// Answers and passes until the active player could play a sorcery, or
    /// the game is over.
    fn settle(&mut self, combat: &mut Vec<Value>) -> Result<(), String> {
        for _ in 0..400 {
            if self.s.is_finished() {
                return Ok(());
            }
            if self.s.pending.is_some() {
                let request = queries::request(&self.s).ok_or("nothing can answer")?;
                match request.asked {
                    Asked::Attackers => {
                        let said = self.random_attack(request.player)?;
                        combat.push(
                            json!({ "do": "attack", "seat": request.player.0, "attacks": said }),
                        );
                    }
                    Asked::Blockers { ref proposed, .. } if proposed.is_empty() => {
                        let said = self.random_block(request.player)?;
                        combat.push(
                            json!({ "do": "block", "seat": request.player.0, "blocks": said }),
                        );
                    }
                    _ => self.answer()?,
                }
                continue;
            }
            let p = self.s.priority.ok_or("nobody has priority")?;
            let main = matches!(self.s.turn.step, Step::PrecombatMain | Step::PostcombatMain);
            if main && self.s.stack.is_empty() && p == self.s.turn.active_player {
                return Ok(());
            }
            self.apply(GameAction::pass(p))?;
        }
        Err("the game doesn't settle".into())
    }

    /// Plays until the end of the next turn, or as far as it goes: the steps.
    fn play(&mut self) -> Vec<Value> {
        let mut steps: Vec<Value> = vec![];
        let first = self.s.turn.number;
        while self.s.turn.number < first + 2 && !self.s.is_finished() {
            let p = self.s.turn.active_player;
            let most = match self.s.turn.step {
                Step::PrecombatMain => 3,
                _ => 1,
            };
            for _ in 0..most {
                if self.s.is_finished() || self.s.priority != Some(p) {
                    break;
                }
                let before = self.s.clone();
                self.set_mana(10);
                let Some(mut step) = self.random_move(p) else {
                    self.s = before;
                    break;
                };
                step["seat"] = json!(p.0);
                self.finish(step, &mut steps);
                if steps.last().is_some_and(|s| !s["stopped"].is_null()) {
                    return steps;
                }
            }
            if self.s.is_finished() {
                break;
            }
            let pass = self.apply(GameAction::pass(p));
            let step = json!({ "do": "pass", "seat": p.0 });
            if pass.is_err() {
                break;
            }
            self.finish(step, &mut steps);
            if steps.last().is_some_and(|s| !s["stopped"].is_null()) {
                return steps;
            }
        }
        steps
    }

    /// Lets what `step` began come to its end, and writes it down.
    fn finish(&mut self, mut step: Value, steps: &mut Vec<Value>) {
        let mut combat = vec![];
        let settled = self.settle(&mut combat);
        self.set_mana(0);
        step["answers"] = json!(std::mem::take(&mut self.answers));
        step["combat"] = json!(combat);
        match settled {
            Ok(()) => step["after"] = self.table(),
            Err(why) => step["stopped"] = json!(why),
        }
        steps.push(step);
    }
}

/// What a set's file says of a card, as far as it matters here.
#[derive(Clone)]
struct Printed {
    name: String,
    text: String,
    types: String,
}

fn cards_of(paths: &[String]) -> Vec<Printed> {
    let mut out: Vec<Printed> = vec![];
    let mut seen = BTreeSet::new();
    for path in paths {
        let text = std::fs::read_to_string(path).expect("a set's file");
        let cards: Vec<Value> = serde_json::from_str(&text).expect("a list of cards");
        for c in cards {
            let word = |k: &str| c[k].as_str().unwrap_or_default().to_string();
            let mut text = word("oracle_text");
            for face in c["card_faces"].as_array().into_iter().flatten() {
                text.push('\n');
                text.push_str(face["oracle_text"].as_str().unwrap_or_default());
            }
            let name = word("name");
            if registry::card_named(&name).is_some() && seen.insert(name.clone()) {
                let types = word("type_line");
                out.push(Printed { name, text, types });
            }
        }
    }
    out
}

/// Whether a permanent can be there from the start: what it asks or gets as
/// it enters would have to be said too.
fn may_be_there(c: &Printed) -> bool {
    let asks = [
        "enters with",
        "As this",
        "as it enters",
        "enters tapped unless",
        "Read ahead",
        "Devour",
        "enters as a copy",
        "enter as a copy",
        "enter with",
        "daybound",
        "Daybound",
    ];
    let odd = [
        "Aura", "Saga", "Battle", "Class", "Case", "Room", "Instant", "Sorcery", "Land",
    ];
    !asks.iter().any(|a| c.text.contains(a)) && !odd.iter().any(|t| c.types.contains(t))
}

fn position(seed: u64, cards: &[Printed]) -> Value {
    let mut dice = Dice(seed.wrapping_mul(0x5851_F42D_4C95_7F2D));
    let mut deck: Vec<Printed> = cards.to_vec();
    dice.shuffle(&mut deck);
    let basics = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    let mut scenario = Scenario::new().turn(5).active_player(SEATS[0]).seed(seed);
    let mut seats = vec![];
    for (i, p) in SEATS.into_iter().enumerate() {
        let mut there: Vec<Printed> = vec![];
        while there.len() < 4 {
            let at = deck
                .iter()
                .position(may_be_there)
                .expect("a set has permanents");
            there.push(deck.remove(at));
        }
        let mut take = |n: usize| deck.drain(..n).collect::<Vec<_>>();
        let (hand, library, graveyard) = (take(5 - i), take(8), take(3));
        let card = |c: &str| registry::card_named(c).expect("a known card");
        for name in basics
            .iter()
            .map(|b| b.to_string())
            .chain(there.iter().map(|c| c.name.clone()))
        {
            scenario = scenario.permanent(p, card(&name));
        }
        for c in &hand {
            scenario = scenario.card_in_hand(p, card(&c.name));
        }
        for c in &library {
            scenario = scenario.card_in_library(p, card(&c.name));
        }
        for c in &graveyard {
            scenario = scenario.card_in_graveyard(p, card(&c.name));
        }
        let names = |all: &[Printed]| all.iter().map(|c| c.name.clone()).collect::<Vec<_>>();
        let battlefield: Vec<String> = basics
            .iter()
            .map(|b| b.to_string())
            .chain(names(&there))
            .collect();
        seats.push(json!({
            "life": 20, "battlefield": battlefield, "hand": names(&hand),
            "library": names(&library), "graveyard": names(&graveyard),
        }));
    }
    let mut s = scenario.step(Step::PrecombatMain).build();
    for id in s.battlefield.clone() {
        s.object_mut(id).expect("just placed").summoning_sick = false;
    }
    let mut game = Game {
        s,
        dice,
        answers: vec![],
    };
    let start = game.table();
    let steps = game.play();
    json!({ "id": seed, "turn": 5, "seats": seats, "start": start, "steps": steps })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [count, seed, sets @ ..] = &args[..] else {
        eprintln!("usage: random_positions <count> <first seed> <data/sets/xxx.json>...");
        std::process::exit(2);
    };
    let (count, seed): (u64, u64) = (
        count.parse().expect("a count"),
        seed.parse().expect("a seed"),
    );
    mtg_engine::cards::compiled_cards();
    let cards = cards_of(sets);
    eprintln!("{} cards", cards.len());
    // Some cards' definitions nest deeply.
    let games = std::thread::Builder::new().stack_size(64 << 20);
    let games = games.spawn(move || {
        for seed in seed..seed + count {
            match catch_unwind(AssertUnwindSafe(|| position(seed, &cards))) {
                Ok(p) => println!("{p}"),
                Err(_) => eprintln!("{seed}: a panic"),
            }
        }
    });
    games.expect("a thread").join().expect("panics are caught");
}
