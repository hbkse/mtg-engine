//! What a spell would do if it resolved right now
//! (`Condition::WouldResolvingCause`): it's resolved on a copy of the game,
//! once for each way the choices and random picks in it could go. Something
//! "would" happen when it happens in all of them, so not when it takes a
//! choice, a payment not made or a coin's luck.

use crate::action::{AdditionalCost, ApplyFlags, GameAction, Payment};
use crate::engine::asker::Asker;
use crate::event::EventFilter;
use crate::ids::{ObjectId, PlayerId};
use crate::queries::{Asked, CostChoice, CostChoiceKind, DivisionAnswer};
use crate::stack::StackSource;
use crate::state::GameState;
use crate::target::Target;

/// One way the resolution could go: the random picks, then the answers.
struct Way {
    picks: Vec<u64>,
    answers: Vec<GameAction>,
}

/// Whether `spell`, if it resolved now, would make an event matching
/// `filter` happen, however the choices and random picks come out. Only the
/// resolution counts: not what triggers on it, which is still to resolve,
/// but for a state-based action the filter must say so
/// (`EventPredicate::CauseControlledBy`).
pub(crate) fn resolving_would_cause(
    s: &GameState,
    spell: ObjectId,
    filter: &EventFilter,
    asker: Asker,
) -> bool {
    let Some(about_to) = about_to_resolve(s, spell) else {
        return false;
    };
    let before = s.history.this_turn.len();
    let mut ways = vec![Way {
        picks: vec![],
        answers: vec![],
    }];
    while let Some(way) = ways.pop() {
        let Some(after) = follow(&about_to, &way) else {
            // Not a legal answer: this isn't a way it could go.
            continue;
        };
        // A pick this way came to for the first time came out as 0: the
        // others are ways of their own.
        let outcomes = after.rng.outcomes();
        for (at, ways_to_go) in outcomes.iter().enumerate().skip(way.picks.len()) {
            for pick in 1..*ways_to_go {
                let mut picks = way.picks.clone();
                picks.resize(at, 0);
                picks.push(pick);
                ways.push(Way {
                    picks,
                    answers: way.answers.clone(),
                });
            }
        }
        if crate::engine::history::happened_from(&after, before, filter, asker) {
            continue;
        }
        let answers = answers(&after);
        if answers.is_empty() {
            return false;
        }
        let mut picks = way.picks;
        picks.resize(outcomes.len().max(picks.len()), 0);
        for answer in answers {
            let mut answers = way.answers.clone();
            answers.push(answer);
            ways.push(Way {
                picks: picks.clone(),
                answers,
            });
        }
    }
    true
}

/// The game with `spell` on top of the stack and one pass left before it
/// resolves.
fn about_to_resolve(s: &GameState, spell: ObjectId) -> Option<GameState> {
    let at = s
        .stack
        .iter()
        .position(|e| e.source == StackSource::Spell(spell))?;
    let mut now = GameState {
        asking: Default::default(),
        under_way: None,
        asked_by: None,
        pending: None,
        resolving: None,
        paused_resolution: None,
        pending_triggers: Default::default(),
        held_triggers: Default::default(),
        priority: Some(s.turn.active_player),
        consecutive_passes: s.players_in_game().count() - 1,
        ..s.clone()
    };
    let entry = now.stack.remove(at);
    now.stack.push(entry);
    Some(now)
}

/// The game after `way`, as far as its answers go; `None` when one of them
/// isn't legal.
fn follow(about_to: &GameState, way: &Way) -> Option<GameState> {
    let mut s = about_to.clone();
    s.rng.follow(way.picks.clone());
    let pass = GameAction::PassPriority {
        player: s.priority?,
    };
    for action in std::iter::once(&pass).chain(&way.answers) {
        s = super::apply_with(&s, action.clone(), &ApplyFlags::NONE).ok()?;
    }
    Some(s)
}

/// Every answer to the pending question, those that turn something down
/// last (they're looked at first); none when nothing is asked, or it's a
/// question only the turn itself asks. Some may not be legal.
fn answers(s: &GameState) -> Vec<GameAction> {
    let (Some(asked), Some(player)) = (
        crate::queries::asked(s),
        s.pending.as_ref().map(|d| d.player()),
    ) else {
        return vec![];
    };
    let option = |option| GameAction::ChooseOption { player, option };
    let objects = |objects| GameAction::ChooseObjects { player, objects };
    let aimed = |targets| GameAction::ChooseTargets { player, targets };
    let mut out: Vec<GameAction> = match asked {
        Asked::Objects {
            from,
            min,
            max,
            or_none,
            ordered,
            ..
        } => {
            let mut sets = subsets(&from, min, max);
            if ordered {
                sets = sets.iter().flat_map(|set| orders(set)).collect();
            }
            if or_none && min > 0 {
                sets.insert(0, vec![]);
            }
            sets.into_iter().map(objects).collect()
        }
        Asked::Option { options, .. } => options.into_iter().map(option).collect(),
        Asked::Several { labels } => (1..1 << labels.len()).map(option).collect(),
        Asked::Name { names, .. } => names
            .into_iter()
            .map(|name| GameAction::ChooseName { player, name })
            .collect(),
        // The cards in the game: naming another is like naming one that has
        // nothing to do with the spell.
        Asked::CardName { .. } => {
            let mut names: Vec<String> = s.objects.values().map(|o| o.card.name.clone()).collect();
            names.sort();
            names.dedup();
            names
                .into_iter()
                .map(|name| GameAction::ChooseName { player, name })
                .collect()
        }
        Asked::Number {
            min, max, or_zero, ..
        } => {
            // With no maximum, one past every mana value in the game: a
            // greater number does the same.
            let max = max.unwrap_or_else(|| {
                let highest = s.objects.values().map(|o| o.card.mana_value()).max();
                min.max(highest.unwrap_or(0)) + 1
            });
            let zero = (or_zero && min > 0).then_some(0);
            zero.into_iter()
                .chain(min..=max)
                .map(|n| option(n as usize))
                .collect()
        }
        Asked::Division {
            among,
            amount,
            answer,
        } => divisions(&among, amount)
            .into_iter()
            .map(|named| match answer {
                DivisionAnswer::Targets => aimed(named),
                DivisionAnswer::Objects => objects(
                    named
                        .into_iter()
                        .filter_map(|t| match t {
                            Target::Object(id) => Some(id),
                            Target::Player(_) | Target::Unchosen => None,
                        })
                        .collect(),
                ),
            })
            .collect(),
        Asked::AnyOf { among } => subsets(&among, 0, among.len())
            .into_iter()
            .map(aimed)
            .collect(),
        // Rule 707.10c: a copy's targets, which nothing resolves here.
        Asked::Targets { keep, .. } => keep.map(aimed).into_iter().collect(),
        Asked::Payment {
            costs,
            any_number_of_times,
            ..
        } => payments(s, player, &costs, any_number_of_times.into()),
        Asked::Play { may_decline, .. }
        | Asked::ManaAbility {
            may_stop: may_decline,
            ..
        } => may_decline.then(|| option(0)).into_iter().collect(),
        Asked::Mulligan { .. }
        | Asked::Attackers
        | Asked::Blockers { .. }
        | Asked::CombatDamage { .. } => vec![],
    };
    out.reverse();
    out
}

/// Not paying, and paying with mana found for it and each choice of what
/// else it takes.
fn payments(s: &GameState, player: PlayerId, costs: &[CostChoice], times: u32) -> Vec<GameAction> {
    let pay = |payment| GameAction::PayCost { player, payment };
    let mut named: Vec<Vec<AdditionalCost>> = vec![vec![]];
    for cost in costs {
        let each = |of: fn(ObjectId) -> AdditionalCost| -> Vec<Vec<AdditionalCost>> {
            subsets(&cost.candidates, cost.count, cost.count)
                .into_iter()
                .map(|set| set.into_iter().map(of).collect())
                .collect()
        };
        let ways = match cost.kind {
            CostChoiceKind::Sacrifice => each(AdditionalCost::Sacrifice),
            CostChoiceKind::Discard => each(AdditionalCost::Discard),
            CostChoiceKind::Exile => each(AdditionalCost::Exile),
            // Rule 701.59a: the whole graveyard is evidence enough if any
            // of it is.
            CostChoiceKind::CollectEvidence => vec![vec![AdditionalCost::CollectEvidence(
                cost.candidates.clone(),
            )]],
            // What a resolution asks for besides these only helps pay mana.
            _ => vec![vec![]],
        };
        named = named
            .iter()
            .flat_map(|before| ways.iter().map(|w| [&before[..], &w[..]].concat()))
            .collect();
    }
    named
        .into_iter()
        .filter_map(|additional| {
            let action = pay(Some(Payment {
                additional,
                times,
                ..Payment::default()
            }));
            crate::queries::auto_payment(s, &action).ok()
        })
        .chain([pay(None)])
        .collect()
}

/// The subsets of `of` with `min` to `max` elements.
fn subsets<T: Copy>(of: &[T], min: usize, max: usize) -> Vec<Vec<T>> {
    let Some((first, rest)) = of.split_first() else {
        return if min == 0 { vec![vec![]] } else { vec![] };
    };
    if min > of.len() {
        return vec![];
    }
    let mut out = subsets(rest, min, max);
    if max > 0 {
        let with = subsets(rest, min.saturating_sub(1), max - 1);
        out.extend(with.into_iter().map(|mut set| {
            set.insert(0, *first);
            set
        }));
    }
    out
}

/// Every order of `of`.
fn orders<T: Copy>(of: &[T]) -> Vec<Vec<T>> {
    if of.is_empty() {
        return vec![vec![]];
    }
    (0..of.len())
        .flat_map(|i| {
            let mut rest = of.to_vec();
            let first = rest.remove(i);
            orders(&rest).into_iter().map(move |mut order| {
                order.insert(0, first);
                order
            })
        })
        .collect()
}

/// Every way to name some of `among` `amount` times in all, each at most as
/// often as listed with it.
fn divisions(among: &[(Target, u32)], amount: u32) -> Vec<Vec<Target>> {
    let Some(((target, most), rest)) = among.split_first() else {
        return if amount == 0 { vec![vec![]] } else { vec![] };
    };
    (0..=amount.min(*most))
        .flat_map(|n| {
            divisions(rest, amount - n).into_iter().map(move |after| {
                std::iter::repeat_n(*target, n as usize)
                    .chain(after)
                    .collect()
            })
        })
        .collect()
}
