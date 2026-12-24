//! Rolling dice (rule 706).
//!
//! Rules implemented: 706.1 (one die, or several at once), 706.1a (an
//! N-sided die, equally likely outcomes 1 to N, from the game's random
//! number generator), 706.2 (the natural result, then the modifiers: the
//! result, of each die), 706.3 / 706.3a / 706.3b (a results table: the row
//! each result falls in happens, as part of the same ability), 706.3c
//! ("roll again": the same dice, modifiers and table), 706.4 (no table: the
//! text says how the results are used), 706.6 (an ignored roll never
//! happened: no trigger, no effect).
//!
//! Built as `Effect::RollDie(DieRoll)` (`Effect::roll_die(sides, rows)`,
//! `Effect::roll_dice(count, sides)` for several at once,
//! `.die_modifier(..)`, `.die_result_at_most(..)`,
//! `.die_result_at_least(..)`, `.ignoring_lowest_roll()`) and
//! `Effect::RollAgain`. Whoever performs the instruction rolls
//! (`Effect::performed_by`). "The result", and "the total
//! of those results" of several dice, is its number: with no table,
//! `roll.named("result")`, then `Amount::named("result")`. "Roll two dN and
//! choose one result" is `Effect::roll_and_choose`, which names that result
//! and the other one. "Roll a dN" as a cost is `Cost::RollDie`, its result
//! the ability's X.
//!
//! Each roll kept is a `GameEvent::DieRolled` (those of one instruction
//! happen at the same time); how many of an ability's results were even, or a
//! 6, is `Amount::dice_rolled(..)`. "Whenever you roll one or
//! more dice" is `Trigger::rolls_dice(who)` (once for the dice one
//! instruction rolls, 603.2c), "whenever you roll a natural 20"
//! `Trigger::rolls_natural(who, 20)`, and "whenever you roll a die's highest
//! natural result" `Trigger::rolls_highest_natural(who)`. "If you would roll one or more dice,
//! instead roll that many dice plus one and ignore the lowest roll" is
//! `StaticAbility::RollExtraDieIgnoringLowest`.

use serde::{Deserialize, Serialize};

use crate::ability::{Cost, StaticAbility, Trigger, Who};
use crate::effect::{Amount, Effect, PlayerRef};
use crate::event::{EventFilter, EventKind, EventPredicate, GameEvent, Window};
use crate::i18n::msg;
use crate::ids::PlayerId;
use crate::name::Name;
use crate::state::{GameState, Outcome, ResolutionContext};

/// "Roll [`count`] d`sides` [and add / subtract `modifier`]" with its
/// results table (rules 706.1-706.3). With no row for the result, its number
/// (`Amount::named`) is the result, the total of the results of several
/// dice.
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct DieRoll {
    /// Rule 706.1a: the die's number of sides.
    pub sides: u32,
    /// Rule 706.1: how many of these dice are rolled at once, computed as
    /// they're rolled ("roll X six-sided dice"); one when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<Amount>,
    /// Rule 706.6: "and ignore the lower roll": how many of the lowest rolls
    /// are ignored.
    #[serde(default, skip_serializing_if = "crate::event::is_zero_usize")]
    pub ignored: usize,
    /// "... and choose one result" (rule 706.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose: Option<ChosenResult>,
    /// Rule 706.2: added to the natural result ("subtract the number of
    /// cards in your hand": a negative amount), computed as it's rolled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifier: Option<Amount>,
    /// Rule 706.3a: the results table, each row "if the result is in this
    /// range, [effect]".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub results: Vec<DieResult>,
}

/// "Choose one result" (rules 706.4, 608.2d: whoever rolled chooses, among
/// the rolls not ignored): the names what follows reads the results by.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct ChosenResult {
    /// "That result".
    pub that: Name,
    /// "The other result" (the total of the others, of more than two).
    pub other: Name,
}

/// A row of a results table (rule 706.3a): "N", "N1–N2" or "N+"; a missing
/// end is unbounded ("0 or less").
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct DieResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<i32>,
    pub effect: Effect,
}

impl DieResult {
    fn covers(&self, result: i32) -> bool {
        self.min.is_none_or(|m| result >= m) && self.max.is_none_or(|m| result <= m)
    }
}

impl Effect {
    /// "Roll a d`sides`" with a results table, each row `(min, max,
    /// effect)` inclusive (rules 706.1, 706.3a).
    pub fn roll_die(sides: u32, rows: Vec<(i32, i32, Effect)>) -> Effect {
        Effect::RollDie(Box::new(DieRoll {
            sides,
            count: None,
            ignored: 0,
            choose: None,
            modifier: None,
            results: rows
                .into_iter()
                .map(|(min, max, effect)| DieResult {
                    min: Some(min),
                    max: Some(max),
                    effect,
                })
                .collect(),
        }))
    }
    /// "Roll [count] [sides]-sided dice" (rules 706.1, 706.4): all of them
    /// at once, with no results table.
    pub fn roll_dice(count: Amount, sides: u32) -> Effect {
        let mut roll = Effect::roll_die(sides, vec![]);
        if let Effect::RollDie(r) = &mut roll {
            r.count = Some(count);
        }
        roll
    }
    /// "Roll `count` d`sides` and choose one result" (rule 706.4): the
    /// chosen one is `Amount::named(that)` for what follows, the other
    /// `Amount::named(other)`.
    pub fn roll_and_choose(
        count: i32,
        sides: u32,
        that: impl Into<Name>,
        other: impl Into<Name>,
    ) -> Effect {
        let mut roll = Effect::roll_dice(Amount::Fixed(count), sides);
        if let Effect::RollDie(r) = &mut roll {
            r.choose = Some(ChosenResult {
                that: that.into(),
                other: other.into(),
            });
        }
        roll
    }
    /// "... and ignore the lower roll" / "the lowest roll" (rule 706.6), on
    /// a `RollDie`.
    pub fn ignoring_lowest_roll(mut self) -> Effect {
        if let Effect::RollDie(r) = &mut self {
            r.ignored += 1;
        }
        self
    }
    /// "... and add / subtract [amount]" (rule 706.2), on a `RollDie`.
    pub fn die_modifier(mut self, amount: Amount) -> Effect {
        if let Effect::RollDie(r) = &mut self {
            r.modifier = Some(amount);
        }
        self
    }
    /// "If the result is `max` or less, [effect]" (rule 706.3a), on a
    /// `RollDie`.
    pub fn die_result_at_most(mut self, max: i32, effect: Effect) -> Effect {
        if let Effect::RollDie(r) = &mut self {
            r.results.push(DieResult {
                min: None,
                max: Some(max),
                effect,
            });
        }
        self
    }
}

impl Effect {
    /// "`min`+ | [effect]" (rule 706.3a), on a `RollDie`: a result of `min`
    /// or more.
    pub fn die_result_at_least(mut self, min: i32, effect: Effect) -> Effect {
        if let Effect::RollDie(r) = &mut self {
            r.results.push(DieResult {
                min: Some(min),
                max: None,
                effect,
            });
        }
        self
    }
}

impl EventFilter {
    /// "[who] roll(s) one or more dice" (rule 706): `GameEvent::DieRolled`.
    pub fn rolled_dice(who: Who) -> Self {
        EventFilter::new(EventKind::DieRolled).by(who)
    }
}

impl Amount {
    /// "For each [even] result", "you rolled 6 [N times]" (rule 706.4): the
    /// number of dice "you" rolled as this spell or ability resolves whose
    /// roll matches all of `results` (`EventPredicate::AmountEven`, or
    /// `AmountAtLeast` and `AmountAtMost`, of the result, 706.2; or
    /// `NaturalResult`).
    pub fn dice_rolled(results: Vec<EventPredicate>) -> Amount {
        Amount::CountEvents {
            event: results
                .into_iter()
                .fold(EventFilter::rolled_dice(Who::You), EventFilter::with),
            window: Window::ThisResolution,
        }
    }
}

impl Trigger {
    /// "Whenever [who] roll(s) one or more dice" (rules 706, 603.2c): once
    /// for the dice one instruction rolls; `Amount::EventAmount` is the
    /// highest result.
    pub fn rolls_dice(who: Who) -> Trigger {
        Trigger::OneOrMore(EventFilter::rolled_dice(who))
    }
    /// "Whenever [who] roll(s) a natural `n`" (rule 706.2): once for each
    /// die whose natural result is `n`.
    pub fn rolls_natural(who: Who, n: u32) -> Trigger {
        Trigger::On(EventFilter::rolled_dice(who).with(EventPredicate::NaturalResult(n)))
    }
    /// "Whenever [who] roll(s) a die's highest natural result" (rules
    /// 706.1a, 706.2: N on a dN): once for each die that shows it.
    pub fn rolls_highest_natural(who: Who) -> Trigger {
        Trigger::On(EventFilter::rolled_dice(who).with(EventPredicate::HighestNaturalResult))
    }
}

/// Rule 706.6: how many extra dice `player` rolls, ignoring that many of
/// the lowest ("instead roll that many dice plus one and ignore the lowest
/// roll", once for each such effect, 616.1).
fn extra_dice(s: &GameState, player: PlayerId) -> usize {
    crate::engine::replacement::static_effects(s, None)
        .into_iter()
        .filter(|(src, _, st)| {
            matches!(st, StaticAbility::RollExtraDieIgnoringLowest { who }
                if GameState::who_ok(*who, player, src.controller))
        })
        .count()
}

/// `player` rolls `count` d`sides` at once (rules 706.1, 706.2), ignoring
/// the `ignored` lowest (706.6: as if never rolled): records the kept rolls,
/// simultaneous events (603.2c), and gives their results.
fn roll_dice(
    s: &mut GameState,
    player: PlayerId,
    sides: u32,
    count: usize,
    ignored: usize,
    modifier: i32,
) -> Vec<i32> {
    // Rule 614.1a: only "if you would roll one or more dice".
    let extra = if count == 0 { 0 } else { extra_dice(s, player) };
    let mut naturals: Vec<u32> = (0..count + extra)
        .map(|_| s.rng.number(sides as u64) as u32 + 1)
        .collect();
    // Which of several tied for the lowest is ignored makes no difference:
    // the same number on the same kind of die.
    for _ in 0..ignored + extra {
        if let Some(i) = (0..naturals.len()).min_by_key(|i| naturals[*i]) {
            let natural = naturals.remove(i);
            s.log(msg!(
                "log-die-roll-ignored",
                player = s.player_arg(player),
                natural = natural
            ));
        }
    }
    let mut results = vec![];
    for natural in naturals {
        let result = natural as i32 + modifier;
        s.log(msg!(
            "log-die-rolled",
            player = s.player_arg(player),
            sides = sides,
            natural = natural,
            result = result
        ));
        crate::engine::triggers::fire(
            s,
            GameEvent::DieRolled {
                player,
                sides,
                natural,
                result,
            },
        );
        results.push(result);
    }
    results
}

/// Rule 706.1: how many dice the instruction says to roll, now.
pub(crate) fn dice(s: &GameState, ctx: &ResolutionContext, die: &DieRoll) -> usize {
    die.count.as_ref().map_or(1, |n| {
        crate::engine::resolve::amount(s, ctx, n).max(0) as usize
    })
}

/// Whoever performs the instruction (rule 608.2c) rolls the dice, all at
/// once (706.1, 706.2, 706.6). Returns what follows as part of the
/// instruction, if anything: the choice of a result (706.4), or the effect
/// of the table row each result falls in (706.3a), in the order they were
/// rolled. With none, the total of the results is the instruction's number.
pub(crate) fn roll(s: &mut GameState, ctx: &mut ResolutionContext, die: &DieRoll) -> Vec<Effect> {
    let player = ctx.performer.unwrap_or(ctx.controller);
    let count = dice(s, ctx, die);
    // Rule 706.2: the same modifiers for each die.
    let modifier = die
        .modifier
        .as_ref()
        .map_or(0, |m| crate::engine::resolve::amount(s, ctx, m));
    let results = roll_dice(s, player, die.sides, count, die.ignored, modifier);
    let total: i32 = results.iter().sum();
    if let Some(names) = die.choose {
        let mut options: Vec<Effect> = vec![];
        for that in results {
            let keep = Effect::KeepResult {
                that,
                other: total - that,
                names,
            };
            if !options.contains(&keep) {
                options.push(keep);
            }
        }
        return vec![Effect::ChosenBy {
            chooser: PlayerRef::Specific(player),
            effect: Box::new(Effect::ChoiceOf(options)),
        }];
    }
    let rows: Vec<Effect> = results
        .iter()
        .filter_map(|result| die.results.iter().find(|r| r.covers(*result)))
        .map(|r| r.effect.clone())
        .collect();
    if die.results.is_empty() {
        ctx.last_count = Some(total);
    }
    rows
}

/// `Effect::KeepResult`: "that result" and "the other result" are these.
pub(crate) fn keep(ctx: &mut ResolutionContext, that: i32, other: i32, names: ChosenResult) {
    for (name, count) in [(names.that, that), (names.other, other)] {
        let outcome = Outcome {
            count,
            ..Outcome::default()
        };
        ctx.call(name, outcome);
    }
}

/// `Cost::RollDie` (rules 118.3, 706.1): `player` rolls the die to pay it.
pub(crate) fn roll_as_cost(s: &mut GameState, player: PlayerId, sides: u32) {
    roll_dice(s, player, sides, 1, 0, 0);
}

/// "Roll a dN: ... X, where X is the result" (rule 107.3c: the text defines
/// X): the result of the die rolled to pay `costs`, whose payment began at
/// `since` in the turn's history; `None` with no such cost.
pub(crate) fn result_paid(s: &GameState, costs: &[Cost], since: usize) -> Option<u32> {
    if !costs.iter().any(|c| matches!(c, Cost::RollDie { .. })) {
        return None;
    }
    s.history
        .this_turn
        .since(since)
        .iter()
        .rev()
        .find_map(|e| match e {
            GameEvent::DieRolled { result, .. } => Some((*result).max(0) as u32),
            _ => None,
        })
}
