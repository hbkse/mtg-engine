//! Paying costs (rules 118, 601.2h, 602.2b): mana from the pool, and the
//! parts of a cost that name objects, life or counters, with what the
//! payment names for each (`AdditionalCost`).
//!
//! Each kind of cost is described once, in [`CostPayer::part`]: what the
//! payment must give for it, and what paying it does. A cost can be paid in
//! any order (601.2h), so every part is judged by the game as it is before
//! any is paid; then they're paid, and an object two of them would use up
//! refuses the action (118.3).

use crate::ability::{Cost, TapCost};
use crate::action::{AdditionalCost, Payment};
use crate::effect::{Amount, CardDestination};
use crate::engine::asker::Asker;
use crate::engine::casting::{
    AbilityPayKind, PaymentPurpose, can_activate_tap_abilities, chosen_options,
    loyalty_activation_statics, pay_from_pool, phyrexian_payment,
};
use crate::engine::damage::pay_life;
use crate::engine::resolve::{
    CountersFrom, put_counters_from, remove_counters, remove_counters_from,
};
use crate::engine::{status, targets, zones};
use crate::error::{InvalidAction, object_name};
use crate::event::GameEvent;
use crate::i18n::{Arg, Message, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::{GameState, ResolutionContext};
use crate::target::{FilterZone, ObjectFilter, Target, Together};
use crate::visibility::{RevealEnds, show};
use crate::zone::Zone;

/// Rules 601.2f / 602.2b: the amounts in `costs` ("collect evidence N",
/// "sacrifice N [permanents]") are determined with the choices made so far
/// (the chosen targets, X) and locked in.
pub(crate) fn lock_amounts(s: &GameState, costs: &mut [Cost], ctx: &ResolutionContext) {
    let lock = |n: &mut Amount| {
        if !matches!(n, Amount::Fixed(_)) {
            *n = Amount::Fixed(crate::engine::resolve::amount(s, ctx, n).max(0));
        }
    };
    for cost in costs {
        match cost {
            Cost::CollectEvidence(n) => lock(n),
            Cost::SacrificeAnyNumber { min, together, .. } => {
                lock(min);
                for t in together {
                    if let Together::AtMost(n) = t {
                        lock(n);
                    }
                }
            }
            _ => {}
        }
    }
}

/// What a cost is paid for, as rules 101.2 / 119.4b tell them apart
/// ("players can't pay life [or sacrifice ...] to cast spells or activate
/// abilities [that aren't mana abilities]").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CostFor {
    /// A spell, or an activated ability that isn't a mana ability.
    SpellOrAbility,
    /// A mana ability (rule 605.1a).
    ManaAbility,
    /// Anything else (a special action, an attack, a cost paid as an
    /// effect resolves).
    Other,
}

/// Who pays for what, and with what.
#[derive(Clone, Copy)]
pub(crate) struct CostPayer<'a> {
    pub player: PlayerId,
    /// The spell, or the object whose ability or cost it is.
    pub source: ObjectId,
    pub payment: &'a Payment,
    /// Rule 107.3a: the X announced.
    pub x: u32,
    /// Rule 106.6: the kind of ability its mana is spent on.
    pub kind: AbilityPayKind,
    pub paying: CostFor,
    /// Rules 118.3 / 119.4: life paid along with these costs (for Phyrexian
    /// mana, or rather than the mana cost), which the player needs too.
    pub life_beside: i32,
    /// The targets chosen (rule 601.2c), which come before the total cost is
    /// determined (601.2f): "pay 3 life for each target".
    pub targets: &'a [Target],
}

/// What paying one part of a cost does; gives the objects that paid it, as
/// they are now (rule 400.7j).
type Pay<'a> = Box<dyn FnOnce(&mut GameState) -> Result<Vec<ObjectId>, InvalidAction> + 'a>;

/// What the payment names, in order, for the parts of a cost to take.
struct Named {
    sacrifices: Vec<ObjectId>,
    discards: Vec<ObjectId>,
    exiles: Vec<ObjectId>,
    blights: Vec<ObjectId>,
    evidence: Vec<Vec<ObjectId>>,
    /// Totals over the parts of the cost, which draw on the same cards,
    /// life or counters (rule 118.3).
    random_discards: usize,
    from_library: u32,
    energy: u32,
    life: i32,
}

/// The first `n` of `named` (fewer if there aren't as many), taken off it.
fn take<T>(named: &mut Vec<T>, n: usize) -> Vec<T> {
    named.drain(..n.min(named.len())).collect()
}

/// The objects named for a cost of at least `least` of them that meet
/// `together`: all those left, or if exactly one number will do (118.3),
/// that many, the rest being for the other costs ("Squad—Exile four cards
/// from your graveyard", paid twice: rule 702.157a). `amount` is an amount's
/// value.
fn take_together(
    named: &mut Vec<ObjectId>,
    least: u32,
    together: &[Together],
    amount: impl Fn(&Amount) -> u32,
) -> Vec<ObjectId> {
    let (mut least, mut most) = (least, u32::MAX);
    for t in together {
        match t {
            Together::AtLeast(n) => least = least.max(amount(n)),
            Together::AtMost(n) => most = most.min(amount(n)),
            _ => {}
        }
    }
    if least == most {
        take(named, most as usize)
    } else {
        std::mem::take(named)
    }
}

fn refuse<T>(reason: Message) -> Result<T, InvalidAction> {
    Err(InvalidAction::CannotPayCost { reason })
}

fn distinct(ids: &[ObjectId]) -> bool {
    ids.iter().enumerate().all(|(i, id)| !ids[..i].contains(id))
}

/// Rule 118.3: the object named can't pay two costs that each move it.
fn still_there(s: &GameState, id: ObjectId) -> Result<(), InvalidAction> {
    if s.object(id).is_none() {
        return refuse(msg!("errors-same-object-several-costs"));
    }
    Ok(())
}

fn sacrifice_each(s: &mut GameState, ids: &[ObjectId]) -> Result<Vec<ObjectId>, InvalidAction> {
    let mut paid = vec![];
    for id in ids {
        still_there(s, *id)?;
        // Rule 118.11: a sacrifice replaced by another event ("shuffle it
        // into its library instead") still pays the cost.
        paid.extend(zones::sacrifice(s, *id));
    }
    Ok(paid)
}

/// Rule 701.9a: a cost discards like any other ("whenever you discard").
fn discard_each(
    s: &mut GameState,
    player: PlayerId,
    ids: &[ObjectId],
) -> Result<Vec<ObjectId>, InvalidAction> {
    let mut paid = vec![];
    for id in ids {
        still_there(s, *id)?;
        paid.extend(zones::discard(s, player, *id, None));
    }
    Ok(paid)
}

fn move_each(
    s: &mut GameState,
    ids: &[ObjectId],
    to: impl Fn(PlayerId) -> Zone,
) -> Result<Vec<ObjectId>, InvalidAction> {
    let mut paid = vec![];
    for id in ids {
        still_there(s, *id)?;
        // Rule 118.3: a spell exiled for a cost leaves the stack with its
        // entry; it won't resolve.
        if s.object(*id).is_some_and(|o| o.zone == Zone::Stack) {
            s.take_spell_entry(*id);
        }
        if let Some(owner) = s.object(*id).map(|o| o.owner) {
            paid.extend(zones::move_object(s, *id, to(owner)));
        }
    }
    Ok(paid)
}

/// Rule 601.2h: the parts are paid in the order given, but those that leave
/// an object where it is first (a creature tapped for one can be sacrificed
/// for another), and those with random elements or that move cards from the
/// library to a public zone last.
fn turn_to_pay(cost: &Cost) -> u8 {
    match cost {
        Cost::Tap
        | Cost::Untap
        | Cost::TapMatching { .. }
        | Cost::TapXMatching(_)
        | Cost::TapAnyNumber(_)
        | Cost::TapTotalPower { .. }
        | Cost::TapOrPay { .. }
        | Cost::UntapMatching { .. }
        | Cost::Crew(_)
        | Cost::Saddle(_)
        | Cost::RemoveCounters { .. }
        | Cost::RemoveXCounters(_)
        | Cost::RemoveCountersFrom { .. } => 0,
        Cost::DiscardAtRandom
        | Cost::DiscardCardsAtRandom(_)
        | Cost::DiscardXAtRandom
        | Cost::RollDie { .. }
        | Cost::Mill(_)
        | Cost::ExileTopOfLibrary(_) => 2,
        _ => 1,
    }
}

impl<'a> CostPayer<'a> {
    /// Rules 601.2h / 602.2b: whether every part of `costs` can be paid with
    /// what the payment names.
    pub(crate) fn check(&self, s: &GameState, costs: &[Cost]) -> Result<(), InvalidAction> {
        self.parts(s, &chosen_options(costs, self.payment)?)
            .map(|_| ())
    }

    /// Rules 601.2h / 602.2b: pays `costs`, or refuses. Gives the objects
    /// that paid them, for effects that look at them (608.2h), as what they
    /// became (400.7j).
    pub(crate) fn pay(
        &self,
        s: &mut GameState,
        costs: &[Cost],
    ) -> Result<Vec<ObjectId>, InvalidAction> {
        // Rules 118.8 / 601.2b: a cost with options is the option named.
        let costs = chosen_options(costs, self.payment)?;
        let mut parts = self.parts(s, &costs)?;
        parts.sort_by_key(|(turn, _)| *turn);
        let mut paid = vec![];
        for (_, pay) in parts {
            paid.extend(pay(s)?);
        }
        Ok(paid)
    }

    /// Each part of `costs` as [`Self::part`] has it, with its turn to be
    /// paid.
    fn parts<'c>(
        &'c self,
        s: &GameState,
        costs: &'c [Cost],
    ) -> Result<Vec<(u8, Pay<'c>)>, InvalidAction> {
        let payment = self.payment;
        // Rules 118.3 / 602.2b: an object given up for the mana that pays an
        // ability of its own can't tap, be sacrificed or lose counters for it.
        if s.object(self.source).is_none() && costs.iter().any(Cost::is_paid_by_its_source) {
            return refuse(msg!(
                "errors-gone-for-mana",
                card = object_name(s, self.source)
            ));
        }
        let mut named = Named {
            sacrifices: payment.each(|c| match c {
                AdditionalCost::Sacrifice(id) => Some(*id),
                _ => None,
            }),
            discards: payment.each(|c| match c {
                AdditionalCost::Discard(id) => Some(*id),
                _ => None,
            }),
            exiles: payment.each(|c| match c {
                AdditionalCost::Exile(id) => Some(*id),
                _ => None,
            }),
            blights: payment.each(|c| match c {
                AdditionalCost::Blight(id) => Some(*id),
                _ => None,
            }),
            evidence: payment.each(|c| match c {
                AdditionalCost::CollectEvidence(ids) => Some(ids.clone()),
                _ => None,
            }),
            random_discards: 0,
            from_library: 0,
            energy: 0,
            life: self.life_beside,
        };
        // Rules 118.3 / 701.21a / 701.9a: a permanent is sacrificed, or a
        // card discarded or exiled, only once: several such costs
        // ("sacrifice three Rats") need that many different objects.
        if ![&named.sacrifices, &named.discards, &named.exiles]
            .iter()
            .all(|ids| distinct(ids))
            || !distinct(&named.evidence.concat())
        {
            return refuse(msg!("errors-same-object-several-costs"));
        }
        // Rules 701.21a / 101.2 / 118.3: a permanent that can't be sacrificed
        // can't pay a sacrifice cost.
        let this = costs.contains(&Cost::SacrificeThis).then_some(self.source);
        if let Some(id) = named
            .sacrifices
            .iter()
            .copied()
            .chain(this)
            .find(|id| s.cant_be_sacrificed(*id))
        {
            return refuse(msg!("errors-cant-be-sacrificed", card = object_name(s, id)));
        }
        let parts = costs
            .iter()
            .map(|cost| Ok((turn_to_pay(cost), self.part(s, costs, cost, &mut named)?)))
            .collect::<Result<Vec<_>, InvalidAction>>()?;
        // Rules 118.3 / 119.4: life enough for all of them (119.4b: 0 life
        // can always be paid).
        if named.life > 0 && s.player(self.player).life < named.life {
            return refuse(msg!("errors-need-life", life = named.life));
        }
        self.nothing_left_over(costs, &named)?;
        Ok(parts)
    }

    /// Rule 601.2b: the total cost is what the spell or ability asks for; a
    /// payment naming something nothing calls for is malformed rather than
    /// silently ignored.
    fn nothing_left_over(&self, costs: &[Cost], named: &Named) -> Result<(), InvalidAction> {
        let payment = self.payment;
        let asked = |f: fn(&Cost) -> bool| costs.iter().any(f);
        if !named.sacrifices.is_empty() {
            return refuse(msg!("errors-cost-no-sacrifice"));
        }
        if !named.discards.is_empty() {
            return refuse(msg!("errors-cost-no-discard"));
        }
        if !named.exiles.is_empty() {
            return refuse(msg!("errors-cost-no-exile"));
        }
        if !named.blights.is_empty() {
            return refuse(msg!("errors-cost-no-blight"));
        }
        if !named.evidence.is_empty() {
            return refuse(msg!("errors-no-evidence-cost"));
        }
        let removing = costs
            .iter()
            .filter(|c| matches!(c, Cost::RemoveCountersFrom { .. }))
            .count();
        if removing > 1 {
            return refuse(msg!("errors-one-remove-counters-cost"));
        }
        if removing == 0 && !counters_removed(payment).is_empty() {
            return refuse(msg!("errors-cost-no-counters"));
        }
        if !asked(|c| matches!(c, Cost::ChooseObject(_)))
            && payment
                .additional
                .iter()
                .any(|c| matches!(c, AdditionalCost::Choose(_)))
        {
            return refuse(msg!("errors-cost-no-choice"));
        }
        if !asked(|c| {
            matches!(
                c,
                Cost::TapMatching { .. }
                    | Cost::TapXMatching(_)
                    | Cost::TapAnyNumber(_)
                    | Cost::TapTotalPower { .. }
                    | Cost::TapOrPay { .. }
                    | Cost::Crew(_)
                    | Cost::Saddle(_)
            )
        }) && payment
            .additional
            .iter()
            .any(|c| matches!(c, AdditionalCost::Tap(_)))
        {
            return refuse(msg!("errors-cost-no-tap"));
        }
        if !asked(|c| matches!(c, Cost::UntapMatching { .. })) && !untapped(payment).is_empty() {
            return refuse(msg!("errors-cost-no-untap"));
        }
        Ok(())
    }

    fn asker(&self) -> Asker<'_> {
        Asker::new(self.player, Some(self.source))
    }

    fn ctx(&self) -> ResolutionContext {
        let mut ctx = ResolutionContext::new(self.player, self.source);
        ctx.x = self.x;
        ctx.targets = self.targets.iter().map(|t| Some(*t)).collect();
        ctx
    }

    /// An amount in a cost, with the X announced (rule 107.3a).
    fn amount(&self, s: &GameState, amount: &Amount) -> u32 {
        crate::engine::resolve::amount(s, &self.ctx(), amount).max(0) as u32
    }

    /// Rules 118.3 / 602.2b: whether what's named meets the requirements on
    /// all of it together ("with different names", "with total mana value
    /// 6 or greater").
    fn together(&self, s: &GameState, rules: &[Together], ids: &[ObjectId]) -> bool {
        let ctx = self.ctx();
        rules
            .iter()
            .all(|t| targets::together_holds(s, t, ids, &ctx))
    }

    /// Whether `id` is a permanent the player controls that matches.
    fn own_permanent(&self, s: &GameState, filter: &ObjectFilter, id: ObjectId) -> bool {
        s.object(id)
            .is_some_and(|o| o.is_on_battlefield() && o.controller == self.player)
            && targets::object_matches(s, filter, id, self.asker())
    }

    /// Whether `id` is a card in the player's hand that matches, other than
    /// the spell being cast or the card whose ability it is (601.2a).
    fn in_hand(&self, s: &GameState, filter: Option<&ObjectFilter>, id: ObjectId) -> bool {
        id != self.source
            && s.player(self.player).hand.contains(&id)
            && filter.is_none_or(|f| targets::matches_ignoring_zone(s, f, id, self.asker()))
    }

    /// Rule 701.21a: the permanents named to sacrifice can be.
    fn sacrificed(
        &self,
        s: &GameState,
        filter: &ObjectFilter,
        ids: &[ObjectId],
    ) -> Result<(), InvalidAction> {
        match ids.iter().find(|id| !self.own_permanent(s, filter, **id)) {
            Some(id) => refuse(msg!(
                "errors-cant-sacrifice-for-this",
                object = id.to_string()
            )),
            None => Ok(()),
        }
    }

    /// Rule 701.9a: the cards named to discard can be.
    fn discarded(
        &self,
        s: &GameState,
        filter: Option<&ObjectFilter>,
        ids: &[ObjectId],
    ) -> Result<(), InvalidAction> {
        match ids.iter().find(|id| !self.in_hand(s, filter, **id)) {
            Some(id) => refuse(msg!(
                "errors-cant-discard-for-this",
                card = object_name(s, *id)
            )),
            None => Ok(()),
        }
    }

    /// Rules 118.3 / 601.2b: the objects named to exile can be.
    fn exiled(
        &self,
        s: &GameState,
        filter: &ObjectFilter,
        ids: &[ObjectId],
    ) -> Result<(), InvalidAction> {
        let bad = |id: &&ObjectId| {
            !(exilable_for_cost(s, self.player, filter, **id, self.source)
                && targets::object_matches(s, filter, **id, self.asker()))
        };
        match ids.iter().find(bad) {
            Some(id) => refuse(msg!("errors-cant-exile-for-this", object = id.to_string())),
            None => Ok(()),
        }
    }

    /// Rules 119.4 / 119.8 / 614.17b: `n` life can be paid, with the rest of
    /// the life these costs ask for (119.4b: 0 always can).
    fn life(&self, s: &GameState, n: i32, named: &mut Named) -> Result<Pay<'a>, InvalidAction> {
        if n > 0 && cant_pay_life(s, self.player, self.paying) {
            return refuse(msg!("errors-life-cant-change"));
        }
        named.life += n;
        let player = self.player;
        Ok(Box::new(move |s| {
            pay_life(s, player, n);
            Ok(vec![])
        }))
    }

    /// One part of the cost: what it needs of the payment, or why it can't
    /// be paid; and paying it.
    fn part<'c>(
        &'c self,
        s: &GameState,
        costs: &'c [Cost],
        cost: &'c Cost,
        named: &mut Named,
    ) -> Result<Pay<'c>, InvalidAction> {
        let CostPayer {
            player,
            source,
            payment,
            x,
            kind,
            ..
        } = *self;
        let pays_life = payment.additional.contains(&AdditionalCost::PayLife);
        // Rule 701.20a: a card revealed to pay a spell's cost stays revealed
        // until the spell leaves the stack; one revealed for an ability's,
        // until that ability's activation is complete.
        let reveal_ends = if s.object(source).is_some_and(|o| o.is_on_battlefield()) {
            RevealEnds::Effect
        } else {
            RevealEnds::SpellLeavesStack(source)
        };
        Ok(match cost {
            // `MayTapCreaturesForMana`, `Waterbend`: counted with the mana
            // (`tap_to_pay::reduce_ability_costs`, `total_cost`).
            // `LoyaltyMinusX`: converted to `Loyalty` as the ability is
            // activated. `OneOf`: replaced by the option named
            // (`chosen_options`). `ChooseCreatureType` (601.2b): checked and
            // recorded as the spell was proposed (`cast_spell`).
            Cost::MayTapCreaturesForMana
            | Cost::Waterbend(_)
            | Cost::LoyaltyMinusX
            | Cost::OneOf(_)
            | Cost::ChooseCreatureType => Box::new(|_| Ok(vec![])),

            // Rules 107.4f / 118.4: mana from the pool, an {X} in it with the
            // X chosen (107.3k), with 2 life for each Phyrexian symbol the
            // payment says.
            Cost::Mana(mana) => {
                let (mana, life) = phyrexian_payment(s, player, mana, payment, self.paying)?;
                named.life += life;
                Box::new(move |s| {
                    pay_from_pool(
                        s,
                        player,
                        &mana,
                        x,
                        PaymentPurpose::Ability { source, kind },
                        payment.pool.as_deref(),
                    )?;
                    pay_life(s, player, life);
                    Ok(vec![])
                })
            }
            // Rule 118.6: an object with no mana cost has none to pay (its
            // mana is part of the total, `add_or_pay_mana`).
            Cost::ManaCostOf(what) => {
                let ids = crate::engine::resolve::object_ids(s, &self.ctx(), what);
                let unpayable = ids.iter().find(|id| {
                    s.characteristics(**id)
                        .is_none_or(|c| c.mana_cost.is_none())
                });
                if ids.is_empty() || unpayable.is_some() {
                    return refuse(msg!(
                        "errors-no-mana-cost",
                        card = object_name(s, unpayable.copied().unwrap_or(source))
                    ));
                }
                Box::new(|_| Ok(vec![]))
            }

            // Rules 107.5 / 602.5a: {T} taps an untapped permanent; a
            // creature needs to have been controlled since the turn began.
            Cost::Tap => {
                if s.object(source).unwrap().tapped {
                    return Err(InvalidAction::AlreadyTapped { object: source });
                }
                if !can_activate_tap_abilities(s, source) {
                    return Err(InvalidAction::SummoningSick { object: source });
                }
                // Rules 118.3 / 602.2b: so it can't also be one of the
                // untapped permanents another cost taps.
                if all_tapped(payment).contains(&source) {
                    return refuse(msg!(
                        "errors-tapped-by-tap-symbol",
                        card = object_name(s, source)
                    ));
                }
                // Rule 701.26a: tapping as a cost is a "becomes tapped" event.
                Box::new(move |s| {
                    status::tap(s, source);
                    Ok(vec![])
                })
            }
            // Rule 107.6: {Q} untaps a tapped permanent (an untapped one
            // can't be untapped again to pay it), with the same
            // summoning-sickness restriction as {T} (302.6).
            Cost::Untap => {
                if !s.object(source).unwrap().tapped {
                    return refuse(msg!(
                        "errors-already-untapped",
                        card = object_name(s, source)
                    ));
                }
                if !can_activate_tap_abilities(s, source) {
                    return Err(InvalidAction::SummoningSick { object: source });
                }
                // Rules 701.26b / 101.2.
                if s.cant_untap_for_cost(source) {
                    return refuse(msg!(
                        "errors-cant-become-untapped",
                        card = object_name(s, source)
                    ));
                }
                Box::new(move |s| {
                    status::untap(s, source);
                    Ok(vec![])
                })
            }
            // "Tap N untapped [filter] you control"; "tap X untapped
            // [filter]": X as announced (107.3a). "Tap any number of
            // untapped [filter]" (118.3, 601.2b): none included; "tap an
            // untapped [filter] or pay [mana]" (118.8): one, or none to pay
            // the mana.
            Cost::TapMatching { .. }
            | Cost::TapXMatching(_)
            | Cost::TapAnyNumber(_)
            | Cost::TapTotalPower { .. }
            | Cost::TapOrPay { .. } => {
                let (filter, counts) = match cost {
                    Cost::TapMatching { filter, count, .. } => (filter, *count..=*count),
                    Cost::TapXMatching(filter) => (filter, x as usize..=x as usize),
                    Cost::TapAnyNumber(filter) | Cost::TapTotalPower { filter, .. } => {
                        (filter, 0..=usize::MAX)
                    }
                    Cost::TapOrPay { filter, .. } => (filter, 0..=1),
                    _ => unreachable!(),
                };
                let (all, share) = tapped_for_cost(costs, cost, payment);
                let ids = all[share.clone()].to_vec();
                if !counts.contains(&ids.len()) {
                    return refuse(if counts.start() == counts.end() {
                        msg!("errors-name-exactly-to-tap", count = *counts.start())
                    } else {
                        msg!("errors-name-at-most-to-tap", count = *counts.end())
                    });
                }
                for (i, id) in ids.iter().enumerate() {
                    if all[..share.start + i].contains(id)
                        || s.object(*id).is_none_or(|o| o.tapped)
                        || !self.own_permanent(s, filter, *id)
                    {
                        return refuse(msg!("errors-cant-tap-for-this", object = id.to_string()));
                    }
                }
                // "That share a creature type".
                if let Cost::TapMatching { together, .. } = cost
                    && !self.together(s, together, &ids)
                {
                    return refuse(msg!("errors-tapped-requirement"));
                }
                // "With total power N or greater".
                if let Cost::TapTotalPower { power, .. } = cost {
                    let total: i32 = ids.iter().filter_map(|id| s.power(*id)).sum();
                    if total < *power as i32 {
                        return refuse(msg!("errors-tap-total-power", power = *power));
                    }
                }
                // The permanents tapped paid the cost: "the tapped creature"
                // (station, 702.184a).
                Box::new(move |s| {
                    for id in &ids {
                        status::tap_for(s, *id, None, Some(source));
                    }
                    Ok(ids)
                })
            }
            // Rules 602.2b / 701.26b: "untap N tapped [filter]" ("you
            // control", "an opponent controls"): exactly N different ones,
            // each able to untap (101.2).
            Cost::UntapMatching { filter, count } => {
                let ids = untapped(payment);
                if ids.len() != *count {
                    return refuse(msg!("errors-name-to-untap", count = *count));
                }
                for (i, id) in ids.iter().enumerate() {
                    if ids[..i].contains(id)
                        || !s
                            .object(*id)
                            .is_some_and(|o| o.is_on_battlefield() && o.tapped)
                        || s.cant_untap_for_cost(*id)
                        || !targets::object_matches(s, filter, *id, self.asker())
                    {
                        return refuse(msg!("errors-cant-untap-for-this", object = id.to_string()));
                    }
                }
                Box::new(move |s| {
                    for id in &ids {
                        status::untap(s, *id);
                    }
                    Ok(ids)
                })
            }
            // Crew N (702.122a) / saddle N (702.171a): other untapped
            // creatures with total power N or more; they crew the Vehicle
            // (702.122b-c) or saddle the Mount (702.171c).
            Cost::Crew(n) | Cost::Saddle(n) => {
                let what = match cost {
                    Cost::Crew(_) => TapCost::Crew,
                    _ => TapCost::Saddle,
                };
                crate::mechanics::crew::check_tap_power(s, player, source, payment, *n, what)?;
                Box::new(move |s| {
                    Ok(crate::mechanics::crew::pay_tap_power(
                        s, source, payment, what,
                    ))
                })
            }

            // Rule 701.21a.
            Cost::SacrificeThis => Box::new(move |s| sacrifice_each(s, &[source])),
            // Rule 118.10: the permanent must still be on the battlefield: a
            // sacrifice pays for only one spell or ability. Rule 107.3a:
            // "sacrifice X [filter]": X as announced. Rule 118.8: "sacrifice
            // [filter] or pay [mana]": the mana is added in `total_cost` when
            // none is named.
            Cost::SacrificeMatching(filter)
            | Cost::SacrificeX(filter)
            | Cost::SacrificeOrPay { filter, .. } => {
                let count = match cost {
                    Cost::SacrificeX(_) => x as usize,
                    _ => 1,
                };
                let ids = take(&mut named.sacrifices, count);
                if ids.len() < count && !matches!(cost, Cost::SacrificeOrPay { .. }) {
                    return refuse(msg!("errors-name-sacrifices", count = count));
                }
                self.sacrificed(s, filter, &ids)?;
                Box::new(move |s| sacrifice_each(s, &ids))
            }
            // "Sacrifice one or more [filter]": the permanents named, at
            // least `min`, meeting the requirements on them as a whole (rule
            // 201.2c: "with different names").
            Cost::SacrificeAnyNumber {
                filter,
                min,
                together,
            } => {
                let min = self.amount(s, min);
                let ids =
                    take_together(&mut named.sacrifices, min, together, |a| self.amount(s, a));
                if (ids.len() as u32) < min {
                    return refuse(msg!("errors-sacrifice-at-least", min = min));
                }
                if !self.together(s, together, &ids) {
                    return refuse(msg!("errors-sacrificed-requirement"));
                }
                self.sacrificed(s, filter, &ids)?;
                Box::new(move |s| sacrifice_each(s, &ids))
            }
            // Rule 701.21a: every matching permanent the player controls.
            Cost::SacrificeAll(filter) => Box::new(move |s| {
                let ids: Vec<ObjectId> = {
                    let _layers = s.layer_session();
                    s.permanents()
                        .filter(|o| o.controller == player)
                        .map(|o| o.id)
                        .filter(|id| targets::object_matches(s, filter, *id, self.asker()))
                        .collect()
                };
                sacrifice_each(s, &ids)
            }),
            // Rules 701.21a / 701.9a: one or the other, not both.
            Cost::SacrificeOrDiscard { sacrifice, discard } => {
                let permanent = take(&mut named.sacrifices, 1);
                let card = take(&mut named.discards, 1);
                if permanent.len() + card.len() != 1
                    || self.sacrificed(s, sacrifice, &permanent).is_err()
                    || self.discarded(s, Some(discard), &card).is_err()
                {
                    return refuse(msg!("errors-sacrifice-or-discard"));
                }
                Box::new(move |s| {
                    let mut paid = sacrifice_each(s, &permanent)?;
                    paid.extend(discard_each(s, player, &card)?);
                    Ok(paid)
                })
            }

            // Rules 701.9a / 107.3a: the cards named, X as announced.
            Cost::DiscardCard
            | Cost::DiscardMatching(_)
            | Cost::DiscardX
            | Cost::DiscardXMatching(_) => {
                let count = match cost {
                    Cost::DiscardX | Cost::DiscardXMatching(_) => x as usize,
                    _ => 1,
                };
                let filter = match cost {
                    Cost::DiscardMatching(filter) | Cost::DiscardXMatching(filter) => Some(filter),
                    _ => None,
                };
                let ids = take(&mut named.discards, count);
                if ids.len() < count {
                    return refuse(msg!("errors-discard-count", count = count));
                }
                self.discarded(s, filter, &ids)?;
                Box::new(move |s| discard_each(s, player, &ids))
            }
            // "Discard N [filter] cards [with the same name]" (201.2).
            Cost::DiscardCards {
                filter,
                count,
                together,
            } => {
                let ids = take(&mut named.discards, *count as usize);
                if ids.len() < *count as usize {
                    return refuse(msg!("errors-discard-count", count = *count));
                }
                self.discarded(s, Some(filter), &ids)?;
                if !self.together(s, together, &ids) {
                    return refuse(msg!("errors-discarded-requirement"));
                }
                Box::new(move |s| discard_each(s, player, &ids))
            }
            // Rules 701.9a / 118.8: "discard a card or pay [mana]": the mana
            // is added in `total_cost` when no card is named.
            Cost::DiscardOrPay { filter, .. } => {
                let ids = take(&mut named.discards, 1);
                self.discarded(s, Some(filter), &ids)?;
                Box::new(move |s| discard_each(s, player, &ids))
            }
            // Rules 701.9a / 119.4 / 118.8: a matching card or the life, one
            // of the two.
            Cost::DiscardOrLife { filter, life } => {
                let ids = take(&mut named.discards, 1);
                match (ids.is_empty(), pays_life) {
                    (false, true) => return refuse(msg!("errors-discard-or-life-not-both")),
                    (true, false) => return refuse(msg!("errors-discard-or-life", life = *life)),
                    (true, true) => self.life(s, *life as i32, named)?,
                    (false, false) => {
                        self.discarded(s, Some(filter), &ids)?;
                        Box::new(move |s| discard_each(s, player, &ids))
                    }
                }
            }
            // Rules 701.9b / 118.3: nobody chooses the card; every such cost
            // needs cards of its own, and none of them one that pays another
            // cost.
            Cost::DiscardAtRandom | Cost::DiscardCardsAtRandom(_) | Cost::DiscardXAtRandom => {
                let count = match cost {
                    Cost::DiscardCardsAtRandom(n) => *n as usize,
                    Cost::DiscardXAtRandom => x as usize,
                    _ => 1,
                };
                named.random_discards += count;
                if self.random_discards_among(s).len() < named.random_discards {
                    return refuse(msg!("errors-no-card-to-discard"));
                }
                Box::new(move |s| {
                    let mut hand = self.random_discards_among(s);
                    let mut picked = vec![];
                    for _ in 0..count.min(hand.len()) {
                        picked.push(hand.remove(s.rng.below(hand.len() as u64) as usize));
                    }
                    let discarded = discard_each(s, player, &picked)?;
                    if !discarded.is_empty() {
                        let what = crate::event::RandomChoice::Discard;
                        crate::engine::resolve::chose_at_random(s, player, what);
                    }
                    Ok(discarded)
                })
            }
            // Rule 701.9a: every card in hand; can be paid with none.
            // Rule 601.2a: a spell being cast isn't in its caster's hand any
            // more, though its card is put on the stack once it's paid for.
            Cost::DiscardHand => Box::new(move |s| {
                let mut ids: Vec<ObjectId> = s.player(player).hand.to_vec();
                ids.retain(|id| *id != source);
                discard_each(s, player, &ids)
            }),
            // Rules 702.29a / 702.29d: cycling (or channel) discards the card
            // itself; rule 400.7j: "the discarded card" (transmute, 702.53a)
            // is the card it became. Rule 702.49b: a card revealed until the
            // ability leaves the stack (keyed to its object there once it's
            // put on it).
            // Rule 702.49d: commander ninjutsu reveals the card from the
            // command zone too.
            Cost::DiscardThis | Cost::ExileThisFromHand | Cost::RevealThis => {
                let in_command_zone = matches!(cost, Cost::RevealThis)
                    && s.object(source)
                        .is_some_and(|o| o.zone == Zone::Command && o.owner == player);
                if !s.player(player).hand.contains(&source) && !in_command_zone {
                    return Err(InvalidAction::WrongZone { object: source });
                }
                match cost {
                    Cost::DiscardThis => Box::new(move |s| discard_each(s, player, &[source])),
                    Cost::ExileThisFromHand => Box::new(move |s| {
                        s.log(msg!("log-exiled-as-cost", card = s.name_arg(source)));
                        move_each(s, &[source], |_| Zone::Exile)
                    }),
                    _ => Box::new(move |s| {
                        reveal(s, player, &[source], reveal_ends);
                        Ok(vec![])
                    }),
                }
            }

            // Rule 701.20a: every card in hand; can be paid with none.
            Cost::RevealHand => Box::new(move |s| {
                let hand = s.player(player).hand.clone();
                s.log(msg!("log-reveals-hand", player = s.player_arg(player)));
                show(s, &hand, None, reveal_ends);
                Ok(vec![])
            }),
            // Rule 701.20a: only the player who secretly chose the type can
            // reveal it. It becomes public, on the permanent or (sacrificed
            // by an earlier cost) its last known information, which the
            // ability reads (608.2h).
            Cost::RevealChosenCreatureType => {
                if !s.object(source).is_some_and(|o| {
                    o.chosen_secretly_by == Some(player) && o.chosen_creature_type.is_some()
                }) {
                    return refuse(msg!("errors-no-secret-type"));
                }
                Box::new(move |s| {
                    let mut ty = None;
                    if let Some(o) = s.object_mut(source) {
                        o.chosen_secretly_by = None;
                        ty = o.chosen_creature_type.clone();
                    }
                    if let Some(o) = s.last_known.get_mut(&source) {
                        o.chosen_secretly_by = None;
                        ty = ty.or_else(|| o.chosen_creature_type.clone());
                    }
                    if let Some(ty) = ty {
                        s.log(msg!(
                            "log-reveals",
                            player = s.player_arg(player),
                            card = Arg::subtype(ty)
                        ));
                    }
                    Ok(vec![])
                })
            }
            // Rules 701.20a / 607.2d: likewise the player they chose.
            Cost::RevealChosenPlayer => {
                if !s.object(source).is_some_and(|o| {
                    o.player_chosen_secretly_by == Some(player) && o.chosen_player.is_some()
                }) {
                    return refuse(msg!("errors-no-secret-player"));
                }
                Box::new(move |s| {
                    let mut chosen = None;
                    if let Some(o) = s.object_mut(source) {
                        o.player_chosen_secretly_by = None;
                        chosen = o.chosen_player;
                    }
                    if let Some(o) = s.last_known.get_mut(&source) {
                        o.player_chosen_secretly_by = None;
                        chosen = chosen.or(o.chosen_player);
                    }
                    if let Some(chosen) = chosen {
                        s.log(msg!(
                            "log-reveals-chosen-player",
                            player = s.player_arg(player),
                            chosen = s.player_arg(chosen)
                        ));
                    }
                    Ok(vec![])
                })
            }
            // Rule 701.20a: the revealed card stays in hand; it's "the
            // revealed card" for the effect.
            Cost::RevealFromHand(filter) => {
                let Some(id) = revealed(payment)
                    .into_iter()
                    .find(|id| self.in_hand(s, Some(filter), *id))
                else {
                    return refuse(msg!("errors-name-reveal"));
                };
                Box::new(move |s| {
                    reveal(s, player, &[id], reveal_ends);
                    Ok(vec![id])
                })
            }
            // Rules 118.3 / 701.20a: "reveal N [filter] cards from your hand
            // [that share a color]": exactly N different cards.
            Cost::RevealCards {
                filter,
                count,
                together,
            } => {
                let ids = revealed(payment);
                let count = self.amount(s, count);
                if ids.len() as u32 != count || !distinct(&ids) {
                    return refuse(msg!("errors-reveal-count", count = count));
                }
                if !ids.iter().all(|id| self.in_hand(s, Some(filter), *id))
                    || !self.together(s, together, &ids)
                {
                    return refuse(msg!("errors-revealed-requirement"));
                }
                Box::new(move |s| {
                    reveal(s, player, &ids, reveal_ends);
                    Ok(ids)
                })
            }
            // Rule 701.4a: "behold N [quality]": that many different matching
            // cards in hand or permanents you control; each card is revealed
            // (it stays in hand) or permanent chosen; "and exile it" then
            // exiles it with the spell (607.2a, 607.2q).
            Cost::Behold {
                filter,
                count,
                exile,
            } => {
                let ids: Vec<ObjectId> = payment.each(|c| match c {
                    AdditionalCost::Behold(id) => Some(*id),
                    _ => None,
                });
                let able = crate::mechanics::behold::beholdable(s, player, filter, source);
                if ids.len() != *count as usize
                    || !distinct(&ids)
                    || !ids.iter().all(|id| able.contains(id))
                {
                    return refuse(msg!("errors-behold-count", count = *count));
                }
                Box::new(move |s| {
                    for id in ids {
                        behold(s, player, id, reveal_ends);
                        if *exile {
                            let exiled = move_each(s, &[id], |_| Zone::Exile)?;
                            exiled_with(s, source, &exiled);
                        }
                    }
                    Ok(vec![])
                })
            }
            // "Behold a [quality] or pay [mana]": the mana is added to the
            // total cost when nothing is beheld (`total_cost`).
            Cost::BeholdOrPay { filter, .. } => {
                let beheld = crate::mechanics::behold::beheld(payment);
                if let Some(id) = beheld
                    && !crate::mechanics::behold::beholdable(s, player, filter, source)
                        .contains(&id)
                {
                    return refuse(msg!("errors-cant-behold", object = id.to_string()));
                }
                Box::new(move |s| {
                    if let Some(id) = beheld {
                        behold(s, player, id, reveal_ends);
                    }
                    Ok(vec![])
                })
            }
            // Rules 601.2b / 118.8: "choose [filter]": exactly one matching
            // object (in any zone the filter names). Choosing changes
            // nothing; the spell remembers the choice (`cast_spell`).
            Cost::ChooseObject(filter) => {
                let ids: Vec<ObjectId> = payment.each(|c| match c {
                    AdditionalCost::Choose(id) => Some(*id),
                    _ => None,
                });
                if !matches!(ids.as_slice(), [id]
                    if *id != source && targets::object_matches(s, filter, *id, self.asker()))
                {
                    return refuse(msg!("errors-choose-cost-object"));
                }
                Box::new(|_| Ok(vec![]))
            }

            // A permanent you control, or ("exile a card from your graveyard
            // / hand") a card there, or ("exile a spell you control") a spell
            // on the stack. Rules 118.8 / 608.2h: "the exiled card" is the
            // one that paid the cost, found by the spell or ability and its
            // copies (707.10); rule 607.2q: exiled "with" the source.
            Cost::ExileMatching(filter) | Cost::ExilePayingItsManaCost(filter) => {
                let ids = take(&mut named.exiles, 1);
                if ids.is_empty() {
                    return refuse(msg!("errors-name-exile"));
                }
                self.exiled(s, filter, &ids)?;
                Box::new(move |s| {
                    let exiled = move_each(s, &ids, |_| Zone::Exile)?;
                    exiled_with(s, source, &exiled);
                    Ok(exiled)
                })
            }
            // Rules 118.3 / 602.2b: "exile any number of [cards] [with
            // ...]", meeting the requirement as a whole; exiled together
            // (603.2c), "with" the source (406.6, 607.2a).
            Cost::ExileAnyNumber { filter, together } => {
                let ids = take_together(&mut named.exiles, 0, together, |a| self.amount(s, a));
                self.exiled(s, filter, &ids)?;
                if !self.together(s, together, &ids) {
                    return refuse(msg!("errors-exiled-requirement"));
                }
                Box::new(move |s| {
                    for id in &ids {
                        s.log(msg!("log-exiled-as-cost", card = s.name_arg(*id)));
                    }
                    let exiled = move_each(s, &ids, |_| Zone::Exile)?;
                    exiled_with(s, source, &exiled);
                    Ok(exiled)
                })
            }
            // "Exile N [filter] or pay [mana]": the mana is added to the
            // total cost when none is named (`total_cost`).
            Cost::ExileOrPay { filter, count, .. } => {
                let ids = std::mem::take(&mut named.exiles);
                self.exiled(s, filter, &ids)?;
                if !ids.is_empty() && ids.len() != *count as usize {
                    return refuse(msg!("errors-exile-or-pay", count = *count));
                }
                Box::new(move |s| {
                    let exiled = move_each(s, &ids, |_| Zone::Exile)?;
                    exiled_with(s, source, &exiled);
                    Ok(vec![])
                })
            }
            // Rule 701.61a: forage: three cards from your graveyard (when any
            // card is named to exile), else a Food; "or pay [mana]" pays the
            // mana (in `total_cost`) when neither is named.
            Cost::Forage | Cost::ForageOrPay { .. } => {
                let exiled = take(&mut named.exiles, crate::mechanics::forage::CARDS);
                let food = match exiled.is_empty() {
                    true => take(&mut named.sacrifices, 1).first().copied(),
                    false => None,
                };
                let or_pay = matches!(cost, Cost::ForageOrPay { .. });
                crate::mechanics::forage::check(s, player, source, &exiled, food, or_pay)?;
                Box::new(move |s| {
                    for id in exiled.iter().chain(&food) {
                        still_there(s, *id)?;
                    }
                    Ok(crate::mechanics::forage::pay(s, player, &exiled, food))
                })
            }
            // Rules 701.59a-b: different cards from your graveyard (not the
            // card being cast, nor one another cost exiles) with total mana
            // value N or greater; they're exiled with the source (607.2a,
            // 607.2q) and evidence is collected.
            Cost::CollectEvidence(amount) => {
                let n = self.amount(s, amount);
                let cards = take(&mut named.evidence, 1).pop().unwrap_or_default();
                let mut excluded = vec![source];
                excluded.extend(payment.additional.iter().flat_map(|c| match c {
                    AdditionalCost::Exile(id) => vec![*id],
                    AdditionalCost::Delve(ids) => ids.clone(),
                    _ => vec![],
                }));
                crate::mechanics::collect_evidence::check(s, player, &cards, n, &excluded)?;
                Box::new(move |s| {
                    Ok(crate::mechanics::collect_evidence::pay(
                        s,
                        player,
                        &cards,
                        Some(source),
                    ))
                })
            }
            // Rules 113.6 / 113.6m: an ability whose cost moves its object
            // out of a zone works only in that zone (the battlefield or, if
            // it says so, the graveyard); the object must be there.
            Cost::ExileThis | Cost::ReturnThisToHand | Cost::PutThisOnBottomOfLibrary => {
                if !s
                    .object(source)
                    .is_some_and(|o| o.is_on_battlefield() || o.zone == Zone::Graveyard(player))
                {
                    return Err(InvalidAction::WrongZone { object: source });
                }
                Box::new(move |s| {
                    match cost {
                        Cost::ExileThis => {
                            s.log(msg!("log-exiled-as-cost", card = s.name_arg(source)));
                            move_each(s, &[source], |_| Zone::Exile)?;
                        }
                        Cost::ReturnThisToHand => {
                            move_each(s, &[source], Zone::Hand)?;
                        }
                        // Rule 401.4: on the bottom of its owner's library.
                        _ => {
                            still_there(s, source)?;
                            zones::move_to_library_bottom(s, source);
                        }
                    }
                    Ok(vec![])
                })
            }
            // "Return a [filter] you control to its owner's hand"; among the
            // objects that paid the cost, as the card each became (400.7j;
            // its last known information is kept under that id too: what it
            // was attacking, 702.49c).
            Cost::ReturnMatching { .. } | Cost::ReturnX(_) => {
                let (filter, count) = match cost {
                    Cost::ReturnMatching { filter, count } => (filter, *count),
                    // Rule 107.3a: X as announced.
                    Cost::ReturnX(filter) => (filter, x),
                    _ => unreachable!(),
                };
                let ids: Vec<ObjectId> = payment.each(|c| match c {
                    AdditionalCost::Return(id) => Some(*id),
                    _ => None,
                });
                if ids.len() != count as usize
                    || !distinct(&ids)
                    || !ids.iter().all(|id| self.own_permanent(s, filter, *id))
                {
                    return refuse(msg!("errors-name-return"));
                }
                Box::new(move |s| move_each(s, &ids, Zone::Hand))
            }
            // Rules 118.3 / 602.2b: "put [N] [filter cards] into [their
            // owner's] graveyard" or on the top or bottom of their library
            // (401.4), none already there.
            Cost::PutIntoGraveyard { filter, count, to } => {
                let ids: Vec<ObjectId> = payment.each(|c| match c {
                    AdditionalCost::PutIntoGraveyard(id) => Some(*id),
                    _ => None,
                });
                let on_top = matches!(to, CardDestination::TopOfLibrary);
                let on_bottom = matches!(to, CardDestination::BottomOfLibraryAnyOrder);
                let ok = |id: &ObjectId| {
                    s.object(*id).is_some_and(|o| match on_top || on_bottom {
                        true => !matches!(o.zone, Zone::Library(_)),
                        false => !matches!(o.zone, Zone::Graveyard(_)),
                    }) && targets::object_matches(s, filter, *id, self.asker())
                };
                if ids.len() != *count as usize || !distinct(&ids) || !ids.iter().all(ok) {
                    return refuse(msg!("errors-name-put-into-graveyard", count = *count));
                }
                Box::new(move |s| {
                    if on_bottom {
                        let mut paid = vec![];
                        for id in &ids {
                            still_there(s, *id)?;
                            paid.extend(zones::move_to_library_bottom(s, *id));
                        }
                        return Ok(paid);
                    }
                    move_each(
                        s,
                        &ids,
                        if on_top {
                            Zone::Library
                        } else {
                            Zone::Graveyard
                        },
                    )
                })
            }
            // Rules 701.17a-b: not more cards than the library holds, for all
            // such costs together (118.3). Exiled face up (406.3); "the
            // exiled cards" are what paid the cost.
            Cost::Mill(n) | Cost::ExileTopOfLibrary(n) => {
                named.from_library += *n;
                if s.player(player).library.len() < named.from_library as usize {
                    return refuse(msg!("errors-mill-cost", count = named.from_library));
                }
                if matches!(cost, Cost::Mill(_)) {
                    // "The milled card" (rule 701.17c): among what paid the
                    // cost, where it went.
                    return Ok(Box::new(move |s| {
                        let milled = crate::engine::resolve::mill(s, player, *n);
                        let milled = milled.into_iter().map(|card| (player, card)).collect();
                        Ok(crate::engine::resolve::fire_milled(s, milled))
                    }));
                }
                Box::new(move |s| {
                    let library = &s.player(player).library;
                    let top: Vec<ObjectId> = library.iter().take(*n as usize).copied().collect();
                    let mut exiled = vec![];
                    for id in top {
                        s.log(msg!("log-exiled-as-cost", card = s.name_arg(id)));
                        exiled.extend(zones::move_object(s, id, Zone::Exile));
                    }
                    Ok(exiled)
                })
            }

            // Rule 706: rolled as it's paid; its result is the ability's X
            // (`dice::result_paid`).
            Cost::RollDie { sides } => Box::new(move |s| {
                crate::mechanics::dice::roll_as_cost(s, player, *sides);
                Ok(vec![])
            }),

            // Rule 118.3b: paying life is subtracting it from the life total
            // (losing it).
            Cost::PayLife(n) => self.life(s, *n as i32, named)?,
            Cost::PayXLife => self.life(s, x as i32, named)?,
            // Rule 601.2f: the amount is locked in before anything is paid.
            Cost::PayLifeAmount(amount) => {
                let mut ctx = ResolutionContext::new(player, source);
                ctx.x = s.object(source).map_or(0, |o| o.x);
                ctx.targets = self.targets.iter().map(|t| Some(*t)).collect();
                let n = crate::engine::resolve::amount(s, &ctx, amount).max(0);
                self.life(s, n, named)?
            }
            // Rule 903.4f: no player has a commander, so it's unpayable.
            Cost::PayLifeForCommanderColors => return refuse(msg!("errors-no-commander")),
            // "Pay N life or pay [mana]", which `total_cost` adds.
            Cost::LifeOrPay { life, .. } => {
                let n = if pays_life { *life as i32 } else { 0 };
                self.life(s, n, named)?
            }
            // Rules 119.3 / 119.7: a cost that has a player who can't gain
            // life gain life can't be paid. No effect of a spell or ability
            // causes it (118.1).
            Cost::OpponentGainsLife(n) => {
                if *n > 0 && s.opponents(player).iter().any(|p| s.cant_gain_life(*p)) {
                    return refuse(msg!("errors-opponent-cant-gain-life"));
                }
                Box::new(move |s| {
                    for p in s.opponents(player) {
                        crate::engine::damage::gain_life(s, p, *n as i32, Some(source), None);
                    }
                    Ok(vec![])
                })
            }
            // Rules 107.14 / 118.3: paying energy is removing that many
            // energy counters from yourself.
            Cost::PayEnergy(_) | Cost::PayEnergyAmount(_) => {
                let n = match cost {
                    Cost::PayEnergy(n) => *n,
                    // Rules 107.3a / 601.2f: locked in before anything is
                    // paid.
                    Cost::PayEnergyAmount(amount) => self.amount(s, amount),
                    _ => unreachable!(),
                };
                named.energy += n;
                if s.player(player).energy() < named.energy {
                    return refuse(msg!("errors-need-energy", count = named.energy));
                }
                Box::new(move |s| {
                    let energy = CounterKind::energy();
                    remove_counters_from(s, Target::Player(player), &energy, n, Some(player));
                    Ok(vec![])
                })
            }

            // Rule 601.2b: "choose a number between [min] and [max]", the X
            // announced.
            Cost::ChooseX { min, max } => {
                if x < *min {
                    return refuse(msg!("errors-x-at-least", min = *min));
                }
                if x > *max {
                    return refuse(msg!("errors-x-at-most", max = *max));
                }
                Box::new(|_| Ok(vec![]))
            }

            // Rules 701.68a-b / 118.3: "blight N": N (or X) -1/-1 counters on
            // a creature you control that can have them; it's among the
            // objects that paid the cost ("the blighted creature", 701.68c).
            // "Blight N or pay [mana]" pays the mana (in `total_cost`) when
            // none is named.
            Cost::Blight(_) | Cost::BlightX { .. } | Cost::BlightOrPay { .. } => {
                let ids = take(&mut named.blights, 1);
                if ids.is_empty() && !matches!(cost, Cost::BlightOrPay { .. }) {
                    return refuse(msg!("errors-name-blight"));
                }
                let blightable = crate::mechanics::blight::blightable(s, player);
                if let Some(id) = ids.iter().find(|id| !blightable.contains(id)) {
                    return refuse(msg!("errors-not-blightable", object = id.to_string()));
                }
                // "X can't be greater than [amount]".
                if let Cost::BlightX { max } = cost {
                    let max = s.evaluate_amount(max, player, Some(source));
                    if x as i32 > max {
                        return refuse(msg!("errors-x-at-most", max = max));
                    }
                }
                let n = match cost {
                    Cost::Blight(n) | Cost::BlightOrPay { count: n, .. } => *n,
                    _ => x,
                };
                Box::new(move |s| {
                    for id in &ids {
                        s.log(msg!(
                            "log-blights",
                            player = s.player_arg(player),
                            count = n,
                            card = s.name_arg(*id)
                        ));
                        put_counters_as_cost(s, *id, &CounterKind::MinusOneMinusOne, n, player);
                    }
                    Ok(ids)
                })
            }
            // Rules 118.3 / 113.6i: counters can't be put on an object that
            // can't have them (Blightbeetle's ruling).
            Cost::PutCounter { counter, count } => {
                if s.cant_have_counters(source, counter) {
                    return refuse(msg!(
                        "errors-cant-have-counters-cost",
                        card = object_name(s, source)
                    ));
                }
                Box::new(move |s| {
                    put_counters_as_cost(s, source, counter, *count, player);
                    Ok(vec![])
                })
            }
            // Rule 122.1: removing counters as a cost needs that many.
            Cost::RemoveCounters { .. } | Cost::RemoveXCounters(_) => {
                let (counter, n) = match cost {
                    Cost::RemoveCounters { counter, count } => (counter, *count),
                    Cost::RemoveXCounters(counter) => (counter, x),
                    _ => unreachable!(),
                };
                if s.object(source).is_none_or(|o| o.counter(counter) < n) {
                    return refuse(msg!(
                        "errors-need-counters",
                        counters = crate::queries::describe::counters_in_words(n, counter)
                    ));
                }
                if n > 0 && s.cant_lose_counters(source, counter) {
                    return refuse(msg!(
                        "errors-cant-lose-counters",
                        card = object_name(s, source)
                    ));
                }
                Box::new(move |s| {
                    remove_counters(s, source, counter, n, Some(player));
                    Ok(vec![])
                })
            }
            Cost::RemoveCountersFrom {
                from,
                counter,
                count,
                one_object,
            } => {
                let count = self.amount(s, count);
                self.check_counters_removed(s, from, counter.as_ref(), count, *one_object)?;
                Box::new(move |s| {
                    for (id, kind, n) in counters_removed(payment) {
                        remove_counters(s, id, &kind, n, Some(player));
                    }
                    Ok(vec![])
                })
            }
            Cost::Loyalty(change) => {
                self.check_loyalty(s, *change)?;
                // Rules 606.4 / 122.6: the cost is putting on or removing
                // loyalty counters, as anything else would (so replacement
                // effects and triggers apply).
                Box::new(move |s| {
                    let n = change.unsigned_abs();
                    if *change > 0 {
                        put_counters_as_cost(s, source, &CounterKind::Loyalty, n, player);
                    } else if *change < 0 {
                        remove_counters(s, source, &CounterKind::Loyalty, n, Some(player));
                    }
                    Ok(vec![])
                })
            }

            // Rule 701.3d: only something attached can become unattached.
            Cost::Unattach(filter) => {
                let attached = attached_for_cost(s, player, source, filter);
                if attached.is_empty() {
                    return refuse(msg!("errors-nothing-to-unattach"));
                }
                let Some(id) = to_unattach(&attached, payment) else {
                    return refuse(msg!("errors-name-unattach"));
                };
                Box::new(move |s| {
                    still_there(s, id)?;
                    zones::unattach(s, id);
                    Ok(vec![id])
                })
            }
            // Rules 701.43a-c: only a permanent can be exerted (tapped or
            // already exerted, it still can); it won't untap during its
            // controller's next untap step, even if the ability is countered.
            Cost::ExertThis => {
                if !s.object(source).is_some_and(|o| o.is_on_battlefield()) {
                    return refuse(msg!("errors-exert-permanent"));
                }
                Box::new(move |s| {
                    crate::mechanics::exert::exert(s, player, source);
                    Ok(vec![])
                })
            }
        })
    }

    /// Rules 701.9b / 118.3: the cards in hand a random discard for this cost
    /// picks among: not the source itself (601.2a), nor one the payment names
    /// for another cost, which is paid first (601.2h: in any order).
    fn random_discards_among(&self, s: &GameState) -> Vec<ObjectId> {
        let named: Vec<ObjectId> = self.payment.each(|c| match c {
            AdditionalCost::Discard(id) | AdditionalCost::Exile(id) => Some(*id),
            _ => None,
        });
        s.player(self.player)
            .hand
            .iter()
            .copied()
            .filter(|id| *id != self.source && !named.contains(id))
            .collect()
    }

    /// Rules 209.2 / 306.5d / 606.3: a loyalty ability (one with a loyalty
    /// symbol in its cost), once per permanent per turn (or N times, the most
    /// any "N times this turn rather than only once" effect on it allows),
    /// plus one more for each effect letting it be activated "as though none
    /// of its loyalty abilities have been activated this turn".
    fn check_loyalty(&self, s: &GameState, change: i32) -> Result<(), InvalidAction> {
        let source = self.source;
        let activated = s.history.this_turn.count(
            crate::event::EventKind::AbilityActivated,
            |e| matches!(e, GameEvent::AbilityActivated { source: src, loyalty: true, .. } if *src == source),
        );
        let (each_turn, extra) = loyalty_activation_statics(s, self.player, source);
        let times = each_turn.into_iter().max().unwrap_or(1).max(1);
        if activated >= times + extra {
            return Err(InvalidAction::LoyaltyAlreadyActivated { object: source });
        }
        // Rule 606.6: a negative cost needs that many counters.
        let has = s
            .object(source)
            .map_or(0, |o| o.counter(&CounterKind::Loyalty));
        if (has as i32) < -change {
            return Err(InvalidAction::NotEnoughLoyalty { object: source });
        }
        if change < 0 && s.cant_lose_counters(source, &CounterKind::Loyalty) {
            return refuse(msg!(
                "errors-cant-lose-counters",
                card = object_name(s, source)
            ));
        }
        Ok(())
    }

    /// Rule 122.1: "remove N [kind] counters from [among] [filter]": the
    /// named counters are exactly N, of the stated kind, each on a permanent
    /// you control matching the filter that has that many; all on the same
    /// one with `one_object` ("from a [filter]").
    fn check_counters_removed(
        &self,
        s: &GameState,
        from: &ObjectFilter,
        counter: Option<&CounterKind>,
        count: u32,
        one_object: bool,
    ) -> Result<(), InvalidAction> {
        let named = counters_removed(self.payment);
        if named.iter().map(|(_, _, n)| *n).sum::<u32>() != count {
            return refuse(msg!("errors-name-counters", count = count));
        }
        if one_object && named.windows(2).any(|two| two[0].0 != two[1].0) {
            return refuse(msg!("errors-counters-from-one-object"));
        }
        for (id, kind, _) in &named {
            let wanted: u32 = named
                .iter()
                .filter(|(o, k, _)| o == id && k == kind)
                .map(|(_, _, n)| *n)
                .sum();
            if !(counter.is_none_or(|c| c == kind)
                && s.object(*id).is_some_and(|o| o.counter(kind) >= wanted)
                && counters_removable_for_cost(s, self.player, from, *id, self.source))
            {
                return refuse(msg!("errors-lacks-counters", card = object_name(s, *id)));
            }
            if s.cant_lose_counters(*id, kind) {
                return refuse(msg!(
                    "errors-cant-lose-counters",
                    card = object_name(s, *id)
                ));
            }
        }
        Ok(())
    }
}

/// Rule 701.20a: `player` reveals these cards, which stay where they are.
fn reveal(s: &mut GameState, player: PlayerId, ids: &[ObjectId], until: RevealEnds) {
    for id in ids {
        s.log(msg!(
            "log-reveals",
            player = s.player_arg(player),
            card = s.name_arg(*id)
        ));
    }
    show(s, ids, None, until);
}

/// Rule 701.4a.
fn behold(s: &mut GameState, player: PlayerId, id: ObjectId, until: RevealEnds) {
    s.log(msg!(
        "log-beholds",
        player = s.player_arg(player),
        card = s.name_arg(id)
    ));
    show(s, &[id], None, until);
}

/// Rules 607.2a / 607.2q: `cards` are exiled "with" `source`.
fn exiled_with(s: &mut GameState, source: ObjectId, cards: &[ObjectId]) {
    if let Some(o) = s.object_mut(source) {
        o.exiled_with.extend(cards);
    }
}

/// The cards a payment names to reveal.
fn revealed(payment: &Payment) -> Vec<ObjectId> {
    payment.each(|c| match c {
        AdditionalCost::Reveal(id) => Some(*id),
        _ => None,
    })
}

/// The permanents a payment names to tap.
fn all_tapped(payment: &Payment) -> Vec<ObjectId> {
    let named: Vec<Vec<ObjectId>> = payment.each(|c| match c {
        AdditionalCost::Tap(ids) => Some(ids.clone()),
        _ => None,
    });
    named.concat()
}

/// The permanents a payment names to untap for an "untap N tapped
/// [filter]" cost.
fn untapped(payment: &Payment) -> Vec<ObjectId> {
    let named: Vec<Vec<ObjectId>> = payment.each(|c| match c {
        AdditionalCost::Untap(ids) => Some(ids.clone()),
        _ => None,
    });
    named.concat()
}

/// The counters a payment names for a "remove counters" cost.
fn counters_removed(payment: &Payment) -> Vec<(ObjectId, CounterKind, u32)> {
    let named: Vec<Vec<_>> = payment.each(|c| match c {
        AdditionalCost::RemoveCountersOfKind(v) => Some(v.clone()),
        _ => None,
    });
    named.concat()
}

/// Rules 119.4 / 119.4b / 119.8: whether `player` can't pay a nonzero
/// amount of life: their life total can't change, or an effect says
/// players can't pay life for what the cost is `paying` for
/// (`StaticAbility::PlayersCantPayForCosts`).
pub(crate) fn cant_pay_life(s: &GameState, player: PlayerId, paying: CostFor) -> bool {
    s.cant_lose_life(player)
        || match paying {
            CostFor::SpellOrAbility => s.players_cant_pay_life_for_costs(false),
            CostFor::ManaAbility => s.players_cant_pay_life_for_costs(true),
            CostFor::Other => false,
        }
}

/// What players can't sacrifice for what `paying` names, as its costs begin
/// to be paid (`StaticAbility::PlayersCantPayForCosts`): the permanent that
/// says so can't be sacrificed for them either.
pub(crate) fn sacrifice_bans(
    s: &GameState,
    paying: CostFor,
) -> Vec<(ObjectFilter, PlayerId, ObjectId)> {
    match paying {
        CostFor::SpellOrAbility => s.cant_sacrifice_for_costs(false),
        CostFor::ManaAbility => s.cant_sacrifice_for_costs(true),
        CostFor::Other => vec![],
    }
}

/// Rules 101.2 / 118.3 / 603.10a: refuses when a permanent `player`
/// sacrificed paying a cost (the sacrifices recorded since the turn's event
/// `since`) is one the `bans` that held as they began paying say players
/// can't sacrifice for that ([`sacrifice_bans`]), judged as it last existed.
pub(crate) fn check_sacrifice_ban(
    s: &GameState,
    player: PlayerId,
    since: usize,
    bans: &[(ObjectFilter, PlayerId, ObjectId)],
) -> Result<(), InvalidAction> {
    if bans.is_empty() {
        return Ok(());
    }
    for e in s.history.this_turn.since(since).iter() {
        let crate::event::GameEvent::Sacrificed {
            object,
            player: by,
            last_known,
            ..
        } = e
        else {
            continue;
        };
        if *by != player {
            continue;
        }
        for (filter, controller, source) in bans {
            if targets::matches_characteristics_then(
                s,
                filter,
                &last_known.card,
                last_known.controller,
                last_known.token,
                *object,
                Asker::new(*controller, Some(*source)),
            ) {
                return Err(InvalidAction::CannotPayCost {
                    reason: crate::i18n::msg!(
                        "errors-cant-sacrifice-for-costs",
                        source = crate::error::object_name(s, *source)
                    ),
                });
            }
        }
    }
    Ok(())
}

/// Rules 118.3 / 601.2b / 602.2b: what an exile cost (`Cost::ExileMatching`,
/// `Cost::ExileAnyNumber`, ...) may exile for `player`: a permanent they
/// control or a card in their graveyard (702.167a: craft's materials come
/// "from among permanents you control and/or cards in your graveyard"),
/// or, when the filter is of cards in a graveyard, a card in any
/// graveyard, its owner left to the filter's own predicates ("exile a
/// Fungus card from a graveyard", "... from your graveyard"); or, when the
/// filter is of cards in hand ("exile any number of white cards from your
/// hand"), a card in their hand other than `source`, the spell being cast
/// (601.2a: it's on the stack by then). A cost naming one object ("exile
/// [this Equipment]", in an ability it grants: 201.5a) exiles it whoever
/// controls it.
pub(crate) fn exilable_for_cost(
    s: &GameState,
    player: PlayerId,
    filter: &ObjectFilter,
    id: ObjectId,
    source: ObjectId,
) -> bool {
    s.object(id).is_some_and(|o| {
        let named = || {
            filter
                .all
                .contains(&crate::target::Predicate::ObjectIn(vec![id]))
        };
        (o.is_on_battlefield() && (o.controller == player || named()))
            || o.zone == Zone::Graveyard(player)
            || (filter.zone == FilterZone::Graveyard && matches!(o.zone, Zone::Graveyard(_)))
            || (filter.zone == FilterZone::Hand && o.zone == Zone::Hand(player) && id != source)
            || spell_exilable_for_cost(filter, o, player)
    })
}

/// Rules 118.3 / 601.2h: "exile a [filter] spell you control" as a cost: a
/// spell on the stack (a copy too) controlled by the player paying, when
/// the cost's filter names the stack (Nivmagus Elemental's rulings: the
/// spell, not a card in another zone).
fn spell_exilable_for_cost(
    filter: &ObjectFilter,
    o: &crate::object::GameObject,
    player: PlayerId,
) -> bool {
    filter.zone == FilterZone::Stack && o.zone == Zone::Stack && o.controller == player
}

/// Rule 122.1: "remove N [kind] counters from [among] [filter]": the named
/// counters are exactly N, of the stated kind, each on a permanent you
/// control matching the filter that has that many.
/// Rules 118.3 / 122.1: whether `player` may remove counters from `id` to
/// pay a "remove counters from [filter]" cost: the filter decides where
/// (a permanent, or a card elsewhere: "a suspended card you own",
/// 702.62b), and the player pays only with what's theirs: a permanent
/// they control, a card they own.
pub(crate) fn counters_removable_for_cost(
    s: &GameState,
    player: PlayerId,
    from: &ObjectFilter,
    id: ObjectId,
    source: ObjectId,
) -> bool {
    s.object(id).is_some_and(|o| {
        if o.is_on_battlefield() {
            o.controller == player
        } else {
            o.owner == player
        }
    }) && targets::object_matches(s, from, id, Asker::new(player, Some(source)))
}

/// Rules 118.3 / 508.1h: the permanents the payment names to tap, and those
/// among them tapped for `cost`, one of `costs`: all of them, or, when
/// several costs each tap a number of permanents (two creatures attacking
/// that each ask for one), the next that many, in the order named.
fn tapped_for_cost(
    costs: &[Cost],
    cost: &Cost,
    payment: &Payment,
) -> (Vec<ObjectId>, std::ops::Range<usize>) {
    let named: Vec<ObjectId> = payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Tap(ids) => Some(ids.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    let several: Vec<&Cost> = costs
        .iter()
        .filter(|c| matches!(c, Cost::TapMatching { .. }))
        .collect();
    let all = named.len();
    let range = match several.iter().position(|c| std::ptr::eq(*c, cost)) {
        Some(nth) if several.len() > 1 => {
            let count = |c: &&Cost| match c {
                Cost::TapMatching { count, .. } => *count,
                _ => 0,
            };
            let start: usize = several[..nth].iter().map(count).sum();
            // Any named beyond what the costs ask for fail the last one.
            let end = if nth + 1 == several.len() {
                all
            } else {
                start + count(&several[nth])
            };
            start.min(all)..end.min(all)
        }
        _ => 0..all,
    };
    (named, range)
}

/// Rule 701.3d: the attached Auras and Equipment an "Unattach [permanent]"
/// cost of `source`'s ability may be paid with.
pub(crate) fn attached_for_cost(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    filter: &ObjectFilter,
) -> Vec<ObjectId> {
    targets::matching_objects(s, filter, Asker::new(player, Some(source)))
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.attached_to.is_some()))
        .collect()
}

/// The one of `attached` that `payment` unattaches: the one it names, or
/// the only one there is.
fn to_unattach(attached: &[ObjectId], payment: &Payment) -> Option<ObjectId> {
    let named = payment.each(|c| match c {
        AdditionalCost::Unattach(id) => Some(*id),
        _ => None,
    });
    match (named.as_slice(), attached) {
        ([id], _) if attached.contains(id) => Some(*id),
        ([], [id]) => Some(*id),
        _ => None,
    }
}

/// Rules 601.2b / 601.2d / 602.2b: the objects `payment` will pay the
/// `costs` of `source`'s ability with, known before they're paid, for a
/// target or a division that reads them ("damage equal to that Equipment's
/// mana value divided as you choose among ...").
pub(crate) fn to_be_paid_with(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    costs: &[Cost],
    payment: &Payment,
) -> Vec<ObjectId> {
    let mut paid = crate::engine::casting::named_for_costs(payment);
    for cost in costs {
        if let Cost::Unattach(filter) = cost {
            paid.extend(to_unattach(
                &attached_for_cost(s, player, source, filter),
                payment,
            ));
        }
    }
    paid
}

/// Rules 118.1 / 614.16: counters put on `id` to pay a cost, which no effect
/// puts there.
fn put_counters_as_cost(
    s: &mut GameState,
    id: ObjectId,
    counter: &CounterKind,
    count: u32,
    by: PlayerId,
) -> u32 {
    put_counters_from(s, id, counter, count, by, CountersFrom::CostOrGame)
}
