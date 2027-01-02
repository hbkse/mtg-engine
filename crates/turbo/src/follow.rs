//! A game that the main engine runs, for a person, with this engine's game
//! beside it for a player that thinks on it.
//!
//! The person answers the main engine, and may do all that it allows. Each of
//! their moves is made here as well (`Follows`), and what this engine would
//! have decided itself is taken from there: the mana abilities used, the
//! mana spent, how damage is divided, the order of triggers. The other
//! player chooses here, and their move is made there. Before every choice the
//! two are compared (`Both::step`), so a difference is an error, never a
//! wrong game.
use crate::both::{Both, Chooser, Same};
use crate::cards::{Makes, Modes, Table};
use crate::mana::Paid;
use crate::play::{ByHand, Choice, Game};
use crate::state::{For, PLAYER, Pending, State, Tgt, Way};
use mtg_engine_core::action::{AdditionalCost, AlternativeCost, CardToPlay, Payment};
use mtg_engine_core::object::AttackTarget;
use mtg_engine_core::state::EffectChoice;
use mtg_engine_core::target::Target;
use mtg_engine_core::{
    Ability, ApplyFlags, Decision, GameAction, GameState, ManaType, ObjectId, PlayerId, apply,
    queries,
};

/// Why a move of the person's wasn't made.
#[derive(Debug)]
pub enum Not {
    /// The rules don't allow it: nothing has changed.
    Allowed(String),
    /// It was made in the real game, but this engine can't follow it.
    Followed(String),
}

pub struct Follow<'a> {
    pub both: Both<'a>,
    person: PlayerId,
    /// The real game, while `both` waits for the rest of what the person says.
    ahead: Option<GameState>,
}

impl<'a> Follow<'a> {
    /// `g` and `s` are the same game, and `g` stops where there's one option.
    pub fn new(mut g: Game<'a>, s: GameState, person: PlayerId) -> Follow<'a> {
        g.divides = Some(person.0);
        let mut both = Both::new(g, s);
        both.person = Some(person);
        Follow {
            both,
            person,
            ahead: None,
        }
    }

    /// From the real game once both have kept their hands. `card` has the
    /// place of a card in `table`, by its name; `seed`, for what is random
    /// from here on.
    pub fn begin(
        table: &'a Table,
        s: GameState,
        card: impl Fn(&str) -> Option<u16>,
        person: PlayerId,
        seed: u64,
    ) -> Result<Follow<'a>, String> {
        let mut all = [vec![], vec![]];
        for (p, all) in all.iter_mut().enumerate() {
            let them = &s.players[p];
            // The top card last.
            for id in them.library.iter().rev().chain(them.hand.iter().rev()) {
                let name = &s.object(*id).ok_or("a card is missing")?.card.name;
                all.push(card(name).ok_or_else(|| format!("{name} isn't known"))?);
            }
        }
        let kept = [0, 1].map(|p| s.players[p].hand.len());
        let first = s.turn.active_player.0;
        let mut here = State::with_hands(table, [&all[0], &all[1]], first, kept);
        here.rng = seed | 1;
        Ok(Follow::new(Game::new(table, here, true), s, person))
    }

    /// The real game.
    pub fn state(&self) -> &GameState {
        self.ahead.as_ref().unwrap_or(&self.both.s)
    }

    /// Whom it waits for; nobody once it's over.
    pub fn waits_for(&self) -> Option<PlayerId> {
        queries::acting(self.state()).map(|a| a.decided_by)
    }

    /// The other player's next move, chosen by `by`.
    pub fn play(&mut self, by: &mut dyn Chooser) -> Result<(), String> {
        let made = self.both.made;
        if self.unasked()
            && let Some(acting) = queries::acting(self.state())
        {
            let player = acting.player;
            let no = GameAction::ChooseOption { player, option: 0 };
            if let Ok(next) = apply(self.state(), no, &ApplyFlags::default())
                && self.both.skip(next)
            {
                return Ok(());
            }
        }
        // Some choices are asked here alone, with one answer.
        for _ in 0..200 {
            if !self.both.step(by)? || self.both.made > made {
                self.both.shuffled();
                self.both.name_all()?;
                return Ok(());
            }
        }
        Err("it asks on and on".into())
    }

    /// The person does `a`.
    pub fn act(&mut self, a: GameAction) -> Result<(), Not> {
        if !queries::may_send(self.state(), self.person, &a) {
            return Err(Not::Allowed("it isn't theirs to do".into()));
        }
        let next = apply(self.state(), a.clone(), &ApplyFlags::default())
            .map_err(|e| Not::Allowed(e.to_string()))?;
        if matches!(a, GameAction::Concede { .. }) {
            self.both.s = next;
            self.ahead = None;
            return Ok(());
        }
        if self.unasked() && self.both.skip(next.clone()) {
            return Ok(());
        }
        let part = self.is_part(&next);
        self.both.given.push_back(a);
        self.ahead = Some(next);
        if part {
            return Ok(());
        }
        let done = self.follow();
        self.both.g.by_hand = None;
        self.both.given.clear();
        match done {
            Ok(()) => {
                self.ahead = None;
                Ok(())
            }
            Err(e) => Err(Not::Followed(e)),
        }
    }

    /// Whether the real game waits for an answer to what this engine doesn't
    /// ask, which has gone on to where someone has priority. No answer that
    /// does something can be followed then, but one that changes nothing can:
    /// a game needn't end there.
    fn unasked(&self) -> bool {
        self.ahead.is_none()
            && self.both.given.is_empty()
            && self.both.g.s.pending == Pending::Priority
            && matches!(self.state().pending, Some(Decision::EffectChoice { .. }))
    }

    /// Whether more is asked before this engine has all it asks for at once.
    fn is_part(&self, next: &GameState) -> bool {
        let person = |p: &PlayerId| next.decides_for(*p) == self.person;
        match (&next.pending, self.both.g.s.pending) {
            (Some(Decision::AssignCombatDamage { player, .. }), Pending::Damage(..)) => {
                person(player)
            }
            (Some(Decision::TriggerMode { player, .. }), Pending::TriggerMode) => {
                let g = &self.both.g;
                let item = g.s.triggers[0];
                let card = &g.table.cards[item.card as usize];
                let sets = &card.triggered[item.number as usize].sets;
                let most = sets.iter().map(|s| s.len()).max().unwrap_or(1);
                person(player) && self.both.given.len() + 1 < most
            }
            _ => false,
        }
    }

    fn follow(&mut self) -> Result<(), String> {
        let a = self.both.given[0].clone();
        if self.makes_mana(&a)? {
            return Ok(());
        }
        let mut by = Follows {
            said: self.both.given.iter().cloned().collect(),
            unsaid: None,
            numbers: self.numbers(&a),
        };
        let next = self.ahead.as_ref().unwrap();
        self.both.g.by_hand = match &a {
            GameAction::CastSpell { payment, .. }
            | GameAction::ActivateAbility { payment, .. }
            | GameAction::PayCost {
                payment: Some(payment),
                ..
            } => Some(self.by_hand(payment, next)?),
            _ => None,
        };
        for _ in 0..200 {
            let on = self.both.step(&mut by)?;
            if let Some(what) = by.unsaid {
                return Err(what);
            }
            if self.both.given.is_empty() || !on {
                self.both.shuffled();
                self.both.name_all()?;
                return Ok(());
            }
        }
        Err("it asks on and on".into())
    }

    /// Puts the triggered abilities that went on the stack together in
    /// another order (603.3b): `order` has the places on the stack that the
    /// entries at `from..` come from.
    pub fn order_triggers(&mut self, from: usize, order: &[usize]) -> Result<(), Not> {
        let s = &mut self.both.s;
        let batch = |i: usize| {
            let of = s.stack.get(i)?;
            of.trigger_batch.filter(|_| of.controller == self.person)
        };
        let first = batch(from);
        let mut sorted = order.to_vec();
        sorted.sort();
        if first.is_none()
            || self.ahead.is_some()
            || !s.pending_triggers.is_empty()
            || !order.iter().all(|i| batch(*i) == first)
            || sorted != (from..from + order.len()).collect::<Vec<_>>()
        {
            return Err(Not::Allowed("they didn't trigger together".into()));
        }
        let was = s.stack.clone();
        let items = self.both.g.s.stack;
        for (k, i) in order.iter().enumerate() {
            s.stack[from + k] = was[*i].clone();
            self.both.g.s.stack.at[from + k] = items.at[*i];
        }
        Ok(())
    }

    /// If `a` is a mana ability used by itself, does it here too.
    fn makes_mana(&mut self, a: &GameAction) -> Result<bool, String> {
        let GameAction::ActivateAbility {
            source,
            ability,
            mana_choice,
            payment,
            ..
        } = a
        else {
            return Ok(false);
        };
        let theirs = self.both.s.abilities_of(*source);
        if !matches!(theirs.get(*ability), Some(Ability::Activated(a)) if a.mana_ability) {
            return Ok(false);
        }
        let same = &self.both.same;
        let i = same.slot.get(source).copied();
        let i = i.ok_or_else(|| format!("{source:?} isn't known here"))?;
        // Those that do more are listed here like any other.
        let odd = |c: &Choice| {
            let Choice::Activate(of, k) = c else {
                return false;
            };
            *of == i && self.both.place(&self.both.g, i, *k, same) == *ability
        };
        if self.both.g.options.iter().any(odd) {
            return Ok(false);
        }
        let x = self.used(i, *ability, *mana_choice);
        let x = x.ok_or_else(|| format!("{source:?} makes no mana here"))?;
        let next = self.ahead.as_ref().unwrap();
        let mut by = self.by_hand(payment, next)?;
        by.paid.clear();
        self.both.g.make_mana(x, &by);
        self.both.s = next.clone();
        self.both.made += 1;
        self.both.given.clear();
        self.both.name_all()?;
        Ok(true)
    }

    /// The mana ability of `i` that is at `index` on the main engine.
    fn used(&self, i: u8, index: usize, choice: Option<ManaType>) -> Option<Paid> {
        let ways = self.both.g.makes(i);
        let way = ways.into_iter().find(|x| {
            self.both
                .mana_place(&self.both.g, &self.both.g.s, x, &self.both.same)
                == index
        });
        let mut x = way?;
        let a = &self.both.g.table.cards[x.holder as usize].mana[x.ability as usize];
        if let (Makes::One(..), Some(c)) = (a.makes, choice) {
            x.color = color(c);
        }
        Some(x)
    }

    /// The mana abilities `payment` names, and the mana left in `next`.
    fn by_hand(&self, payment: &Payment, next: &GameState) -> Result<ByHand, String> {
        let mut paid = vec![];
        for x in &payment.mana_sources {
            let slot = self.both.same.slot.get(&x.source).copied();
            let used = slot.and_then(|i| self.used(i, x.ability, x.mana_choice));
            paid.push(used.ok_or_else(|| format!("no such mana ability here: {x:?}"))?);
        }
        for c in &payment.additional {
            if let AdditionalCost::Convoke(ids) = c {
                paid.extend(ids.iter().map(|id| Paid::convoked(self.both.same.slot[id])));
            }
        }
        let units = &next.players[self.person.0 as usize].mana_pool.units;
        let mut by = ByHand {
            paid,
            pool: [0; 6],
            kept: [0; 6],
        };
        for u in units {
            let to = match u.restriction {
                None => &mut by.pool,
                Some(_) => &mut by.kept,
            };
            to[color(u.kind) as usize] += 1;
        }
        Ok(by)
    }

    /// The numbers of a payment as something resolves: how much mana it
    /// takes, for {X}.
    fn numbers(&self, a: &GameAction) -> i32 {
        let GameAction::PayCost {
            payment: Some(payment),
            ..
        } = a
        else {
            return 0;
        };
        let p = self.person.0 as usize;
        let Ok(by) = self.by_hand(payment, self.ahead.as_ref().unwrap()) else {
            return 0;
        };
        let made: i32 = by.paid.iter().map(|x| x.n as i32).sum();
        let sum = |x: &[u8; 6]| x.iter().map(|n| *n as i32).sum::<i32>();
        let s = &self.both.g.s;
        sum(&s.pool[p]) + sum(&s.kept[p].1) + made - sum(&by.pool) - sum(&by.kept)
    }
}

pub(crate) fn color(c: ManaType) -> u8 {
    match c {
        ManaType::White => 0,
        ManaType::Blue => 1,
        ManaType::Black => 2,
        ManaType::Red => 3,
        ManaType::Green => 4,
        ManaType::Colorless => 5,
    }
}

/// Answers this engine's questions with what was done on the main one.
struct Follows {
    said: Vec<GameAction>,
    /// Something here has no answer in that.
    unsaid: Option<String>,
    /// How much mana was paid.
    numbers: i32,
}

impl Chooser for Follows {
    fn choose(&mut self, both: &Both) -> Choice {
        let g = &both.g;
        let does = g.s.pending == Pending::Priority
            && !matches!(self.said[0], GameAction::PassPriority { .. });
        if let [only] = g.options[..]
            && !does
        {
            return only;
        }
        let pick = &g.s.pick;
        if g.s.pending == Pending::Pick
            && pick.min == pick.max
            && pick.from.count_ones() == pick.max as u32
        {
            // All of them, which isn't always asked there. If it is, the order
            // they're named in may matter, as on top of a library.
            let said = self.answer(both).filter(|c| g.options.contains(c));
            return said.unwrap_or(g.options[0]);
        }
        match self.answer(both) {
            Some(c) if g.options.contains(&c) => c,
            // A name or a type that isn't offered here will do.
            Some(c @ Choice::Number(_)) if matches!(g.s.pending, Pending::EnterChoice(_)) => c,
            c => {
                self.unsaid.get_or_insert_with(|| {
                    format!(
                        "no answer to {:?} ({:?} of {:?}) in {:?}",
                        g.s.pending, c, g.options, self.said
                    )
                });
                g.options[0]
            }
        }
    }

    fn divides(&mut self, both: &Both, attacker: ObjectId) -> Option<Vec<(u8, i32)>> {
        let is = |id: &ObjectId| both.same.slot.get(id).copied();
        let blocks = |id: &ObjectId| {
            let of = both.same.slot.get(&attacker);
            is(id).filter(|b| of.is_some_and(|a| both.g.s.obj(*b).blocking == *a))
        };
        // The main engine asks about one after another, in its own order.
        let mut s = both.s.clone();
        for a in &self.said {
            let asked = match &s.pending {
                Some(Decision::AssignCombatDamage { attacker, .. }) => *attacker,
                _ => return None,
            };
            if asked == attacker
                && let GameAction::AssignCombatDamage { assignment, .. } = a
            {
                let part = |x: &mtg_engine_core::action::DamageAssignment| {
                    let to = match x.target {
                        Target::Object(id) => blocks(&id).unwrap_or(PLAYER),
                        _ => PLAYER,
                    };
                    (to, x.amount as i32)
                };
                return Some(assignment.iter().map(part).collect());
            }
            s = apply(&s, a.clone(), &ApplyFlags::default()).ok()?;
        }
        None
    }
}

impl Follows {
    /// The part of what was done that answers what this engine asks now.
    fn answer(&self, both: &Both) -> Option<Choice> {
        let (g, same) = (&both.g, &both.same);
        let slot = |id: &ObjectId| slot(both, same, id);
        let yes = |yes: bool| Some(if yes { Choice::Yes } else { Choice::No });
        let target = |targets: &[Target], n: u8| {
            let item = match g.s.pending {
                Pending::TriggerTarget(_) => &g.s.triggers[0],
                Pending::Retarget(at, _) => &g.s.stack[at as usize],
                _ => &g.s.casting,
            };
            // "Up to two": here one is left out only after the others.
            let word = |n: usize| {
                let more = |k: &usize| g.spec(item, *k as u8).is_some_and(|x| x.same_word);
                (0..=n).rev().find(|k| !more(k))
            };
            let alike = |k: &usize| word(*k) == word(n as usize);
            let of = (0..targets.len()).filter(alike);
            let before = of.clone().filter(|k| *k < n as usize).count();
            let mut real = of.filter(|k| targets[*k] != Target::Unchosen);
            let want = real.nth(before).map_or(Target::Unchosen, |k| targets[k]);
            let is = |c: &&Choice| matches!(c, Choice::Target(t) if both.name(*t, same) == want);
            let found = g.options.iter().find(is).copied();
            found.or((want == Target::Unchosen).then_some(Choice::Target(Tgt::None)))
        };
        // The next of those to pick, or no more.
        let pick = |objects: &[ObjectId]| {
            let slots: Vec<u8> = objects.iter().filter_map(slot).collect();
            let mut left = slots.into_iter().map(Choice::Take);
            Some(
                left.find(|c| {
                    let taken = |x: &u8| Choice::Take(*x) == *c;
                    g.options.contains(c) && !g.s.pick.taken.iter().any(taken)
                })
                .unwrap_or(Choice::Done),
            )
        };
        let action = self.said.first()?;
        match (g.s.pending, action) {
            (Pending::Priority, GameAction::PassPriority { .. }) => Some(Choice::Pass),
            (
                Pending::Priority,
                GameAction::PlayLand {
                    card: CardToPlay::Object(id),
                    ..
                },
            ) => Some(Choice::Land(slot(id)?)),
            (
                Pending::Priority | Pending::CastFree,
                GameAction::CastSpell {
                    card: CardToPlay::Object(id),
                    payment,
                    ..
                },
            ) => {
                let i = slot(id)?;
                let flash = payment.additional.contains(&AdditionalCost::FlashSurcharge);
                let ways: &[Way] = match payment.alternative {
                    None | Some(AlternativeCost::Overload) if flash => &[Way::Flash],
                    None | Some(AlternativeCost::Overload) => &[Way::Cost, Way::Graveyard],
                    Some(AlternativeCost::Flashback) => &[Way::Flashback, Way::GivenFlashback],
                    Some(AlternativeCost::WithoutPayingManaCost) => &[Way::Free],
                    _ => &[Way::Alternative],
                };
                let casts = ways.iter().map(|w| Choice::Cast(i, *w));
                let known = casts.into_iter().find(|c| g.options.contains(c));
                // Or the only way there is.
                let mut any =
                    (g.options.iter()).filter(|c| matches!(c, Choice::Cast(x, _) if *x == i));
                known.or_else(|| any.next().copied().filter(|_| any.next().is_none()))
            }
            (
                Pending::Priority,
                GameAction::ActivateAbility {
                    source, ability, ..
                },
            ) => {
                let from = slot(source)?;
                let is = |c: &&Choice| matches!(c, Choice::Activate(i, k) if *i == from && both.place(g, *i, *k, same) == *ability);
                g.options.iter().find(is).copied()
            }
            (Pending::CastFree, GameAction::ChooseOption { .. }) => Some(Choice::Done),
            (
                pending,
                GameAction::CastSpell {
                    payment,
                    targets,
                    x,
                    mode,
                    ..
                }
                | GameAction::ActivateAbility {
                    payment,
                    targets,
                    x,
                    mode,
                    ..
                },
            ) => {
                let modes: &[usize] = match action {
                    GameAction::CastSpell { modes, .. } => modes,
                    _ => &[],
                };
                let paid = &payment.additional;
                match pending {
                    Pending::Kick => {
                        yes((paid.iter()).any(|c| matches!(c, AdditionalCost::Kicker { .. })))
                    }
                    Pending::X(_) => Some(Choice::Number(*x as u16)),
                    Pending::Mode => {
                        let card = &g.table.cards[g.s.casting.card as usize];
                        let life = paid.contains(&AdditionalCost::PayLife);
                        let n = match card.mode_kind {
                            Modes::Own if !card.sets.is_empty() => {
                                let mut want: Vec<usize> = modes.to_vec();
                                want.extend(mode);
                                want.sort();
                                card.sets.iter().position(|set| {
                                    let mut set: Vec<usize> =
                                        set.iter().map(|k| *k as usize).collect();
                                    set.sort();
                                    set == want
                                })?
                            }
                            Modes::Own => mode.or(modes.first().copied())?,
                            Modes::Costs => (card.mode_prices.iter())
                                .position(|price| (price.life > 0) == life)?,
                            Modes::Life => payment.phyrexian_life as usize,
                            Modes::Overload => {
                                (payment.alternative == Some(AlternativeCost::Overload)) as usize
                            }
                        };
                        Some(Choice::Number(n as u16))
                    }
                    Pending::SacrificeOrPay => yes(paid.iter().any(|c| {
                        matches!(
                            c,
                            AdditionalCost::Sacrifice(_)
                                | AdditionalCost::Behold(_)
                                | AdditionalCost::Discard(_)
                                | AdditionalCost::Exile(_)
                                | AdditionalCost::Return(_)
                        )
                    })),
                    Pending::Target(n) => target(targets, n),
                    Pending::Pick => {
                        let casualty = g.picks_casualty();
                        let mut ids = vec![];
                        for c in paid {
                            match (g.s.pick.why, c) {
                                (For::SacrificeCost, AdditionalCost::Casualty(id)) if casualty => {
                                    ids.push(*id)
                                }
                                (For::SacrificeCost, AdditionalCost::Sacrifice(id))
                                    if !casualty =>
                                {
                                    ids.push(*id)
                                }
                                (
                                    For::ExileCost,
                                    AdditionalCost::Exile(id) | AdditionalCost::Return(id),
                                )
                                | (For::DiscardCost, AdditionalCost::Discard(id)) => ids.push(*id),
                                (For::TapCost | For::CrewCost, AdditionalCost::Tap(all)) => {
                                    ids.extend(all)
                                }
                                (For::CounterCost, AdditionalCost::RemoveCountersOfKind(each)) => {
                                    // As many of each as there are counters.
                                    for (id, _, _) in each {
                                        let i = slot(id)?;
                                        let of = each.iter().filter(|x| x.0 == *id);
                                        let want: u32 = of.map(|x| x.2).sum();
                                        let taken = g.s.pick.taken.iter().filter(|x| **x == i);
                                        if (taken.count() as u32) < want {
                                            return Some(Choice::Take(i));
                                        }
                                    }
                                    return Some(Choice::Done);
                                }
                                _ => {}
                            }
                        }
                        pick(&ids)
                    }
                    _ => None,
                }
            }
            (
                Pending::TriggerTarget(n) | Pending::Retarget(_, n),
                GameAction::ChooseTargets { targets, .. },
            ) => target(targets, n),
            (Pending::TriggerMode, GameAction::ChooseOption { .. }) => {
                let item = g.s.triggers[0];
                let card = &g.table.cards[item.card as usize];
                let sets = &card.triggered[item.number as usize].sets;
                let none = match &both.s.pending {
                    Some(Decision::TriggerMode { choose_none, .. }) => *choose_none,
                    _ => None,
                };
                let mut said = vec![];
                for a in &self.said {
                    if let GameAction::ChooseOption { option, .. } = a
                        && Some(*option) != none
                    {
                        said.push(*option);
                    }
                }
                if said.is_empty() {
                    return Some(Choice::Done);
                }
                if sets.is_empty() {
                    return Some(Choice::Number(said[0] as u16));
                }
                said.sort();
                let is = |set: &Vec<usize>| *set == said;
                let sets = sets.iter().map(|set| {
                    let mut set: Vec<usize> = set.iter().map(|k| *k as usize).collect();
                    set.sort();
                    set
                });
                Some(Choice::Number(
                    sets.collect::<Vec<_>>().iter().position(is)? as u16,
                ))
            }
            (Pending::Attack(i), GameAction::DeclareAttackers { attackers, .. }) => {
                let id = same.id[&i];
                match attackers.iter().find(|a| a.attacker == id) {
                    None => Some(Choice::No),
                    Some(a) => match a.target {
                        AttackTarget::Player(_) => Some(Choice::Attack(PLAYER)),
                        AttackTarget::Planeswalker(w) => Some(Choice::Attack(slot(&w)?)),
                        _ => None,
                    },
                }
            }
            (Pending::Block(i), GameAction::DeclareBlockers { blockers, .. }) => {
                let id = same.id[&i];
                match blockers.iter().find(|b| b.blocker == id) {
                    None => Some(Choice::No),
                    Some(b) => Some(Choice::Block(slot(&b.attacker)?)),
                }
            }
            // As many as they say, of whatever kinds.
            (Pending::Pick, GameAction::ChooseOption { option, .. }) => {
                let Some(Decision::EffectChoice {
                    choice: EffectChoice::RemoveCounters { options, .. },
                    ..
                }) = &both.s.pending
                else {
                    return None;
                };
                let want: u32 = options.get(*option)?.iter().map(|x| x.1).sum();
                match (g.s.pick.taken.len() as u32) < want {
                    true => Some(Choice::Take(g.s.pick.from.trailing_zeros() as u8)),
                    false => Some(Choice::Done),
                }
            }
            (Pending::Pick, GameAction::ChooseObjects { objects, .. }) => pick(objects),
            (Pending::Pick, GameAction::ChooseTargets { targets, .. }) => {
                let objects = targets.iter().filter_map(|t| match t {
                    Target::Object(id) => Some(*id),
                    _ => None,
                });
                pick(&objects.collect::<Vec<_>>())
            }
            (
                Pending::Scry(k, _) | Pending::Surveil(k, _),
                GameAction::ChooseObjects { objects, .. },
            ) => {
                let library = &g.s.library[g.s.player as usize];
                let i = library[library.len() - 1 - k as usize];
                // Those named don't stay on top.
                yes(!objects.contains(same.id.get(&i)?))
            }
            (Pending::Enchant(_), GameAction::ChooseObjects { objects, .. }) => {
                Some(Choice::Take(slot(objects.first()?)?))
            }
            (Pending::Begin(i), GameAction::ChooseObjects { objects, .. }) => {
                yes(objects.contains(&same.id[&i]))
            }
            (Pending::Pay, GameAction::ChooseObjects { objects, .. }) => yes(!objects.is_empty()),
            (Pending::Pay, GameAction::PayCost { payment, .. }) => {
                let price = g.asked_price()?;
                match (payment, price.mana.x) {
                    (None, _) => Some(Choice::No),
                    (_, 0) => Some(Choice::Yes),
                    (_, x) => {
                        let n = (self.numbers - price.mana.total as i32).max(0) / x as i32;
                        Some(Choice::Number(n as u16))
                    }
                }
            }
            (Pending::May, GameAction::ChooseOption { option, .. }) => yes(*option == 1),
            (Pending::Pile | Pending::Top(_), GameAction::ChooseOption { option, .. }) => {
                yes(*option == 0)
            }
            (Pending::EnterChoice(_), GameAction::ChooseOption { option, .. }) => {
                if g.options.contains(&Choice::Yes) {
                    return yes(*option == 1);
                }
                Some(Choice::Number(*option as u16))
            }
            (Pending::EnterChoice(_), GameAction::ChooseName { name, .. }) => {
                let known = g.table.name_id(name);
                let kind = g.table.subtype_names.iter().position(|x| x == name);
                let creature = matches!(
                    &both.s.pending,
                    Some(Decision::EnterChoice {
                        kind: mtg_engine_core::ability::EnterChoiceKind::CreatureType,
                        ..
                    }) | Some(Decision::EffectChoice {
                        choice: EffectChoice::CreatureType,
                        ..
                    })
                );
                match creature {
                    true => Some(Choice::Number(kind? as u16)),
                    false => Some(Choice::Number(known)),
                }
            }
            (Pending::Branch(_), GameAction::ChooseOption { option, .. }) => {
                Some(Choice::Number(*option as u16))
            }
            _ => None,
        }
    }
}

/// The slot of an object of the main engine's; of a copy it made of a card to
/// cast, that card's.
fn slot(both: &Both, same: &Same, id: &ObjectId) -> Option<u8> {
    let known = same.slot.get(id).copied();
    known.or_else(|| match &both.s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::CastOneOfCopies {
                    copies, originals, ..
                },
            ..
        }) => {
            let k = copies.iter().position(|x| x == id)?;
            same.slot.get(&originals[k]).copied()
        }
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) if copy == id => both.g.options.iter().find_map(|c| match c {
            Choice::Cast(i, _) => Some(*i),
            _ => None,
        }),
        _ => None,
    })
}
