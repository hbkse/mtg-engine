//! Collect evidence (rule 701.59; 701.59a): "To collect evidence N means
//! to exile any number of cards from your graveyard with total mana value N
//! or greater." 701.59b: a player who can't reach N can't choose to.
//!
//! - As a cost (`Cost::CollectEvidence`): an activated ability's ("{T},
//!   Collect evidence 3:"), a spell's additional or optional additional
//!   cost ("As an additional cost to cast this spell, you may collect
//!   evidence 6", 118.8b; "if evidence was collected" is
//!   `Condition::AdditionalCostPaid`, 701.59c), or part of an alternative
//!   cost a static ability allows (`StaticAbility::SpellAlternativeCost`'s
//!   `other`, 118.9). The payment names the cards
//!   (`AdditionalCost::CollectEvidence`, one entry per cost);
//!   `engine::costs` calls [`check`] and
//!   [`pay`]. N may depend on the chosen targets ("collect evidence X,
//!   where X is the total mana value of the permanents this spell
//!   targets"): `engine::costs::lock_amounts` fixes it as the total cost is
//!   determined (601.2f, 602.2b). The exiled cards are exiled "with" the source
//!   (607.2a: "cards exiled with it"; 607.2q for a spell).
//! - As something resolves ("you may collect evidence N. If you do / When
//!   you do", ward—collect evidence N: `ResolutionCost::CollectEvidence`,
//!   118.12): the payer names the cards in `EffectChoice::PayCost`'s
//!   payment. "Collect evidence X" with X chosen as it's paid is
//!   `Effect::ChooseNumber` and `Effect::SetX` before it, X its amount.
//! - Every collection, collect evidence 0 included, is recorded as
//!   `GameEvent::CollectedEvidence` ("whenever you collect evidence",
//!   [`Trigger::collects_evidence`]).

use crate::ability::{Cost, Trigger, Who};
use crate::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, ResolutionCost};
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::ObjectFilter;
use crate::zone::Zone;

impl Trigger {
    /// "Whenever [who] collect(s) evidence" (rule 701.59a).
    pub fn collects_evidence(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::CollectedEvidence).by(who))
    }
}

impl Cost {
    /// "Collect evidence N" as a cost (rule 701.59a).
    pub fn collect_evidence(n: u32) -> Cost {
        Cost::CollectEvidence(Amount::Fixed(n.min(i32::MAX as u32) as i32))
    }
}

impl ResolutionCost {
    /// "You may collect evidence N" as an effect resolves (rules 701.59a,
    /// 118.12); ward—collect evidence N (702.21a).
    pub fn collect_evidence(n: u32) -> ResolutionCost {
        ResolutionCost::CollectEvidence {
            amount: Amount::Fixed(n.min(i32::MAX as u32) as i32),
            and_exile: None,
        }
    }

    /// "You may exile [it] and collect evidence N" (rule 118.12: both are
    /// paid, together, or neither).
    pub fn exile_and_collect_evidence(what: Objects, n: u32) -> ResolutionCost {
        ResolutionCost::CollectEvidence {
            amount: Amount::Fixed(n.min(i32::MAX as u32) as i32),
            and_exile: Some(what),
        }
    }
}

impl Effect {
    /// "You may collect evidence X. When you do, [then]" (rules 701.59a,
    /// 107.3: X is chosen as the cost is paid; 118.12): X is chosen first
    /// (`ChooseNumber`, up to the total mana value of the cards in your
    /// graveyard, 0 included), then the cards are named or the cost is
    /// declined; `then` (a `ReflexiveTrigger`, 603.12) reads it as
    /// `Amount::X`.
    pub fn may_collect_evidence_x(then: Effect) -> Effect {
        Effect::seq(vec![
            Effect::ChooseNumber {
                min: 0,
                max: Some(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                    what: Aggregate::TotalManaValue,
                }),
            },
            Effect::SetX(Amount::ChosenNumber),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::CollectEvidence {
                    amount: Amount::X,
                    and_exile: None,
                },
                then: Some(Box::new(then)),
                otherwise: None,
            },
        ])
    }
}

/// Rule 202.3: a card's mana value, as it is in the graveyard.
pub(crate) fn mana_value(s: &GameState, id: ObjectId) -> u32 {
    s.characteristics_arc(id).map_or(0, |c| c.mana_value())
}

/// The cards in `player`'s graveyard that may be exiled to collect
/// evidence, apart from `excluded` (the card being cast, an object the
/// same cost exiles otherwise).
pub(crate) fn candidates(s: &GameState, player: PlayerId, excluded: &[ObjectId]) -> Vec<ObjectId> {
    s.player(player)
        .graveyard
        .iter()
        .copied()
        .filter(|id| !excluded.contains(id))
        .collect()
}

/// Rule 701.59b: whether `player` can collect evidence `n` with the cards
/// in their graveyard apart from `excluded`.
pub(crate) fn can_collect(s: &GameState, player: PlayerId, n: u32, excluded: &[ObjectId]) -> bool {
    let _layers = s.layer_session();
    candidates(s, player, excluded)
        .into_iter()
        .map(|id| mana_value(s, id))
        .sum::<u32>()
        >= n
}

/// Rule 701.59a: checks that `cards` collect evidence `n` for `player`:
/// different cards in their graveyard (none of `excluded`) with total mana
/// value `n` or greater.
pub(crate) fn check(
    s: &GameState,
    player: PlayerId,
    cards: &[ObjectId],
    n: u32,
    excluded: &[ObjectId],
) -> Result<(), InvalidAction> {
    let _layers = s.layer_session();
    let allowed = candidates(s, player, excluded);
    for (i, id) in cards.iter().enumerate() {
        if cards[..i].contains(id) || !allowed.contains(id) {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-collect-evidence-card", object = id.to_string()),
            });
        }
    }
    let total: u32 = cards.iter().map(|id| mana_value(s, *id)).sum();
    if total < n {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-collect-evidence-total", n = n, total = total),
        });
    }
    Ok(())
}

/// Rule 701.59a: exiles `cards` (checked by [`check`]) to collect evidence,
/// "with" `linked_to` if given (607.2a), and records the collection.
/// Returns the cards as they are in exile.
pub(crate) fn pay(
    s: &mut GameState,
    player: PlayerId,
    cards: &[ObjectId],
    linked_to: Option<ObjectId>,
) -> Vec<ObjectId> {
    let mut exiled = vec![];
    for id in cards {
        s.log(msg!(
            "log-exiled-to-collect-evidence",
            card = s.name_arg(*id)
        ));
        if let Some(new) = crate::engine::zones::move_object(s, *id, Zone::Exile) {
            if let Some(src) = linked_to.and_then(|l| s.object_mut(l)) {
                src.exiled_with.push(new);
            }
            exiled.push(new);
        }
    }
    collected(s, player);
    exiled
}

/// Rule 701.59a: `player` collected evidence ("whenever you collect
/// evidence").
pub(crate) fn collected(s: &mut GameState, player: PlayerId) {
    s.log(msg!("log-collects-evidence", player = s.player_arg(player)));
    crate::engine::triggers::fire(s, GameEvent::CollectedEvidence { player });
}
