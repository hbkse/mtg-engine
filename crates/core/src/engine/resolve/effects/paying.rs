//! Costs paid as an instruction is followed.

use super::super::Progress;
use super::super::context::{
    amount, condition_holds_with, matching, object_ids, per_player, players,
};
use super::impossible;
use crate::ability::StaticAbility;
use crate::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use crate::engine::asker::Asker;
use crate::engine::{targets, triggers};
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::state::{EffectChoice, GameState, ResolutionContext};
use crate::target::ObjectFilter;
use crate::zone::Zone;
use std::collections::VecDeque;

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(
    s: &mut GameState,
    effect: &Effect,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    match effect {
        // Rules 118.12 / 101.4: each player in turn order may pay, also once
        // another has (Dash Hopes's ruling).
        Effect::AnyPlayerMayPay {
            cost,
            then,
            otherwise,
        } => {
            // What follows once a player has paid, and once none has.
            let (mut paid, mut declined) = (then.clone(), otherwise.clone());
            for p in s.apnap_order().into_iter().rev() {
                let ask = |then: &Option<Box<Effect>>, otherwise: &Option<Box<Effect>>| {
                    Some(Box::new(Effect::PayOrElse {
                        payer: PlayerRef::Specific(p),
                        cost: cost.clone(),
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }))
                };
                (paid, declined) = (ask(&paid, &paid), ask(&paid, &declined));
            }
            if let Some(first) = declined {
                queue.push_front(*first);
            }
        }
        Effect::PayOrElse {
            payer,
            cost,
            then,
            otherwise,
        } => {
            let Some(p) = per_player(s, ctx, *payer, queue, |p| Effect::PayOrElse {
                payer: PlayerRef::Specific(p),
                cost: cost.clone(),
                then: then.clone(),
                otherwise: otherwise.clone(),
            }) else {
                return Progress::Continue;
            };
            // Rules 118.12 / 608.2c: "if you do, ... the sacrificed
            // creature": what the payment does, from here to the start of
            // `then`, is `Name::PAID`.
            let named: Option<Box<Effect>>;
            let then = match then {
                Some(next) if crate::walk::reads_name(next, Name::PAID) => {
                    ctx.start_naming();
                    named = Some(Box::new(Effect::Sequence(vec![
                        Effect::Name(Name::PAID),
                        (**next).clone(),
                    ])));
                    &named
                }
                _ => then,
            };
            // Rules 702.30a / 118.9: an echo cost (the payment that is
            // followed by `EchoPaid`) the payer may pay another way.
            if matches!(then.as_deref(), Some(Effect::EchoPaid)) {
                let alternatives = alternative_echo_costs(s, p, ctx.source);
                if !alternatives.is_empty() {
                    queue.push_front(Effect::PayOrElse {
                        payer: PlayerRef::Specific(p),
                        cost: ResolutionCost::OneOf(
                            std::iter::once(cost.clone()).chain(alternatives).collect(),
                        ),
                        // Offered once: the cost chosen is asked for as a
                        // payment followed by this, not by `EchoPaid` alone.
                        then: Some(Box::new(Effect::Sequence(vec![Effect::EchoPaid]))),
                        otherwise: otherwise.clone(),
                    });
                    return Progress::Continue;
                }
            }
            // Rule 118.12: the player decides whether to pay as this resolves.
            let choice = match cost {
                ResolutionCost::Mana { mana, life } => EffectChoice::PayCost {
                    mana: mana.clone(),
                    life: *life,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: false,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: None,
                    any_number_of_times: false,
                    wanted: None,
                },
                // Rules 107.1c / 107.3: an X paid only with this color.
                ResolutionCost::AnyAmountOf(color) => EffectChoice::PayCost {
                    mana: vec![crate::mana::ManaSymbol::X].into(),
                    life: 0,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: false,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: Some(*color),
                    any_number_of_times: false,
                    wanted: None,
                },
                // Rule 118.12: the cost, as many times as the payer says.
                ResolutionCost::ManaAnyNumberOfTimes(mana) => EffectChoice::PayCost {
                    mana: mana.clone(),
                    life: 0,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: false,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: None,
                    any_number_of_times: true,
                    wanted: None,
                },
                // Rules 118.12 / 118.3: mana and cards from the graveyard,
                // paid together; too few cards there can't pay it.
                ResolutionCost::ManaAndExileFromGraveyard { mana, count } => {
                    if s.player(p).graveyard.len() < *count as usize {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::PayCost {
                        mana: mana.clone(),
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: *count,
                        collect_evidence: None,
                        exile: vec![],
                        sacrifice: vec![],
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: None,
                    }
                }
                // Rules 118.12 / 118.3 / 701.21a: mana and a permanent the
                // payer controls (not one that can't be sacrificed), paid
                // together; with none, it can't be paid.
                ResolutionCost::ManaAndSacrifice { mana, filter: f } => {
                    let candidates: Vec<ObjectId> = matching(s, ctx, f)
                        .into_iter()
                        .filter(|id| {
                            s.object(*id)
                                .is_some_and(|o| o.is_on_battlefield() && o.controller == p)
                        })
                        .filter(|id| !s.cant_be_sacrificed(*id))
                        .collect();
                    if candidates.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::PayCost {
                        mana: mana.clone(),
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: 0,
                        collect_evidence: None,
                        exile: vec![],
                        sacrifice: candidates,
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: ctx.wanted(s, f, ctx.controller),
                    }
                }
                // Rule 118.12: generic mana computed now (608.2h).
                ResolutionCost::ManaAmount { amount: n } => {
                    let n = amount(s, ctx, n).max(0) as u32;
                    let mut mana = crate::mana::ManaCost::default();
                    mana.add_generic(n);
                    EffectChoice::PayCost {
                        mana,
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: 0,
                        collect_evidence: None,
                        exile: vec![],
                        sacrifice: vec![],
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: None,
                    }
                }
                // Rules 118.12 / 202.1: an object's mana cost, reduced by
                // generic mana only (118.7a); 118.6: no mana cost can't be
                // paid. Rule 107.3h: X is 0 unless the object is a spell on
                // the stack, whose X is the one chosen as it was cast.
                ResolutionCost::ManaCostOf { of, reduced_by } => {
                    let cost = object_ids(s, ctx, of).first().and_then(|id| {
                        let spell_x = s.object(*id).filter(|o| o.zone == Zone::Stack).map(|o| o.x);
                        // Rules 202.1 / 708.2: its mana cost now (a
                        // face-down spell or permanent has none), or as it
                        // last existed.
                        s.object(*id)
                            .filter(|o| o.is_on_battlefield() || o.zone == Zone::Stack)
                            .and_then(|_| s.characteristics_arc(*id))
                            .or_else(|| {
                                s.last_known_object(*id)
                                    .or_else(|| s.object(*id))
                                    .map(|o| o.card.clone())
                            })
                            .and_then(|c| c.mana_cost.clone())
                            .map(|cost| (cost, spell_x.unwrap_or(0)))
                    });
                    let Some((mut mana, x)) = cost else {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    };
                    for m in &mut mana.symbols {
                        if *m == crate::mana::ManaSymbol::X {
                            *m = crate::mana::ManaSymbol::Generic(x);
                        }
                    }
                    mana.symbols
                        .retain(|m| *m != crate::mana::ManaSymbol::Generic(0));
                    crate::engine::casting::reduce_generic(&mut mana, *reduced_by);
                    EffectChoice::PayCost {
                        mana,
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: 0,
                        collect_evidence: None,
                        exile: vec![],
                        sacrifice: vec![],
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: None,
                    }
                }
                // Rules 118.12 / 701.9a: a matching card in hand, if any.
                ResolutionCost::DiscardMatching { filter: f } => {
                    let candidates: Vec<ObjectId> = s
                        .player(p)
                        .hand
                        .iter()
                        .copied()
                        .filter(|id| {
                            targets::matches_ignoring_zone(s, f, *id, Asker::of(ctx).as_player(p))
                        })
                        .collect();
                    if candidates.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::SacrificeOrDiscard {
                        candidates,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        sacrifice: None,
                        discard: ctx.wanted(s, f, p),
                    }
                }
                // Rule 119.4: life equal to an amount computed now.
                ResolutionCost::Life { amount: n } => EffectChoice::PayCost {
                    mana: crate::mana::ManaCost::default(),
                    life: amount(s, ctx, n).max(0),
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: false,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: None,
                    any_number_of_times: false,
                    wanted: None,
                },
                // Rules 701.9b / 118.3: a random discard needs the cards.
                ResolutionCost::DiscardAtRandom { count }
                    if s.player(p).hand.len() < *count as usize =>
                {
                    if let Some(next) = otherwise {
                        queue.push_front((**next).clone());
                    }
                    return Progress::Continue;
                }
                // Rules 107.14 / 118.3: energy computed now (608.2h); a
                // player with fewer counters can't pay it, so the choice is
                // only whether to pay.
                ResolutionCost::Energy { amount: n } => {
                    let n = amount(s, ctx, n).max(0);
                    if s.player(p).energy() < n as u32 {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::ChooseCost {
                        options: vec![ResolutionCost::Energy {
                            amount: Amount::Fixed(n),
                        }],
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 107.14 / 118.12: any amount of the payer's energy,
                // one option per amount; what follows has the amount paid
                // as X (the payment sets "that many", `Amount::LastCount`).
                // Paying none is not paying.
                ResolutionCost::AnyAmountOfEnergy => {
                    let has = s.player(p).energy() as i32;
                    if has == 0 {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::ChooseCost {
                        options: (1..=has)
                            .map(|n| ResolutionCost::Energy {
                                amount: Amount::Fixed(n),
                            })
                            .collect(),
                        then: Some(Box::new(Effect::Sequence(
                            std::iter::once(Effect::SetX(Amount::LastCount))
                                .chain(then.as_ref().map(|e| (**e).clone()))
                                .collect(),
                        ))),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 119.4 / 107.1c / 118.12: any amount of life up to
                // the payer's life total, one option per amount (119.8: none
                // if their life total can't change); paying none is not
                // paying.
                ResolutionCost::AnyAmountOfLife => {
                    let most = if crate::engine::costs::cant_pay_life(
                        s,
                        p,
                        crate::engine::costs::CostFor::Other,
                    ) {
                        0
                    } else {
                        s.player(p).life.max(0)
                    };
                    if most == 0 {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::ChooseCost {
                        options: (1..=most)
                            .map(|n| ResolutionCost::Life {
                                amount: Amount::Fixed(n),
                            })
                            .collect(),
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 118.12 / 122.1f: nothing more to choose than whether
                // to pay; 118.12a: or which of several costs.
                ResolutionCost::DiscardAtRandom { .. } | ResolutionCost::Poison { .. } => {
                    EffectChoice::ChooseCost {
                        options: vec![cost.clone()],
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 118.12 / 118.3: every part together, or none.
                ResolutionCost::All(parts) => match all_parts(s, ctx, p, parts, then, otherwise) {
                    Some(choice) => choice,
                    None => {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                },
                ResolutionCost::OneOf(options) => EffectChoice::ChooseCost {
                    options: options.clone(),
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                },
                // Rules 702.24a / 608.2h: the cost that many times, as one
                // cost paid whole or not at all.
                ResolutionCost::Times { cost: each, times } => {
                    let n = amount(s, ctx, times).max(0);
                    let next = match times_cost(each, n) {
                        // Paying it zero times is paying it.
                        _ if n == 0 => then.as_deref().cloned(),
                        Some(cost) => Some(Effect::PayOrElse {
                            payer: PlayerRef::Specific(p),
                            cost,
                            then: then.clone(),
                            otherwise: otherwise.clone(),
                        }),
                        // Rule 118.3: a form it can't multiply can't be paid.
                        None => otherwise.as_deref().cloned(),
                    };
                    if let Some(next) = next {
                        queue.push_front(next);
                    }
                    return Progress::Continue;
                }
                // Rules 118.1 / 118.3: an action the payer can take, or not.
                ResolutionCost::Perform { payable, effect } => {
                    // The payer is "that player" to the whole cost.
                    let mut payer = ctx.clone();
                    payer.that_player = Some(p);
                    if impossible(s, &payer, effect)
                        || payable
                            .as_ref()
                            .is_some_and(|c| !condition_holds_with(s, c, &payer))
                    {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::ChooseCost {
                        options: vec![cost.clone()],
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rule 701.67a: a waterbend cost, paid as it resolves.
                ResolutionCost::Waterbend { mana } => EffectChoice::PayCost {
                    mana: mana.clone(),
                    life: 0,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: true,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: None,
                    any_number_of_times: false,
                    wanted: None,
                },
                ResolutionCost::Discard { count } => {
                    if s.player(p).hand.len() < *count as usize {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::Discard {
                        count: *count as usize,
                        optional: true,
                        up_to: false,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 701.21a / 701.9a: a matching permanent the payer
                // controls or card in their hand.
                ResolutionCost::SacrificeOrDiscard { sacrifice, discard } => {
                    let mut candidates: Vec<ObjectId> = matching(s, ctx, sacrifice)
                        .into_iter()
                        .filter(|id| {
                            s.object(*id)
                                .is_some_and(|o| o.is_on_battlefield() && o.controller == p)
                                && !s.cant_be_sacrificed(*id)
                        })
                        .collect();
                    candidates.extend(s.player(p).hand.iter().copied().filter(|id| {
                        targets::matches_ignoring_zone(s, discard, *id, Asker::of(ctx).as_player(p))
                    }));
                    if candidates.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::SacrificeOrDiscard {
                        candidates,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        sacrifice: ctx.wanted(s, sacrifice, ctx.controller),
                        discard: ctx.wanted(s, discard, p),
                    }
                }
                // Rule 701.4a: with nothing to behold, it can't be done.
                ResolutionCost::Behold { filter: f } => {
                    let candidates = crate::mechanics::behold::beholdable(s, p, f, ctx.source);
                    if candidates.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::Behold {
                        candidates,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        wanted: ctx.wanted(s, f, p),
                    }
                }
                // Rules 701.61a / 118.12a / 118.3: the ways the payer can
                // forage now; paying is foraging.
                ResolutionCost::Forage => {
                    let mut options = vec![];
                    if s.player(p).graveyard.len() >= crate::mechanics::forage::CARDS {
                        options.push(ResolutionCost::ManaAndExileFromGraveyard {
                            mana: crate::mana::ManaCost::default(),
                            count: crate::mechanics::forage::CARDS as u32,
                        });
                    }
                    let food = crate::mechanics::forage::food();
                    if matching(s, ctx, &food).into_iter().any(|id| {
                        s.object(id).is_some_and(|o| o.controller == p) && !s.cant_be_sacrificed(id)
                    }) {
                        options.push(ResolutionCost::Sacrifice { filter: food });
                    }
                    if options.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    let foraged = Effect::Foraged {
                        player: PlayerRef::Specific(p),
                    };
                    let then = match then {
                        Some(t) => Effect::seq(vec![foraged, (**t).clone()]),
                        None => foraged,
                    };
                    EffectChoice::ChooseCost {
                        options,
                        then: Some(Box::new(then)),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 701.59a-b / 118.12: N computed now (608.2h); without
                // enough mana value in the payer's graveyard, or with an
                // object it also exiles gone, it can't be paid.
                ResolutionCost::CollectEvidence {
                    amount: n,
                    and_exile,
                } => {
                    let n = amount(s, ctx, n).max(0) as u32;
                    let exile: Vec<ObjectId> = and_exile
                        .as_ref()
                        .map(|o| object_ids(s, ctx, o))
                        .unwrap_or_default();
                    let exile_ok = and_exile.is_none()
                        || (!exile.is_empty()
                            && exile
                                .iter()
                                .all(|id| s.object(*id).is_some_and(|o| o.zone != Zone::Exile)));
                    if !exile_ok
                        || !crate::mechanics::collect_evidence::can_collect(s, p, n, &exile)
                    {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::PayCost {
                        mana: crate::mana::ManaCost::default(),
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: 0,
                        collect_evidence: Some(n),
                        exile,
                        sacrifice: vec![],
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: None,
                    }
                }
                ResolutionCost::Sacrifice { filter: f }
                | ResolutionCost::SacrificeSeveral { filter: f, .. } => {
                    let count = match cost {
                        ResolutionCost::SacrificeSeveral { count, .. } => (*count).max(1) as usize,
                        _ => 1,
                    };
                    // Rules 701.21a / 101.2: not one that can't be sacrificed.
                    let candidates: Vec<ObjectId> = matching(s, ctx, f)
                        .into_iter()
                        .filter(|id| s.object(*id).is_some_and(|o| o.controller == p))
                        .filter(|id| !s.cant_be_sacrificed(*id))
                        .collect();
                    // Rule 118.3: a cost can't be paid without the resources.
                    if candidates.len() < count {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::Sacrifice {
                        count,
                        candidates,
                        optional: true,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        wanted: ctx.wanted(s, f, ctx.controller),
                    }
                }
            };
            return Progress::Pause { player: p, choice };
        }
        Effect::GrantSpecialAction { cost, effect } => {
            s.special_actions.push(crate::state::SpecialActionGrant {
                controller: ctx.controller,
                source: ctx.source,
                source_name: s.name_of(ctx.source),
                cost: cost.clone(),
                effect: (**effect).clone(),
                targets: ctx.targets.clone(),
                stops: None,
                costs: vec![],
                ends: None,
            });
        }
        // Rule 116.2c: "unless [payer] pays [cost] before that step": a
        // special action stopping the delayed triggered ability just
        // created (603.7) from triggering.
        Effect::MayPayToStopDelayedTrigger { payer, cost } => {
            let payers = players(s, ctx, *payer);
            let key = s.next_timestamp;
            let Some(delayed) = s
                .delayed_triggers
                .last_mut()
                .filter(|d| d.source == ctx.source && d.key.is_none())
            else {
                return Progress::Continue;
            };
            delayed.key = Some(key);
            s.next_timestamp += 1;
            for p in payers {
                s.special_actions.push(crate::state::SpecialActionGrant {
                    controller: p,
                    source: ctx.source,
                    source_name: s.name_of(ctx.source),
                    cost: cost.clone(),
                    effect: Effect::Sequence(vec![]),
                    targets: ctx.targets.clone(),
                    stops: Some(key),
                    costs: vec![],
                    ends: None,
                });
            }
        }
        // Rule 116.2c: "you may pay [cost] to end this effect".
        Effect::MayPayToEnd { effect, cost } => {
            let key = s.next_timestamp;
            s.next_timestamp += 1;
            crate::engine::resolve::execute(s, effect, ctx);
            let mut made = false;
            for e in &mut s.continuous_effects {
                if e.timestamp > key && e.key.is_none() {
                    e.key = Some(key);
                    made = true;
                }
            }
            if made {
                s.special_actions.push(crate::state::SpecialActionGrant {
                    controller: ctx.controller,
                    source: ctx.source,
                    source_name: s.name_of(ctx.source),
                    cost: cost.clone(),
                    costs: vec![],
                    effect: Effect::Sequence(vec![]),
                    targets: vec![],
                    stops: None,
                    ends: Some(key),
                });
            }
        }
        // Rule 702.24a: "whenever you pay this enchantment's cumulative
        // upkeep", with the mana the payment spent.
        Effect::CumulativeUpkeepPaid => {
            triggers::fire(
                s,
                crate::event::GameEvent::CumulativeUpkeepPaid {
                    object: ctx.source,
                    mana: ctx.mana_paid.clone(),
                },
            );
        }
        // Rule 702.24a: "when a player doesn't pay this enchantment's
        // cumulative upkeep".
        Effect::CumulativeUpkeepUnpaid => {
            triggers::fire(
                s,
                crate::event::GameEvent::CumulativeUpkeepUnpaid {
                    object: ctx.source,
                    player: ctx.controller,
                },
            );
        }
        // Rule 702.30a: "when this creature's echo cost is paid".
        Effect::EchoPaid => {
            triggers::fire(s, crate::event::GameEvent::EchoPaid { object: ctx.source });
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rule 702.24a: `cost` paid `n` times, as one cost (`ResolutionCost::Times`),
/// for the forms that multiply; `None` for another.
fn times_cost(cost: &ResolutionCost, n: i32) -> Option<ResolutionCost> {
    let n = n.max(0);
    Some(match cost {
        ResolutionCost::Mana { mana, life } => ResolutionCost::Mana {
            mana: (0..n)
                .flat_map(|_| mana.symbols.iter().cloned())
                .collect::<Vec<_>>()
                .into(),
            life: life * n,
        },
        ResolutionCost::ManaAmount { amount } => ResolutionCost::ManaAmount {
            amount: Amount::Scaled(Box::new(amount.clone()), n),
        },
        ResolutionCost::Life { amount } => ResolutionCost::Life {
            amount: Amount::Scaled(Box::new(amount.clone()), n),
        },
        ResolutionCost::Discard { count } => ResolutionCost::Discard {
            count: count * n as u32,
        },
        ResolutionCost::Sacrifice { filter } => ResolutionCost::SacrificeSeveral {
            filter: filter.clone(),
            count: n as u32,
        },
        ResolutionCost::SacrificeSeveral { filter, count } => ResolutionCost::SacrificeSeveral {
            filter: filter.clone(),
            count: count * n as u32,
        },
        ResolutionCost::Perform { effect, payable } => ResolutionCost::Perform {
            effect: Box::new(Effect::Sequence(vec![(**effect).clone(); n as usize])),
            payable: payable.clone(),
        },
        _ => return None,
    })
}

/// Rules 122.1 / 608.2d: "remove up to N counters": the controller chooses
/// how many of each kind (any total up to `max`) as this resolves. With
/// `exactly`, "remove N counters": exactly `max` (or every counter, if it
/// has fewer), only the kinds chosen.
#[inline(never)]
/// Rules 702.30a / 118.9: the costs `payer`'s statics let them pay rather
/// than the echo cost of `permanent` (`StaticAbility::AlternativeEchoCost`).
fn alternative_echo_costs(
    s: &GameState,
    payer: PlayerId,
    permanent: ObjectId,
) -> Vec<ResolutionCost> {
    let statics: Vec<(ObjectId, StaticAbility)> = {
        let _layers = s.layer_session();
        s.static_sources()
            .filter(|o| o.controller == payer)
            .flat_map(|o| {
                let id = o.id;
                s.active_statics(o).into_iter().map(move |st| (id, st))
            })
            .collect()
    };
    statics
        .into_iter()
        .filter_map(|(src, st)| match st {
            StaticAbility::AlternativeEchoCost { filter, cost } => {
                crate::engine::targets::object_matches(
                    s,
                    &filter,
                    permanent,
                    Asker::new(payer, Some(src)),
                )
                .then_some(cost)
            }
            _ => None,
        })
        .collect()
}

/// Rules 118.12 / 118.3: the pay-cost choice for a cost of several parts
/// paid together (`ResolutionCost::All`), or `None` when it can't be paid:
/// a part it can't pay together (see `ResolutionCost::All`), too few cards
/// in hand to discard, too few permanents to sacrifice, or an action the
/// payer can't take.
fn all_parts(
    s: &GameState,
    ctx: &ResolutionContext,
    payer: PlayerId,
    parts: &[ResolutionCost],
    then: &Option<Box<Effect>>,
    otherwise: &Option<Box<Effect>>,
) -> Option<EffectChoice> {
    let mut mana = crate::mana::ManaCost::default();
    let mut life = 0;
    let mut discard = 0;
    let mut sacrifice: Option<Vec<ObjectId>> = None;
    let mut sacrifice_count = 1;
    let mut wanted = None;
    let mut perform = vec![];
    // The payer is "that player" to the whole cost.
    let mut payer_ctx = ctx.clone();
    payer_ctx.that_player = Some(payer);
    let to_sacrifice = |filter: &ObjectFilter| -> Vec<ObjectId> {
        matching(s, ctx, filter)
            .into_iter()
            .filter(|id| {
                s.object(*id)
                    .is_some_and(|o| o.is_on_battlefield() && o.controller == payer)
                    && !s.cant_be_sacrificed(*id)
            })
            .collect()
    };
    for part in parts {
        match part {
            ResolutionCost::Mana { mana: m, life: l } => {
                mana.symbols.extend(m.symbols.iter().cloned());
                life += *l;
            }
            ResolutionCost::ManaAmount { amount: n } => {
                let n = amount(s, ctx, n).max(0) as u32;
                if n > 0 {
                    mana.symbols.push(crate::mana::ManaSymbol::Generic(n));
                }
            }
            ResolutionCost::Discard { count } => discard += *count,
            ResolutionCost::Sacrifice { filter } if sacrifice.is_none() => {
                sacrifice = Some(to_sacrifice(filter));
                wanted = ctx.wanted(s, filter, ctx.controller);
            }
            // Rule 701.21a: that many different permanents.
            ResolutionCost::SacrificeSeveral { filter, count } if sacrifice.is_none() => {
                if *count > 0 {
                    sacrifice = Some(to_sacrifice(filter));
                    wanted = ctx.wanted(s, filter, ctx.controller);
                    sacrifice_count = *count;
                }
            }
            // Rule 118.1: an action the payer takes as part of paying.
            ResolutionCost::Perform { effect, payable } => {
                if payable
                    .as_ref()
                    .is_some_and(|c| !condition_holds_with(s, c, &payer_ctx))
                {
                    return None;
                }
                perform.push((**effect).clone());
            }
            _ => return None,
        }
    }
    if s.player(payer).hand.len() < discard as usize
        || sacrifice
            .as_ref()
            .is_some_and(|c| c.len() < sacrifice_count as usize)
    {
        return None;
    }
    Some(EffectChoice::PayCost {
        mana,
        life,
        then: then.clone(),
        otherwise: otherwise.clone(),
        waterbend: false,
        exile_from_graveyard: 0,
        collect_evidence: None,
        exile: vec![],
        sacrifice: sacrifice.unwrap_or_default(),
        sacrifice_count,
        perform,
        discard,
        x_color: None,
        any_number_of_times: false,
        wanted,
    })
}
