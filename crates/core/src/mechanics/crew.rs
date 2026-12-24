//! Crew (rule 702.122): an activated ability whose cost is `Cost::Crew`
//! (tap other creatures with total power N, checked and paid with the
//! other costs in `engine::casting` through [`check_tap_power`] and
//! [`pay_tap_power`], which saddle shares) and whose effect makes the
//! Vehicle an artifact creature and fires the "becomes crewed" event.
//!
//! Rule 702.122b: a creature "crews a Vehicle" as it's tapped to pay the
//! cost (`GameEvent::Tapped::paid_for`, with the Vehicle as `cost_of`;
//! [`Trigger::crews_or_saddles`]); 702.122c: the Vehicle is "crewed by" it
//! (`GameObject::crewed_by`, `ObjectFilter::crewed_source`); "if an
//! Assassin crewed it this turn" judges it as it was tapped
//! ([`Condition::crewed_this_turn_by`]).
//!
//! What each creature counts for in a crew, saddle, teamwork or station
//! cost is [`counts_for`]: its power, or what a static ability says
//! (`StaticAbility::CountsForTapCosts`, rules 609.4 / 702.184c).

use crate::ability::{Ability, Cost, StaticAbility, TapCost, Trigger};
use crate::action::{AdditionalCost, Payment};
use crate::effect::{Condition, Effect};
use crate::engine::asker::Asker;
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Ability {
    /// Crew N (rule 702.122a): "Tap any number of other untapped creatures
    /// you control with total power N or more: This Vehicle becomes an
    /// artifact creature until end of turn."
    pub fn crew(n: u32) -> Ability {
        Self::activated(
            vec![Cost::Crew(n)],
            vec![],
            Effect::seq(vec![
                Effect::Continuous {
                    what: crate::effect::Objects::This,
                    kind: crate::state::ContinuousEffectKind::Characteristics(
                        crate::effect::CharacteristicChanges {
                            add_types: vec![crate::card::CardType::Creature],
                            ..Default::default()
                        },
                    ),
                    until_end_of_turn: true,
                },
                Effect::BecomesCrewed,
            ]),
        )
        .with_text(&format!("Crew {n}"))
    }
}

impl Trigger {
    /// "Whenever [filter] saddles a Mount or crews a Vehicle" (rules 702.122b,
    /// 702.171c): as it's tapped to pay a crew or saddle cost. The creature is
    /// `Objects::Triggering`, the Mount or Vehicle ("that Mount or Vehicle")
    /// `Objects::TriggeringOther`.
    pub fn crews_or_saddles(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Tapped).object(what).with(
            EventPredicate::TappedToPay(vec![TapCost::Crew, TapCost::Saddle]),
        ))
    }
}

impl Condition {
    /// "If a [filter] crewed [this] this turn" (rule 702.122c): a creature
    /// tapped to pay a crew cost of the source this turn, judged as it was
    /// then, wherever and whatever it is now.
    pub fn crewed_this_turn_by(what: ObjectFilter) -> Condition {
        Condition::happened_this_turn(
            EventFilter::new(EventKind::Tapped)
                .object(what)
                .with(EventPredicate::TappedToPay(vec![TapCost::Crew]))
                .with(EventPredicate::TappedForCostOf(
                    ObjectFilter::attached_self(),
                )),
        )
    }
}

impl StaticAbility {
    /// "[Filter creatures] saddle Mounts and crew Vehicles as though
    /// [their] power were N greater" (rule 609.4).
    pub fn crews_and_saddles_as_though_power_greater(filter: ObjectFilter, n: i32) -> Self {
        StaticAbility::CountsForTapCosts {
            filter,
            costs: vec![TapCost::Crew, TapCost::Saddle],
            using_toughness: false,
            power_bonus: n,
            power_times: 1,
        }
    }

    /// "[Filter creatures] saddle Mounts and crew Vehicles using [their]
    /// toughness rather than [their] power" (rule 609.4).
    pub fn crews_and_saddles_using_toughness(filter: ObjectFilter) -> Self {
        StaticAbility::CountsForTapCosts {
            filter,
            costs: vec![TapCost::Crew, TapCost::Saddle],
            using_toughness: true,
            power_bonus: 0,
            power_times: 1,
        }
    }

    /// "[Filter creatures] station Spacecraft and crew Vehicles as though
    /// [their] power were [doubled / tripled]" (rule 609.4): `n` times it.
    pub fn stations_and_crews_as_though_power_multiplied(filter: ObjectFilter, n: u32) -> Self {
        StaticAbility::CountsForTapCosts {
            filter,
            costs: vec![TapCost::Station, TapCost::Crew],
            using_toughness: false,
            power_bonus: 0,
            power_times: n,
        }
    }

    /// "[Filter creatures] station permanents using their toughness rather
    /// than their power" (rule 702.184c).
    pub fn stations_using_toughness(filter: ObjectFilter) -> Self {
        StaticAbility::CountsForTapCosts {
            filter,
            costs: vec![TapCost::Station],
            using_toughness: true,
            power_bonus: 0,
            power_times: 1,
        }
    }
}

/// Rules 609.4 / 609.4a / 702.184c: how the static abilities on the
/// battlefield change what the permanent `id` counts for in `cost`: whether
/// it uses its toughness rather than its power, how many times that it
/// counts for, and how much greater then. A creature that has left the
/// battlefield is judged as it last existed there (rule 608.2h: a station
/// ability resolving after the tapped creature is gone). Call it inside a
/// layer session when asking about many.
pub(crate) fn tap_cost_changes(s: &GameState, id: ObjectId, cost: TapCost) -> (bool, i32, i32) {
    let mut using_toughness = false;
    let mut times = 1i32;
    let mut bonus = 0;
    for src in s.static_sources() {
        for st in s.active_statics(src) {
            if let StaticAbility::CountsForTapCosts {
                filter,
                costs,
                using_toughness: t,
                power_bonus,
                power_times,
            } = st
                && costs.contains(&cost)
                && crate::engine::targets::matches_now_or_last_known(
                    s,
                    &filter,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                )
            {
                using_toughness |= t;
                times = times.saturating_mul(power_times as i32);
                bonus += power_bonus;
            }
        }
    }
    (using_toughness, times, bonus)
}

/// What the creature `id` on the battlefield counts for toward the total
/// power of a `cost` paid by tapping creatures (rules 702.122a, 702.171a,
/// 702.194a): its power, or as static abilities say ([`tap_cost_changes`]).
pub fn counts_for(s: &GameState, id: ObjectId, cost: TapCost) -> i32 {
    let (using_toughness, times, bonus) = tap_cost_changes(s, id, cost);
    let base = if using_toughness {
        s.toughness(id)
    } else {
        s.power(id)
    };
    base.unwrap_or(0).saturating_mul(times) + bonus
}

/// The creatures a payment names to tap (`AdditionalCost::Tap`).
fn named_to_tap(payment: &Payment) -> Vec<ObjectId> {
    payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Tap(ids) => Some(ids.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

/// Rules 702.122a / 702.171a: the creatures the payment names for crew N
/// or saddle N (`cost`) of `source` are different, other, untapped
/// creatures `player` controls, with total power N or more (as each counts
/// for the cost, [`counts_for`]).
pub(crate) fn check_tap_power(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    payment: &Payment,
    n: u32,
    cost: TapCost,
) -> Result<(), InvalidAction> {
    // A selector of the messages below, not words shown.
    let keyword = match cost {
        TapCost::Saddle => "saddle",
        _ => "crew",
    };
    let tapped = named_to_tap(payment);
    let _layers = s.layer_session();
    let mut total = 0;
    for (i, id) in tapped.iter().enumerate() {
        let ok = *id != source
            && !tapped[..i].contains(id)
            && s.object(*id)
                .is_some_and(|o| o.is_on_battlefield() && o.controller == player && !o.tapped)
            && s.characteristics_arc(*id).is_some_and(|c| c.is_creature())
            // Rule 101.2: "can't crew Vehicles".
            && !s.cant_tap_for(*id, cost);
        if !ok {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-crew-creature",
                    keyword = keyword,
                    object = id.to_string()
                ),
            });
        }
        total += counts_for(s, *id, cost);
    }
    if total < n as i32 {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-crew-power", keyword = keyword, n = n),
        });
    }
    Ok(())
}

/// Rule 601.2h / 602.2b: taps the creatures named for `source`'s crew or
/// saddle cost; each crews the Vehicle (702.122b-c: it's "crewed by" them)
/// or saddles the Mount (702.171c). Gives those creatures.
pub(crate) fn pay_tap_power(
    s: &mut GameState,
    source: ObjectId,
    payment: &Payment,
    cost: TapCost,
) -> Vec<ObjectId> {
    let ids = named_to_tap(payment);
    for id in &ids {
        crate::engine::status::tap_for(s, *id, Some(cost), Some(source));
    }
    if let Some(v) = s.object_mut(source) {
        match cost {
            TapCost::Saddle => v.saddled_by.extend(&ids),
            _ => v.crewed_by.extend(&ids),
        }
    }
    ids
}
