//! Asking a player something in the middle of an action, from anywhere in the
//! engine ([`ask`]).
//!
//! The first time through nobody has answered: the question is noted, the
//! rest of the action is thrown away, and the state asks it
//! (`GameState::pending`, with the action in `GameState::under_way`). The
//! answer runs the action again from the state it was taken in, with the
//! answers so far, and the same `ask` returns it. An action does the same
//! each time (`state.rng` included), so the questions come in the same
//! order.

use crate::action::GameAction;
use crate::error::InvalidAction;
use crate::i18n::{Message, msg};
use crate::ids::ObjectId;
use crate::shared::Shared;
use crate::state::{ActionUnderWay, Asking, Decision, GameState};

/// The game a player sees while a question is pending.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Shown {
    /// As before the action: a choice made before an event happens (rules
    /// 614.1a, 616.1).
    BeforeTheAction,
    /// As it is now, in the middle of the action.
    Now,
}

/// What `read` makes of the answer to `question` (or it refuses it: then the
/// answer isn't taken), or `None` when it's still to be asked: the caller
/// then stops or goes on as if nothing were chosen, and what it does is
/// thrown away. Questions met after that one aren't asked yet.
pub(crate) fn ask<T>(
    s: &mut GameState,
    question: Decision,
    shown: Shown,
    read: impl FnOnce(&mut GameState, &GameAction) -> Result<T, InvalidAction>,
) -> Option<T> {
    if stopped(s) || s.asking.supposing {
        return None;
    }
    if let Some((asked, answer)) = s.asking.answers.get(s.asking.used) {
        debug_assert_eq!(asked, &question, "an action asks the same questions again");
        let answer = answer.clone();
        s.asking.used += 1;
        match read(s, &answer) {
            Ok(_) if stopped(s) => {}
            Ok(read) => return Some(read),
            // After another question, nothing is refused yet.
            Err(_) if stopped(s) => {}
            // Not an answer to this question at all.
            Err(InvalidAction::NoDecisionPending) => {
                s.asking.refused = Some(InvalidAction::DecisionPending {
                    decision: Box::new(question.clone()),
                });
            }
            Err(e) => s.asking.refused = Some(e),
        }
        s.pending = Some(question);
        return None;
    }
    let shown = match shown {
        Shown::BeforeTheAction => None,
        Shown::Now => Some(Box::new(as_shown(s))),
    };
    s.pending = Some(question.clone());
    s.asking.question = Some((question, shown));
    None
}

/// The game in the middle of an action, as it's shown: without what's kept
/// only while the action is carried out (those fields aren't saved).
fn as_shown(s: &GameState) -> GameState {
    GameState {
        asking: Asking::default(),
        asked_by: s.resolving.clone().map(Box::new),
        resolving: None,
        casting_targets: None,
        paid_for: None,
        playing_by: None,
        crafting: None,
        sacrificing: None,
        surveilling: None,
        arrivals: vec![],
        static_prevented: vec![],
        prevented_at_once: vec![],
        before_departures: Default::default(),
        replacement_order: vec![],
        ..s.clone()
    }
}

/// Asks the pending decision now, and each one its answer leads to, and
/// does what the answers say (`engine::answer_asked`). Returns whether
/// they're all answered; if not, the caller stops.
pub(crate) fn decide(s: &mut GameState) -> bool {
    while let Some(question) = s.pending.clone() {
        let answered = ask(s, question.clone(), Shown::Now, |s, answer| {
            super::answer_asked(s, question, answer)
        });
        if answered.is_none() {
            return false;
        }
    }
    !stopped(s)
}

/// The answer to a question answered 1 for yes, 0 for no.
pub(crate) fn yes_or_no(answer: &GameAction) -> Result<bool, InvalidAction> {
    match answer {
        GameAction::ChooseOption { option, .. } if *option <= 1 => Ok(*option == 1),
        _ => Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-choose-option-range", max = 1),
        }),
    }
}

/// The one of `options` the answer names by its index.
pub(crate) fn option_of<T: Copy>(options: &[T], answer: &GameAction) -> Result<T, InvalidAction> {
    let named = match answer {
        GameAction::ChooseOption { option, .. } => options.get(*option).copied(),
        _ => None,
    };
    named.ok_or_else(|| InvalidAction::InvalidChoice {
        reason: msg!(
            "errors-choose-option-range",
            max = options.len().saturating_sub(1)
        ),
    })
}

/// A copy of `s` to try something on: nobody is asked there.
pub(crate) fn trial(s: &GameState) -> GameState {
    GameState {
        asking: Asking {
            supposing: true,
            ..Asking::default()
        },
        ..s.clone()
    }
}

/// The answer to a question about the order of all of `cards`.
pub(crate) fn in_order(
    cards: &[ObjectId],
    answer: &GameAction,
) -> Result<Vec<ObjectId>, InvalidAction> {
    let sorted = |ids: &[ObjectId]| {
        let mut ids = ids.to_vec();
        ids.sort();
        ids
    };
    match answer {
        GameAction::ChooseObjects { objects, .. } if sorted(objects) == sorted(cards) => {
            Ok(objects.clone())
        }
        _ => Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-order-all-cards"),
        }),
    }
}

/// Whether the action met a question still to be asked, or an answer it
/// refuses: what it does from here on is thrown away, so it needn't do it.
pub(crate) fn stopped(s: &GameState) -> bool {
    s.asking.question.is_some() || s.asking.refused.is_some() || s.asking.rewound
}

/// Whether `action`, which failed, may only have failed for want of an
/// answer: it met a question first, and an answer to it lets it go on. Of
/// more answers than can be tried, one may.
pub(super) fn may_go_on(start: &GameState, action: &GameAction, next: &GameState) -> bool {
    let Some((question, _)) = &next.asking.question else {
        return false;
    };
    let asked = finished(start, action.clone(), next.clone(), 0, true);
    let Some(crate::queries::Request {
        asked: crate::queries::Asked::Option { options, .. },
        ..
    }) = crate::queries::request(&asked)
    else {
        return true;
    };
    let player = question.player();
    (0..options.len()).any(|option| {
        let mut start = start.clone();
        start.asking.answers = next.asking.answers.clone();
        let answer = GameAction::ChooseOption { player, option };
        start.asking.answers.push((question.clone(), answer));
        super::run_action(&start, action.clone(), true).is_ok()
    })
}

/// Rule 734.1: the game before the spell that `action`, taken in `start`,
/// was casting was proposed: before the action, or, when casting it answered
/// a question asked in the middle of the action, with that one asked again.
pub(super) fn rewound(start: &GameState, action: GameAction) -> Result<GameState, InvalidAction> {
    let mut back = start.clone();
    let cast =
        |(_, answer): &(Decision, GameAction)| matches!(answer, GameAction::CastSpell { .. });
    if let Some(proposed) = start.asking.answers.iter().rposition(cast) {
        back.asking.answers.truncate(proposed);
        return super::run_action(&back, action, true);
    }
    back.asking = Asking::default();
    back.replacement_choices.clear();
    back.log = Default::default();
    Ok(back)
}

/// Takes the first `count` entries off the log.
fn drop_first(log: &mut Shared<Vec<Message>>, count: usize) {
    if count >= log.len() {
        *log = Default::default();
    } else if count > 0 {
        log.drain(..count);
    }
}

/// `next`, what `action` made of `start`: done, or, when it met a question,
/// the state asking it. `logged`: how long the log was when it began.
pub(super) fn finished(
    start: &GameState,
    action: GameAction,
    mut next: GameState,
    logged: usize,
    fresh: bool,
) -> GameState {
    let asking = std::mem::take(&mut next.asking);
    let Some((question, shown)) = asking.question else {
        debug_assert_eq!(asking.used, asking.answers.len(), "every answer was used");
        drop_first(&mut next.log, asking.logged);
        return next;
    };
    // A question asked before the action does anything shows what the player
    // saw last, when it asked one in its middle already.
    let given = match &shown {
        Some(now) => now.log.len() - logged,
        None => asking.logged,
    };
    let mut under_way = ActionUnderWay {
        action,
        from: None,
        pending: None,
        priority: None,
        answers: asking.answers,
        logged: given,
    };
    let mut asked = match shown.or(asking.shown) {
        Some(shown) => {
            under_way.from = Some(Box::new(GameState {
                asking: Asking::default(),
                card_table: Default::default(),
                ..start.clone()
            }));
            let mut asked = *shown;
            drop_first(&mut asked.log, asking.logged);
            asked.priority = None;
            asked
        }
        None => {
            let mut asked = start.clone();
            if fresh {
                asked.replacement_choices.clear();
                asked.log = Default::default();
            }
            under_way.pending = asked.pending.take();
            under_way.priority = asked.priority.take();
            asked
        }
    };
    asked.asking = Asking::default();
    show(&mut asked, &question);
    asked.pending = Some(question);
    asked.under_way = Some(Box::new(under_way));
    asked
}

/// Rules 401.4 / 404.3: the owner sees the cards they order.
fn show(s: &mut GameState, question: &Decision) {
    if let Decision::OrderLibraryCards { player, cards, .. }
    | Decision::OrderGraveyardCards { player, cards, .. } = question
    {
        crate::visibility::show(
            s,
            cards,
            Some(*player),
            crate::visibility::RevealEnds::Effect,
        );
    }
}

/// When `state` asks a question of the action under way, and `action`
/// answers it: the state to run that action again from, with the answer, and
/// that action; `None` when `action` isn't such an answer.
pub(super) fn answered(
    state: &GameState,
    action: &GameAction,
) -> Result<Option<(GameState, GameAction)>, InvalidAction> {
    let (Some(under_way), Some(question)) = (&state.under_way, &state.pending) else {
        return Ok(None);
    };
    if matches!(action, GameAction::Concede { .. }) {
        return Ok(None);
    }
    let (player, expected) = (action.player(), question.player());
    if player != expected {
        return Err(InvalidAction::WrongPlayer { player, expected });
    }
    // Rule 616.1e: an order given with the answer is for the replacement
    // effects of the action under way.
    let (action, order) = match action {
        GameAction::WithReplacementOrder {
            action,
            replacement_order,
        } => (&**action, replacement_order.as_slice()),
        action => (action, &[][..]),
    };
    let mut start = match &under_way.from {
        // The game's cards are those it holds now: some may have been added
        // for the answer (`InvalidAction::MissingCards`).
        Some(from) => GameState {
            card_table: state.card_table.clone(),
            ..(**from).clone()
        },
        None => GameState {
            pending: under_way.pending.clone(),
            priority: under_way.priority,
            under_way: None,
            asked_by: None,
            ..state.clone()
        },
    };
    start.asking.answers = under_way.answers.clone();
    start.asking.logged = under_way.logged;
    if under_way.from.is_some() {
        start.asking.shown = Some(Box::new(GameState {
            under_way: None,
            log: Default::default(),
            ..state.clone()
        }));
    }
    start.asking.answers.push((
        question.clone(),
        action.clone().without_trailing_unchosen_targets(),
    ));
    let (doing, mut orders) = match under_way.action.clone() {
        GameAction::WithReplacementOrder {
            action,
            replacement_order,
        } => (*action, replacement_order),
        action => (action, vec![]),
    };
    orders.retain(|o| order.iter().all(|new| new.choice != o.choice));
    orders.extend_from_slice(order);
    Ok(Some((start, doing.replacement_order(orders))))
}
