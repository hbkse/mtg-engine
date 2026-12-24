//! Clash (keyword action 701.30).
//!
//! Rule 701.30a: to clash, a player reveals the top card of their library
//! and may then put it on the bottom. 701.30b: "clash with an opponent"
//! means "choose an opponent; you and that opponent each clash" (in a
//! two-player game, the opponent). 701.30c: the clashing players reveal at
//! the same time, then decide in APNAP order where to put their cards.
//! 701.30d: a player wins if their card's mana value is greater than every
//! other card revealed in the clash.
//!
//! How it's built: `Effect::Clash` reveals both top cards, asks each player
//! in APNAP order with `EffectChoice::TopOrBottom { clash: true }` (option
//! 0 leaves the card on top, 1 puts it on the bottom; the libraries are
//! separate, so moving each card as it's decided is moving them together),
//! then records `GameEvent::Clashed` for each clashing player, with the
//! amount 1 for the winner. Everything else reads that event:
//! - "If you win" later in the same resolution: [`Condition::won_clash`]
//!   (the resolution's events, `Window::ThisResolution`), or, inside "if
//!   you win, repeat this process", [`Condition::won_clash_this_process`]
//!   (`Window::ThisProcess`, the current pass of an `Effect::RepeatWhile`).
//! - "Whenever you clash" / "whenever you clash and win" ([`Trigger::clashes`]),
//!   which trigger once the clash ends, whoever began it, and "if you won"
//!   in such an ability ([`Condition::won_triggering_clash`], the event's
//!   amount).
//!
//! The clash moves nothing the surrounding instructions refer to
//! ("those creatures" after a clash, Gilt-Leaf Ambush).

use crate::ability::{Trigger, Who};
use crate::effect::{Amount, Condition, Effect};
use crate::event::{EventFilter, EventKind, EventPredicate, Window};

impl Effect {
    /// "Clash with an opponent" (rule 701.30b).
    pub fn clash() -> Effect {
        Effect::Clash
    }
}

/// Rule 701.30d: `who` won a clash.
fn clash_won(who: Who) -> EventFilter {
    EventFilter::new(EventKind::Clashed)
        .by(who)
        .with(EventPredicate::AmountAtLeast(1))
}

impl Condition {
    /// "If you win" after "clash with an opponent" (rule 701.30d): you won
    /// a clash while this spell or ability has been resolving.
    pub fn won_clash() -> Condition {
        Condition::Happened {
            event: clash_won(Who::You),
            window: Window::ThisResolution,
        }
    }

    /// "If you win, repeat this process" (rule 701.30d, 608.2c): you won
    /// the clash of this pass of the `Effect::RepeatWhile` process.
    pub fn won_clash_this_process() -> Condition {
        Condition::Happened {
            event: clash_won(Who::You),
            window: Window::ThisProcess,
        }
    }

    /// "If you won" in a "whenever you clash" ability (rule 701.30d): the
    /// clash it triggered on was won (the event's amount).
    pub fn won_triggering_clash() -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::EventAmount,
            n: 1,
        }
    }
}

impl Trigger {
    /// "Whenever [who] clash[es]" (rule 701.30), or with `and_win` "whenever
    /// [who] clash[es] and win[s]" (701.30d): once the clash ends, whoever
    /// began it. The player is `PlayerRef::Triggering`.
    pub fn clashes(who: Who, and_win: bool) -> Trigger {
        Trigger::On(if and_win {
            clash_won(who)
        } else {
            EventFilter::new(EventKind::Clashed).by(who)
        })
    }
}
