//! Rolling dice (rule 706).
//!
//! Rules implemented: 706.1 (one die, or several at once), 706.1a (an
//! N-sided die, equally likely outcomes 1 to N, from the game's random
//! number generator), 706.2 (the natural result, then the modifiers: the
//! result, of each die), 706.3 / 706.3a / 706.3b (a results table: the row
//! each result falls in happens, as part of the same ability), 706.3c
//! ("roll again": the same dice, modifiers and table), 706.4 (no table: the
//! text says how the results are used), 706.6 (an ignored roll never
//! happened: no trigger, no effect), 706.8 / 706.8a / 706.8b (results stored
//! on a permanent, and rerolled), 706.5 ("rolled doubles", from
//! `Amount::DifferentAmounts`).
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
//! `Trigger::rolls_natural(who, 20)`, "whenever you roll a die's highest
//! natural result" `Trigger::rolls_highest_natural(who)`, and "whenever you
//! roll a die" / "roll a 6" `Trigger::rolls_a_die(who, ..)`. "If you would
//! roll one or more dice, instead roll that many dice plus one and ignore the
//! lowest roll" is `StaticAbility::RollExtraDie`.
//!
//! What changes a result once the dice are rolled is a
//! `StaticAbility::ChangesRolls`: "instead roll them and you may exchange one
//! result with this creature's base power or base toughness" (part of the
//! roll, 614.1a), then "after you roll a die, you may [cost]. If you do,
//! increase or decrease the result by 1" (706.2a-b), each effect once for a
//! die. The player sees every result and picks one change at a time
//! (`Decision::DiceRolled`). "The result" everywhere is what's left.

use serde::{Deserialize, Serialize};

use crate::ability::{Cost, StaticAbility, Trigger, Who};
use crate::effect::{Amount, Effect, PlayerRef};
use crate::engine::ask::{Shown, ask, option_of, stopped};
use crate::engine::casting::AbilityPayKind;
use crate::engine::costs::{CostFor, CostPayer};
use crate::event::{EventFilter, EventKind, EventPredicate, GameEvent, Window};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::state::{
    ContinuousEffectKind, Decision, Duration, GameState, Outcome, ResolutionContext,
};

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
    /// Rule 706.8a: "... and store those results on it": on the source.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stored: bool,
}

/// Rule 706.8a: a result stored on a permanent: the kind of die, and the
/// result (its value). The abilities that store and that read them are linked
/// (706.8c): no card has two pairs of them.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
pub struct StoredResult {
    pub sides: u32,
    pub value: i32,
}

/// Rule 706.6: which roll "roll that many dice plus one and ignore [one]"
/// ignores.
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum IgnoredRoll {
    /// "... and ignore the lowest roll".
    #[default]
    Lowest,
    /// "... and you choose one of those rolls to ignore": the effect's
    /// controller, once they're rolled.
    Chosen,
}

/// What a `StaticAbility::ChangesRolls` lets its controller do to the result
/// of a die.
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
pub enum RollChange {
    /// "Exchange one result with this creature's base power or base
    /// toughness" (rules 614.1a, 701.12a, 208.4b), of all the dice one
    /// instruction rolls; the new base power or toughness lasts while it's
    /// on the battlefield.
    ExchangeWithBasePowerOrToughness,
    /// "Increase or decrease the result by N" (rule 706.2), of each die.
    IncreaseOrDecrease(u32),
}

/// What a player may answer to `Decision::DiceRolled`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum RollOption {
    /// Leave the results as they are.
    Keep,
    /// Rule 706.6: ignore the roll that shows this.
    Ignore { result: i32 },
    /// Rule 706.8b: reroll a stored result with this value.
    Reroll { result: StoredResult },
    /// Rule 706.2: `source`'s ability makes `result` this instead.
    Change {
        source: ObjectId,
        result: i32,
        to: i32,
    },
    /// Rule 701.12a: `source`'s base power or, with `toughness`, its base
    /// toughness becomes `result`, and the result what that was.
    Exchange {
        source: ObjectId,
        result: i32,
        to: i32,
        toughness: bool,
    },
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
            stored: false,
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
    /// "... and store those results on it" (rule 706.8a), on a `RollDie`:
    /// on the source of the ability.
    pub fn storing_results(mut self) -> Effect {
        if let Effect::RollDie(r) = &mut self {
            r.stored = true;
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
    /// "For each different result" (rule 706.4) of the dice "you" rolled as
    /// this spell or ability resolves; 1 for two dice is "you rolled
    /// doubles" (706.5).
    pub fn different_results() -> Amount {
        Amount::DifferentAmounts {
            event: EventFilter::rolled_dice(Who::You),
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
    /// "Whenever [who] roll(s) a die" (rules 706.2, 603.2c): once for each
    /// die whose result matches all of `results` ("a 6", "a 3 or higher":
    /// `EventPredicate::AmountAtLeast` and `AmountAtMost`);
    /// `Amount::EventAmount` is the result.
    pub fn rolls_a_die(who: Who, results: Vec<EventPredicate>) -> Trigger {
        Trigger::On(
            results
                .into_iter()
                .fold(EventFilter::rolled_dice(who), EventFilter::with),
        )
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

/// An effect "if you would roll one or more dice, instead roll that many
/// dice plus one and ignore [one]" that applies to a roll (rule 706.6).
struct ExtraDie {
    source: ObjectId,
    chooser: PlayerId,
    ignoring: IgnoredRoll,
    next_time: bool,
}

/// Those that apply to `player` rolling dice, each once (rule 616.1).
fn extra_dice(s: &GameState, player: PlayerId) -> Vec<ExtraDie> {
    crate::engine::replacement::static_effects(s, None)
        .into_iter()
        .filter_map(|(src, _, st)| match st {
            StaticAbility::RollExtraDie {
                who,
                ignoring,
                next_time,
            } if GameState::who_ok(who, player, src.controller) => Some(ExtraDie {
                source: src.id,
                chooser: src.controller,
                ignoring,
                next_time,
            }),
            _ => None,
        })
        .collect()
}

/// A die rolled: its natural result, and its result (rule 706.2), with the
/// effects that have changed it (by their place in the list `changes` gave).
#[derive(Clone, PartialEq, Eq)]
struct Rolled {
    natural: u32,
    result: i32,
    changed_by: Vec<(ObjectId, usize)>,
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
    if count == 0 {
        return vec![];
    }
    let extra = extra_dice(s, player);
    // Rule 611.2a: "the next time" has come.
    for e in extra.iter().filter(|e| e.next_time) {
        crate::engine::zones::end_granted_player_abilities(s, e.source);
    }
    let mut dice: Vec<Rolled> = (0..count + extra.len())
        .map(|_| s.rng.number(sides as u64) as u32 + 1)
        .map(|natural| Rolled {
            natural,
            result: natural as i32,
            changed_by: vec![],
        })
        .collect();
    // Which of several tied for the lowest is ignored makes no difference:
    // the same number on the same kind of die. Nor does it make one in which
    // order the lowest and a chosen one are ignored.
    let lowest = extra
        .iter()
        .filter(|e| e.ignoring == IgnoredRoll::Lowest)
        .count();
    for _ in 0..ignored + lowest {
        if let Some(i) = (0..dice.len()).min_by_key(|i| dice[*i].natural) {
            ignore(s, player, &mut dice, i);
        }
    }
    for e in extra.iter().filter(|e| e.ignoring == IgnoredRoll::Chosen) {
        let options = different(&dice)
            .into_iter()
            .map(|d| RollOption::Ignore { result: d.result })
            .collect();
        let chosen = choose(s, e.chooser, player, sides, &dice, options);
        let i = match chosen {
            Some(RollOption::Ignore { result }) => dice.iter().position(|d| d.result == result),
            _ => Some(0),
        };
        if let Some(i) = i {
            ignore(s, player, &mut dice, i);
        }
    }
    exchange_results(s, player, sides, &mut dice);
    for die in &mut dice {
        die.result += modifier;
    }
    increase_or_decrease(s, player, sides, &mut dice);
    for die in &dice {
        s.log(msg!(
            "log-die-rolled",
            player = s.player_arg(player),
            sides = sides,
            natural = die.natural,
            result = die.result
        ));
        crate::engine::triggers::fire(
            s,
            GameEvent::DieRolled {
                player,
                sides,
                natural: die.natural,
                result: die.result,
            },
        );
    }
    dice.into_iter().map(|d| d.result).collect()
}

/// Rule 706.6: `dice[i]` is ignored: that roll never happened.
fn ignore(s: &mut GameState, player: PlayerId, dice: &mut Vec<Rolled>, i: usize) {
    let natural = dice.remove(i).natural;
    s.log(msg!(
        "log-die-roll-ignored",
        player = s.player_arg(player),
        natural = natural
    ));
}

/// One of each different die: which of several alike is meant makes no
/// difference.
fn different(dice: &[Rolled]) -> Vec<Rolled> {
    let mut out: Vec<Rolled> = vec![];
    for die in dice {
        if !out.iter().any(|d| d.result == die.result) {
            out.push(die.clone());
        }
    }
    out.sort_by_key(|d| d.result);
    out
}

/// Asks `chooser` for one of `options`, seeing what `player` rolled; with
/// one option there's nothing to ask.
fn choose(
    s: &mut GameState,
    chooser: PlayerId,
    player: PlayerId,
    sides: u32,
    dice: &[Rolled],
    options: Vec<RollOption>,
) -> Option<RollOption> {
    if let [only] = options[..] {
        return Some(only);
    }
    let question = Decision::DiceRolled {
        player: chooser,
        roller: player,
        sides,
        results: dice.iter().map(|d| d.result).collect(),
        options: options.clone(),
    };
    ask(s, question, Shown::Now, |_, answer| {
        option_of(&options, answer)
    })
}

/// The `StaticAbility::ChangesRolls` of what `player` controls that apply to
/// a d`sides`: whose, which of its abilities, the cost and whether it's only
/// once each turn (then not yet done this turn).
fn changes(
    s: &GameState,
    player: PlayerId,
    sides: u32,
) -> Vec<(ObjectId, usize, RollChange, Option<Cost>, bool)> {
    crate::engine::replacement::static_effects(s, None)
        .into_iter()
        .filter_map(|(src, index, st)| match st {
            StaticAbility::ChangesRolls {
                sides: only,
                change,
                cost,
                once_each_turn,
            } if src.controller == player && only.is_none_or(|n| n == sides) => {
                let done = once_each_turn
                    && src
                        .done_once_this_turn
                        .contains(&s.ability_identity(src.id, index));
                (!done).then_some((src.id, index, change, cost, once_each_turn))
            }
            _ => None,
        })
        .collect()
}

/// Rules 614.1a / 701.12a: "instead roll them and you may exchange one
/// result with this creature's base power or base toughness", each such
/// effect once for the dice rolled.
fn exchange_results(s: &mut GameState, player: PlayerId, sides: u32, dice: &mut [Rolled]) {
    let mut used: Vec<(ObjectId, usize)> = vec![];
    loop {
        let mut options = vec![RollOption::Keep];
        let mut by = vec![None];
        for (source, index, change, ..) in changes(s, player, sides) {
            if change != RollChange::ExchangeWithBasePowerOrToughness
                || used.contains(&(source, index))
            {
                continue;
            }
            for (to, toughness) in [
                (crate::layers::base_power(s, source), false),
                (crate::layers::base_toughness(s, source), true),
            ] {
                let Some(to) = to else { continue };
                for die in different(dice).iter().filter(|d| d.result != to) {
                    options.push(RollOption::Exchange {
                        source,
                        result: die.result,
                        to,
                        toughness,
                    });
                    by.push(Some((source, index)));
                }
            }
        }
        let chosen = choose(s, player, player, sides, dice, options.clone());
        let Some(RollOption::Exchange {
            source,
            result,
            to,
            toughness,
        }) = chosen
        else {
            return;
        };
        if let Some(i) = options.iter().position(|o| Some(*o) == chosen) {
            used.extend(by[i]);
        }
        if let Some(die) = dice.iter_mut().find(|d| d.result == result) {
            die.result = to;
        }
        // Rule 613.4b.
        let becomes = crate::effect::CharacteristicChanges {
            set_base_power: (!toughness).then_some(result),
            set_base_toughness: toughness.then_some(result),
            ..Default::default()
        };
        crate::engine::resolve::add_continuous_with(
            s,
            ContinuousEffectKind::Characteristics(becomes),
            vec![source],
            Duration::Permanent,
        );
        s.log(msg!(
            "log-die-result-exchanged",
            player = s.player_arg(player),
            from = result,
            to = to,
            card = s.name_arg(source)
        ));
    }
}

/// Rules 706.2a-b: "after you roll a die, you may [cost]. If you do,
/// increase or decrease the result by N", each such effect once for each
/// die, in the order the player who rolled chooses.
fn increase_or_decrease(s: &mut GameState, player: PlayerId, sides: u32, dice: &mut [Rolled]) {
    loop {
        let mut options = vec![RollOption::Keep];
        let mut by = vec![None];
        for (source, index, change, cost, once) in changes(s, player, sides) {
            let RollChange::IncreaseOrDecrease(n) = change else {
                continue;
            };
            let this = (source, index);
            if !payer(player, source, &Default::default())
                .check(s, cost.as_slice())
                .is_ok()
            {
                continue;
            }
            let free = |d: &&Rolled| !d.changed_by.contains(&this);
            let mut seen = vec![];
            for die in dice.iter().filter(free) {
                if seen.contains(&die.result) {
                    continue;
                }
                seen.push(die.result);
                for to in [die.result + n as i32, die.result - n as i32] {
                    options.push(RollOption::Change {
                        source,
                        result: die.result,
                        to,
                    });
                    by.push(Some((this, cost.clone(), once)));
                }
            }
        }
        let chosen = choose(s, player, player, sides, dice, options.clone());
        let Some(RollOption::Change { source, result, to }) = chosen else {
            return;
        };
        let Some((this, cost, once)) = options
            .iter()
            .position(|o| Some(*o) == chosen)
            .and_then(|i| by[i].clone())
        else {
            return;
        };
        // Rule 706.2a: the cost, then the change.
        let paid = payer(player, source, &Default::default()).pay(s, cost.as_slice());
        if paid.is_err() || stopped(s) {
            return;
        }
        if once {
            let identity = s.ability_identity(source, this.1);
            if let Some(o) = s.object_mut(source) {
                o.done_once_this_turn.push(identity);
            }
        }
        if let Some(die) = dice
            .iter_mut()
            .find(|d| d.result == result && !d.changed_by.contains(&this))
        {
            die.result = to;
            die.changed_by.push(this);
        }
        s.log(msg!(
            "log-die-result-changed",
            player = s.player_arg(player),
            from = result,
            to = to,
            card = s.name_arg(source)
        ));
    }
}

/// Whoever rolled pays an ability of `source`'s cost, with nothing to name.
fn payer(player: PlayerId, source: ObjectId, payment: &crate::action::Payment) -> CostPayer<'_> {
    CostPayer {
        player,
        source,
        payment,
        x: 0,
        kind: AbilityPayKind::default(),
        paying: CostFor::Other,
        life_beside: 0,
        targets: &[],
    }
}

/// Rule 706.8b: "you may reroll any number of [this]'s stored results": the
/// player picks them one at a time, then those dice are rolled, all of one
/// kind at once, and the new results are stored in their place.
pub(crate) fn reroll_stored(s: &mut GameState, ctx: &ResolutionContext) {
    let player = ctx.performer.unwrap_or(ctx.controller);
    let stored = |s: &GameState| {
        s.object(ctx.source)
            .filter(|o| o.is_on_battlefield())
            .map_or(vec![], |o| o.stored_results.clone())
    };
    let mut kept = stored(s);
    let mut rerolled: Vec<StoredResult> = vec![];
    loop {
        let mut different = kept.clone();
        different.sort();
        different.dedup();
        let mut options = vec![RollOption::Keep];
        options.extend(
            different
                .into_iter()
                .map(|result| RollOption::Reroll { result }),
        );
        if options.len() == 1 {
            break;
        }
        let question = Decision::DiceRolled {
            player,
            roller: player,
            sides: kept[0].sides,
            results: kept.iter().map(|r| r.value).collect(),
            options: options.clone(),
        };
        let chosen = ask(s, question, Shown::Now, |_, answer| {
            option_of(&options, answer)
        });
        let Some(RollOption::Reroll { result }) = chosen else {
            break;
        };
        if let Some(i) = kept.iter().position(|r| *r == result) {
            rerolled.push(kept.remove(i));
        }
    }
    let mut kinds: Vec<u32> = rerolled.iter().map(|r| r.sides).collect();
    kinds.sort();
    kinds.dedup();
    if let Some(o) = s.object_mut(ctx.source) {
        o.stored_results = kept;
    }
    for sides in kinds {
        let count = rerolled.iter().filter(|r| r.sides == sides).count();
        let results = roll_dice(s, player, sides, count, 0, 0);
        store(s, ctx, sides, &results);
    }
}

/// Rule 706.8a: the results are stored on the ability's source, if it's
/// still there.
fn store(s: &mut GameState, ctx: &ResolutionContext, sides: u32, results: &[i32]) {
    if let Some(o) = crate::engine::resolve::source_to_note_on(s, ctx.source) {
        o.stored_results
            .extend(results.iter().map(|&value| StoredResult { sides, value }));
    }
}

/// "The greatest number of stored results on it of the same value" (rule
/// 706.8a).
pub(crate) fn most_alike(stored: &[StoredResult]) -> i32 {
    stored
        .iter()
        .map(|r| stored.iter().filter(|o| o.value == r.value).count())
        .max()
        .unwrap_or(0) as i32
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
    if die.stored {
        store(s, ctx, die.sides, &results);
    }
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
