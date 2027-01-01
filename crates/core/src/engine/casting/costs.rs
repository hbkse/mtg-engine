//! What a spell costs: additional and alternative costs, increases and reductions (rules 118, 601.2f).

use super::{
    AbilityPayKind, Announced, LIFE_PAYABLE, PaymentPurpose, TARGETS_ASKED, activate_mana_sources,
    asks_creature_type, check_not_given_up, is_own_flash, pay_from_pool,
};
use crate::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use crate::action::{AdditionalCost, AlternativeCost, Payment};
use crate::card::CardDefinition;
use crate::engine::asker::Asker;
use crate::engine::costs::{CostFor, CostPayer, cant_pay_life};
use crate::engine::resolve::{condition_holds, condition_holds_with};
use crate::engine::{tap_to_pay, targets, zones};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaSymbol};
use crate::object::CounterKind;
use crate::state::{AbilitiesAsCast, ActiveStatics, AllowedCost, GameState, ResolutionContext};
use crate::target::{ObjectFilter, Target};
use crate::zone::Zone;

/// Rules 118.7 / 118.7a: generic cost reductions from the spell's own
/// abilities (affinity 702.41a, "costs {N} less") and from permanents its
/// caster controls ("spells you cast cost {1} less").
/// Rule 610.5: abilities "[filter] spells you cast have [ability]" statics
/// give the card as it's cast. Rules 611.2f / 601.2f: so does each
/// matching "the next [filter] spell you cast this turn has [ability]"
/// effect (each applies to the next appropriate spell, so all of them to
/// the same one), so an ability that changes the cost (affinity) applies as
/// the total cost is determined (the effects are used up once the spell is
/// cast; "without paying its mana cost" is handled as the cost is chosen,
/// "as though it had flash" as casting begins).
/// A "next spell" effect's ability that's a permission for casting it
/// rather than an ability the spell keeps (rules 118.9, 601.3).
pub(super) fn next_spell_permission(ability: &Ability) -> bool {
    matches!(
        ability,
        Ability::Static(
            StaticAbility::CastWithoutPayingManaCost { .. }
                | StaticAbility::CastAsThoughFlash { .. }
                | StaticAbility::SpellAlternativeCost { .. }
        )
    )
}

pub(super) fn granted_to_spell(
    s: &GameState,
    def: &CardDefinition,
    card: ObjectId,
    player: PlayerId,
) -> Vec<Ability> {
    let next: Vec<Ability> = s
        .next_spell_effects
        .iter()
        .filter(|(p, f, _)| *p == player && being_cast(s, f, def, player, card, player, None))
        .map(|(_, _, ability)| ability)
        .filter(|a| !next_spell_permission(a))
        .cloned()
        .collect();
    if !s.could_have_static(|st| matches!(st, StaticAbility::SpellsYouCastHave { .. })) {
        return next;
    }
    let _layers = s.layer_session();
    // The filter is judged relative to the permanent with the static.
    s.static_sources()
        .filter(|o| o.controller == player)
        .flat_map(|src| {
            s.active_statics(src)
                .into_iter()
                .filter_map(move |st| match st {
                    StaticAbility::SpellsYouCastHave { spells, ability }
                        if being_cast(s, &spells, def, player, card, player, Some(src.id)) =>
                    {
                        Some(*ability)
                    }
                    _ => None,
                })
        })
        .chain(next)
        .collect()
}

/// The cards in exile that were put there from a graveyard since the turn's
/// `since`-th event, as they are in exile.
pub(super) fn exiled_from_graveyards_since(s: &GameState, since: usize) -> Vec<ObjectId> {
    let moved: Vec<ObjectId> = s
        .history
        .this_turn
        .since(since)
        .iter()
        .filter_map(|e| match e {
            crate::event::GameEvent::ZoneChange {
                object,
                from: Zone::Graveyard(_),
                to: Zone::Exile,
                ..
            } => Some(*object),
            _ => None,
        })
        .collect();
    let is = |id: &ObjectId| {
        moved.contains(id)
            || s.object(*id)
                .is_some_and(|o| moved.iter().any(|was| o.came_from(*was)))
    };
    s.exile.iter().copied().filter(is).collect()
}

/// Rules 601.2a / 601.2f: whether `card`, which `player` is casting from
/// the zone it's in, matches `filter` as the spell it becomes.
pub(super) fn being_cast(
    s: &GameState,
    filter: &ObjectFilter,
    def: &CardDefinition,
    player: PlayerId,
    card: ObjectId,
    chooser: PlayerId,
    source: Option<ObjectId>,
) -> bool {
    let from = s.object(card).map_or(Zone::Stack, |o| o.zone);
    targets::matches_as_cast(
        s,
        filter,
        def,
        player,
        card,
        from,
        Asker::new(chooser, source),
    )
}

/// The abilities `card` has as `player` casts it: its own, and those
/// statics give it as it's cast (rule 610.5).
pub(crate) fn abilities_as_cast(
    s: &GameState,
    def: &CardDefinition,
    card: ObjectId,
    player: PlayerId,
) -> AbilitiesAsCast {
    let own = s.ability_list(card);
    let granted = granted_to_spell(s, def, card, player);
    if granted.is_empty() {
        return AbilitiesAsCast::Own(own);
    }
    AbilitiesAsCast::With(own.iter().cloned().chain(granted).collect())
}

/// Rule 610.5: the abilities statics give `spell`, a spell `player` just
/// cast, judged by the spell on the stack.
pub(super) fn granted_to_cast_spell(
    s: &GameState,
    spell: ObjectId,
    player: PlayerId,
) -> Vec<Ability> {
    let _layers = s.layer_session();
    s.static_sources()
        .filter(|o| o.controller == player)
        .flat_map(|src| {
            s.active_statics(src)
                .into_iter()
                .filter_map(move |st| match st {
                    StaticAbility::SpellsYouCastHave { spells, ability }
                        if targets::object_matches(
                            s,
                            &spells,
                            spell,
                            Asker::new(player, Some(src.id)),
                        ) =>
                    {
                        Some(*ability)
                    }
                    _ => None,
                })
        })
        .collect()
}

fn cost_reduction(
    s: &GameState,
    def: &CardDefinition,
    card: ObjectId,
    player: PlayerId,
    targets: Announced,
    payment: &Payment,
    x: u32,
) -> u32 {
    let _layers = s.layer_session();
    let mut reduction = 0;
    // Rule 610.5: an ability the spell gains as it's cast (affinity) counts.
    let granted = granted_to_spell(s, def, card, player);
    for ability in def.abilities.iter().chain(granted.iter()) {
        match ability {
            // Rule 702.41b: each instance of affinity applies.
            Ability::Affinity(filter) => {
                // Rule 702.41a: "for each [text] you control".
                let yours = filter.clone().you_control();
                reduction += targets::matching_objects(s, &yours, Asker::new(player, Some(card)))
                    .len() as u32;
            }
            Ability::CostsLess {
                amount,
                per,
                condition,
            } => {
                let applies = condition.as_ref().is_none_or(|c| {
                    // "if it targets a tapped creature": the chosen targets.
                    let mut ctx = ResolutionContext::new(player, card);
                    ctx.targets = targets.for_context();
                    ctx.x = x;
                    // Rules 601.2b / 601.2f: "if it's bargained": the
                    // optional costs declared before the total cost is
                    // determined.
                    condition_holds_with(s, c, &ctx)
                });
                if applies {
                    reduction += reduction_per(s, *amount, per.as_ref(), player, card, card);
                }
            }
            Ability::CostsLessMana { .. } => {} // see `reduce_by_mana`
            Ability::CostsMoreMana { .. } => {} // an increase, `total_cost`
            // Rule 118.7a: "costs {X} less, where X is ..." reduces generic mana.
            // Rules 601.2b / 601.2f: "for each permanent sacrificed this
            // way": the objects the payment names for the spell's costs,
            // announced before the total cost is determined.
            // Rules 601.2c / 601.2f: the targets are chosen before the
            // total cost is determined ("where X is that creature's power").
            // Rules 107.3a / 601.2b / 601.2f: so is X ("for each counter
            // removed this way", a cost of removing X counters).
            Ability::CostsLessBy(amount) => {
                let mut ctx = ResolutionContext::new(player, card);
                ctx.x = x;
                ctx.paid_for_cost = named_for_costs(payment);
                ctx.targets = targets.for_context();
                reduction += crate::engine::resolve::amount(s, &ctx, amount).max(0) as u32;
            }
            _ => {}
        }
    }
    // Rule 118.7a: "[spells] you cast cost {X} less, where X is ...", X
    // for the reducing permanent (its power, ...).
    let active = all_active_statics(s);
    let all = cost_statics(s, &active);
    let statics: Vec<_> = all
        .iter()
        .filter(|(_, controller, _)| *controller == player)
        .collect();
    for (st, _, src) in &statics {
        if let StaticAbility::CostReductionBy { spells, amount } = st
            && being_cast(s, spells, def, player, card, player, *src)
        {
            reduction += static_cost_amount(s, amount, player, src.unwrap_or(card), card, targets);
        }
    }
    // Rules 601.2f / 118.7a: "spells your opponents cast that target this
    // creature cost {1} less": any controller's ability, for the casters
    // it names, judged with the chosen targets (601.2c).
    for (st, controller, src) in &all {
        if let StaticAbility::TargetingCostsLess {
            casters,
            target,
            amount,
        } = st
            && GameState::who_ok(*casters, player, *controller)
            && targets
                .look()
                .iter()
                .any(|t| target_matches(s, target, *t, *controller, *src))
        {
            reduction += amount;
        }
    }
    for (st, _, src) in &statics {
        if let StaticAbility::CostReduction {
            spells,
            amount,
            per,
        } = st
            // Rules 601.2b / 601.2f: judged with the costs announced
            // ("the first kicked spell you cast each turn").
            && being_cast(s, spells, def, player, card, player, *src)
        {
            // Rule 601.2f: "for each ..." is counted for the reducing
            // permanent, with it as "this" ("exiled with this").
            reduction += reduction_per(s, *amount, per.as_ref(), player, src.unwrap_or(card), card);
        }
    }
    reduction
}

/// Whether a chosen target is one `filter` describes, relative to the
/// ability's controller and source ("this creature", "enchanted player").
fn target_matches(
    s: &GameState,
    filter: &crate::target::TargetFilter,
    target: Target,
    controller: PlayerId,
    source: Option<ObjectId>,
) -> bool {
    use crate::target::TargetFilter as F;
    match (filter, target) {
        (F::Object(f), Target::Object(id)) => {
            targets::object_matches(s, f, id, Asker::new(controller, source))
        }
        (F::Player(f), Target::Player(p)) => {
            targets::player_is(s, *f, p, Asker::new(controller, source))
        }
        (F::AnyOf(fs), t) => fs
            .iter()
            .any(|f| target_matches(s, f, t, controller, source)),
        (F::AllOf(fs), t) => fs
            .iter()
            .all(|f| target_matches(s, f, t, controller, source)),
        _ => false,
    }
}

/// Rules 601.2f / 113.1b / 611.2a: the static abilities that may change a
/// spell's total cost, each with its controller ("you") and source
/// ("this"): those of permanents and other objects, and those a resolved
/// effect gave a player (`Effect::player_gets`: "noncreature spells
/// your opponents cast cost {2} more until your next turn"), that player
/// being "you"; and those a permanent gives other players (`ForPlayers`,
/// rule 613.10: "instant and sorcery spells cost {2} less to cast" is each
/// player's "spells you cast cost {2} less"), each player it gives one
/// being "you" for theirs.
pub(super) fn cost_statics<'a>(
    s: &GameState,
    active: &'a [(ActiveStatics, PlayerId, ObjectId)],
) -> Vec<(&'a StaticAbility, PlayerId, Option<ObjectId>)> {
    let mut out = vec![];
    for (statics, controller, src) in active {
        for st in statics.iter() {
            match st {
                StaticAbility::ForPlayers { players, ability } => {
                    for p in &s.players {
                        if targets::player_is(
                            s,
                            *players,
                            p.id,
                            Asker::new(*controller, Some(*src)),
                        ) {
                            out.push((&**ability, p.id, Some(*src)));
                        }
                    }
                }
                st => out.push((st, *controller, Some(*src))),
            }
        }
    }
    out
}

/// Every object's static abilities that apply now, each object's with its
/// controller: what `cost_statics` reads.
pub(super) fn all_active_statics(s: &GameState) -> Vec<(ActiveStatics, PlayerId, ObjectId)> {
    let _layers = s.layer_session();
    s.static_sources()
        .map(|src| (s.active_statics(src), src.controller, src.id))
        .collect()
}

/// Rule 601.2f: the X of a static ability's "[spells] cost {X} less / more
/// to cast", for `controller` with the ability's source `src` as "this" (X
/// its "X" if it has one), the spell's chosen targets (601.2c) as the
/// targets ("for each target", `Amount::TargetsChosen`).
fn static_cost_amount(
    s: &GameState,
    amount: &crate::effect::Amount,
    controller: PlayerId,
    src: ObjectId,
    spell: ObjectId,
    targets: Announced,
) -> u32 {
    let mut ctx = ResolutionContext::new(controller, src);
    ctx.x = s.object(src).map_or(0, |o| o.x);
    // Rule 611.3a: the spell whose cost the effect changes is the object
    // it's applied to ("for each card with the same name as that spell",
    // `Predicate::Affected`).
    ctx.affected = Some(spell);
    ctx.targets = targets.for_context();
    crate::engine::resolve::amount(s, &ctx, amount).max(0) as u32
}

/// Rule 601.2b: the optional costs a payment declares the intention to pay
/// (teamwork, 702.194b; the optional additional cost, such as bargain,
/// 702.166b), as the spell's record of its costs paid.
pub(super) fn declared_costs(payment: &Payment) -> crate::object::CostsPaid {
    crate::object::CostsPaid {
        teamwork: crate::mechanics::teamwork::declares(payment),
        option: one_of_named(payment).first().copied(),
        optional_additional: payment.additional.contains(&AdditionalCost::OptionalCost),
        times_kicked: crate::mechanics::kicker::times_kicked(payment),
        repeatable: crate::mechanics::repeatable_cost::declared(payment),
        buyback: crate::mechanics::buyback::declared(payment),
        ..Default::default()
    }
}

/// `judge` on the state with the spell `card` carrying the optional costs
/// `payment` declares (rule 601.2b: declared before the modes are chosen
/// and the total cost is determined, 601.2f), so "if it's bargained", "if
/// it was cast using teamwork" and "kicked spells" (702.33d) see them
/// before they're paid; and the alternative cost it announces (601.2b), so
/// "dash costs you pay cost {2} less" (118.9) sees it.
pub(super) fn with_declared_costs<T>(
    s: &GameState,
    card: ObjectId,
    payment: &Payment,
    judge: impl FnOnce(&GameState) -> T,
) -> T {
    let declared = declared_costs(payment);
    let kicked = declared_kickers(payment);
    let alternative = payment.alternative;
    let same_alternative = s
        .object(card)
        .is_none_or(|o| o.alternative_cost_paid == alternative);
    if declared.is_empty() && kicked == 0 && same_alternative {
        return judge(s);
    }
    let mut proposed = s.clone();
    declare_costs(&mut proposed, card, payment);
    judge(&proposed)
}

/// Rule 700.2d: "choose one. If [condition], choose [N] instead": the fewest
/// and most modes instead when the condition holds, judged with the choices
/// made while proposing the spell (601.2b: X, kicker, and the optional costs
/// declared, such as teamwork, 702.194b); rule 601.4: the modes may depend on
/// those later choices.
pub(super) fn more_modes_as_proposed(
    s: &GameState,
    def: &CardDefinition,
    card: ObjectId,
    player: PlayerId,
    x: u32,
    kicked: u32,
    payment: &Payment,
) -> Option<(u32, u32)> {
    let (condition, min, n) = def.more_modes()?;
    let mut ctx = ResolutionContext::new(player, card);
    ctx.x = x;
    ctx.kicked = kicked;
    with_declared_costs(s, card, payment, |judged| {
        condition_holds_with(judged, condition, &ctx)
    })
    .then_some((min, n))
}

/// Rules 700.2a / 700.2d: the fewest and most modes chosen for the modal
/// spell `card`, as `state` has it, cast with this X and `payment`.
pub(crate) fn mode_span(
    state: &GameState,
    card: ObjectId,
    player: PlayerId,
    x: u32,
    payment: &Payment,
) -> Option<(u32, u32)> {
    let def = &state.object(card)?.card;
    let spell = def.spell_ability().filter(|s| !s.modes.is_empty())?;
    // Rule 702.33: how many times it's kicked, or how many of its kickers.
    let times = payment.additional.iter().map(|c| match c {
        AdditionalCost::KickerAt(_) => 1,
        AdditionalCost::Kicker { times } => *times,
        _ => 0,
    });
    let kicked = times.sum();
    let most = spell.choose.max(1);
    let own = (spell.choose_min.unwrap_or(most).min(most), most);
    Some(more_modes_as_proposed(state, def, card, player, x, kicked, payment).unwrap_or(own))
}

/// Marks the spell `card` with the optional costs `payment` declares and
/// the alternative cost it announces (rule 601.2b).
fn declare_costs(s: &mut GameState, card: ObjectId, payment: &Payment) {
    let kicked = declared_kickers(payment);
    if let Some(o) = s.object_mut(card) {
        o.costs_paid = declared_costs(payment);
        if kicked != 0 {
            o.kicked_with = kicked;
        }
        o.alternative_cost_paid = payment.alternative;
    }
}

/// Rules 601.2b / 702.33f: the kicker costs a payment announces, bit `i`
/// for the `i`-th kicker listed.
fn declared_kickers(payment: &Payment) -> u32 {
    payment.additional.iter().fold(0, |bits, c| match c {
        AdditionalCost::KickerAt(i) => bits | (1 << i),
        AdditionalCost::Kicker { times } if *times > 0 => bits | 1,
        _ => bits,
    })
}

/// The objects a payment names to be sacrificed, exiled, discarded or
/// tapped for costs (rule 601.2b), which will have paid them
/// (`Objects::PaidForCost`).
pub(crate) fn named_for_costs(payment: &Payment) -> Vec<ObjectId> {
    payment
        .additional
        .iter()
        .flat_map(|c| match c {
            AdditionalCost::Sacrifice(id)
            | AdditionalCost::Exile(id)
            | AdditionalCost::Discard(id) => vec![*id],
            AdditionalCost::Tap(ids) | AdditionalCost::Untap(ids) => ids.clone(),
            _ => vec![],
        })
        .collect()
}

/// The objects an additional cost is paid with (sacrificed, discarded,
/// exiled, tapped, ...), so another cost doesn't take them again.
pub(crate) fn objects_paid(cost: &AdditionalCost) -> Vec<ObjectId> {
    use AdditionalCost as A;
    match cost {
        A::Sacrifice(o)
        | A::Discard(o)
        | A::Exile(o)
        | A::Reveal(o)
        | A::Return(o)
        | A::PutIntoGraveyard(o)
        | A::Unattach(o)
        | A::Choose(o)
        | A::Behold(o)
        | A::Blight(o)
        | A::Casualty(o)
        | A::Harmonize(o)
        | A::Emerge(o)
        | A::Offering(o) => vec![*o],
        A::Tap(objects)
        | A::Untap(objects)
        | A::CollectEvidence(objects)
        | A::Convoke(objects)
        | A::Delve(objects)
        | A::Improvise(objects)
        | A::Waterbend(objects)
        | A::Teamwork(objects)
        | A::Conspire(objects) => objects.clone(),
        // Paying nothing, or not with an object as a whole: a spliced card was only
        // revealed as the spell was proposed (702.47a), and the permanents
        // offering `LifeForReduction` and `ManaForCounters` pay nothing.
        A::Splice(_)
        | A::RemoveCountersOfKind(_)
        | A::LifeForReduction(_)
        | A::ManaForCounters { .. }
        | A::Kicker { .. }
        | A::KickerAt(_)
        | A::FlashSurcharge
        | A::OwnFlash
        | A::ManaCombination { .. }
        | A::TriggeredManaChoice { .. }
        | A::DeclineTriggeredMana { .. }
        | A::ManaAbilityX { .. }
        | A::OwnManaChoice { .. }
        | A::ManaAbilityPlayer { .. }
        | A::ManaAbilityChoice { .. }
        | A::Gift(_)
        | A::Assist(_)
        | A::PayLife
        | A::OptionalCost
        | A::CreatureType(_)
        | A::OneOf(_)
        | A::Offspring(_)
        | A::Replicate { .. }
        | A::Repeatable { .. }
        | A::Buyback => vec![],
    }
}

/// Whether an additional cost in a payment names `object` as one that pays
/// it (sacrificed, discarded, exiled, revealed, tapped, chosen, ...).
pub(super) fn cost_names_object(cost: &AdditionalCost, object: ObjectId) -> bool {
    match cost {
        AdditionalCost::Sacrifice(id)
        | AdditionalCost::Discard(id)
        | AdditionalCost::Reveal(id)
        | AdditionalCost::Behold(id)
        | AdditionalCost::Exile(id)
        | AdditionalCost::Casualty(id)
        | AdditionalCost::Return(id)
        | AdditionalCost::PutIntoGraveyard(id)
        | AdditionalCost::Unattach(id)
        | AdditionalCost::Blight(id)
        | AdditionalCost::Choose(id)
        | AdditionalCost::LifeForReduction(id)
        | AdditionalCost::ManaForCounters { source: id, .. }
        | AdditionalCost::Harmonize(id)
        | AdditionalCost::Splice(id)
        | AdditionalCost::Offering(id)
        | AdditionalCost::Emerge(id) => *id == object,
        AdditionalCost::Tap(ids)
        | AdditionalCost::Untap(ids)
        | AdditionalCost::Convoke(ids)
        | AdditionalCost::Delve(ids)
        | AdditionalCost::Improvise(ids)
        | AdditionalCost::Waterbend(ids)
        | AdditionalCost::Teamwork(ids)
        | AdditionalCost::Conspire(ids)
        | AdditionalCost::CollectEvidence(ids) => ids.contains(&object),
        AdditionalCost::RemoveCountersOfKind(parts) => parts.iter().any(|(id, ..)| *id == object),
        AdditionalCost::ManaCombination { source, .. }
        | AdditionalCost::TriggeredManaChoice { source, .. }
        | AdditionalCost::DeclineTriggeredMana { source, .. }
        | AdditionalCost::ManaAbilityX { source, .. }
        | AdditionalCost::OwnManaChoice { source, .. }
        | AdditionalCost::ManaAbilityPlayer { source, .. }
        | AdditionalCost::ManaAbilityChoice { source, .. } => *source == object,
        AdditionalCost::Kicker { .. }
        | AdditionalCost::KickerAt(_)
        | AdditionalCost::FlashSurcharge
        | AdditionalCost::OwnFlash
        | AdditionalCost::Gift(_)
        | AdditionalCost::Assist(_)
        | AdditionalCost::PayLife
        | AdditionalCost::OptionalCost
        | AdditionalCost::CreatureType(_)
        | AdditionalCost::Offspring(_)
        | AdditionalCost::Replicate { .. }
        | AdditionalCost::Repeatable { .. }
        | AdditionalCost::Buyback
        | AdditionalCost::OneOf(_) => false,
    }
}

/// "Costs {N} less [for each matching object]", the objects judged with
/// `source` as "this": the spell for its own reduction, the reducing
/// permanent for a static one.
fn reduction_per(
    s: &GameState,
    amount: u32,
    per: Option<&ObjectFilter>,
    player: PlayerId,
    source: ObjectId,
    spell: ObjectId,
) -> u32 {
    match per {
        // Rule 611.3a: "that spell" is the spell the reduction applies to
        // (`Predicate::Affected`).
        Some(filter) => {
            let count = crate::effect::Amount::Aggregate {
                over: crate::effect::Objects::Matching(filter.clone()),
                what: crate::effect::Aggregate::Count,
            };
            amount * static_cost_amount(s, &count, player, source, spell, Announced(&[]))
        }
        None => amount,
    }
}

/// Rules 118.7b-d: reduces a cost by colored or colorless mana: each such
/// mana removes one symbol of that type, or, if the cost has none left
/// (118.7b; 118.7c for colored, 118.7d for colorless, when the reduction
/// exceeds that component), one generic mana instead. Generic mana in the
/// reduction reduces the generic component (118.7a).
pub(crate) fn reduce_by_mana(cost: &mut ManaCost, reduction: &ManaCost, times: u32, x: u32) {
    reduce_by_mana_symbols(cost, reduction, times, x, false)
}

/// `reduce_by_mana`; with `colored_only` ("this effect reduces only the
/// amount of colored mana you pay"), a symbol the cost has no mana of that
/// type left for reduces nothing instead of generic mana (an exception the
/// card states to rule 118.7c).
pub(crate) fn reduce_by_mana_symbols(
    cost: &mut ManaCost,
    reduction: &ManaCost,
    times: u32,
    x: u32,
    colored_only: bool,
) {
    // Rule 107.3b: the X chosen is generic mana that it may cut.
    if times > 0 && !colored_only && cost.x_count() > 0 {
        *cost = tap_to_pay::with_x(cost, x);
    }
    for _ in 0..times {
        cost.less_mana(reduction, colored_only);
    }
}

/// Rule 118.7: a cost that costs {`more`} more.
pub(crate) fn increase_generic(cost: &mut ManaCost, more: u32) {
    cost.add_generic(more);
}

/// Rule 118.7a: reduces only the generic component of a cost: the mana
/// anything pays first, then the mana for an X whose payment is restricted,
/// then the {2} chosen for a monocolored hybrid symbol.
pub(crate) fn reduce_generic(cost: &mut ManaCost, reduction: u32) {
    cost.less_generic(reduction);
}

/// Rules 601.2f / 118.7a / 107.3b: reduces the generic component of a cost
/// whose X has been chosen (`x`): once its value is chosen, X is generic
/// mana that a reduction may cut.
pub(crate) fn reduce_generic_with_x(cost: &mut ManaCost, reduction: u32, x: u32) {
    if reduction > cost.generic() && cost.x_count() > 0 {
        *cost = tap_to_pay::with_x(cost, x);
    }
    reduce_generic(cost, reduction);
}

/// Rule 118.9: with `AlternativeCost::Allowed`, the static ability allowing
/// it (the payment's `alternative_instance` among those that apply, the
/// first if `None`).
pub(super) fn allowed_alternative_cost(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    payment: &Payment,
) -> Result<AllowedCost, InvalidAction> {
    s.spell_alternative_costs(player, card)
        .into_iter()
        .nth(payment.alternative_instance.unwrap_or(0))
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-alternative-spell-cost"),
        })
}

/// Rule 118.8: the mana a "[cost] or pay [mana]" cost charges: its mana
/// when the payment names nothing for the other way of paying it ("sacrifice
/// a creature or pay {3}{B}", "discard a card or pay {3}", "pay 3 life or
/// pay {2}", "forage or pay {1}"); `None` for any other cost or when the
/// other way is named.
pub(crate) fn or_pay_mana<'a>(cost: &'a Cost, payment: &Payment) -> Option<&'a ManaCost> {
    let names = |kind: fn(&AdditionalCost) -> bool| payment.additional.iter().any(kind);
    let sacrifice = |c: &AdditionalCost| matches!(c, AdditionalCost::Sacrifice(_));
    let exile = |c: &AdditionalCost| matches!(c, AdditionalCost::Exile(_));
    match cost {
        Cost::SacrificeOrPay { mana, .. } if !names(sacrifice) => Some(mana),
        // Rule 701.26a: "tap an untapped [filter] or pay [mana]".
        Cost::TapOrPay { mana, .. }
            if !names(|c| matches!(c, AdditionalCost::Tap(ids) if !ids.is_empty())) =>
        {
            Some(mana)
        }
        Cost::ExileOrPay { mana, .. } if !names(exile) => Some(mana),
        // Rule 701.4a: "behold a [quality] or pay [mana]".
        Cost::BeholdOrPay { mana, .. } if crate::mechanics::behold::beheld(payment).is_none() => {
            Some(mana)
        }
        // Rule 701.68a: "blight N or pay [mana]".
        Cost::BlightOrPay { mana, .. } if !names(|c| matches!(c, AdditionalCost::Blight(_))) => {
            Some(mana)
        }
        Cost::DiscardOrPay { mana, .. } if !names(|c| matches!(c, AdditionalCost::Discard(_))) => {
            Some(mana)
        }
        Cost::LifeOrPay { mana, .. } if !payment.additional.contains(&AdditionalCost::PayLife) => {
            Some(mana)
        }
        // Rule 701.61a: "forage or pay [mana]", when nothing is named to
        // forage with.
        Cost::ForageOrPay { mana } if !names(sacrifice) && !names(exile) => Some(mana),
        // Rule 118.8: a cost with options whose option named is mana.
        Cost::OneOf(options) => match one_of_named(payment).first().and_then(|i| options.get(*i)) {
            Some(Cost::Mana(mana)) => Some(mana),
            _ => None,
        },
        _ => None,
    }
}

/// The options named for costs with several options
/// (`AdditionalCost::OneOf`), in order.
pub(super) fn one_of_named(payment: &Payment) -> Vec<usize> {
    payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::OneOf(i) => Some(*i),
            _ => None,
        })
        .collect()
}

/// Rules 118.8 / 601.2b / 602.2b: `costs` with each cost with several
/// options (`Cost::OneOf`, at most one in a spell's or ability's costs)
/// replaced by the option the payment names; a mana option is paid with
/// the mana (`or_pay_mana`), so it leaves nothing here. Errors when the
/// payment names no option, one that doesn't exist, or more than one.
pub(crate) fn chosen_options(
    costs: &[Cost],
    payment: &Payment,
) -> Result<Vec<Cost>, InvalidAction> {
    let named = one_of_named(payment);
    let with_options = costs.iter().filter(|c| matches!(c, Cost::OneOf(_))).count();
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    if with_options > 1 {
        return bad(crate::i18n::msg!("errors-one-cost-with-options"));
    }
    if named.len() > with_options {
        return bad(crate::i18n::msg!("errors-name-one-option"));
    }
    let mut out = vec![];
    for cost in costs {
        let Cost::OneOf(options) = cost else {
            out.push(cost.clone());
            continue;
        };
        let Some(option) = named.first().and_then(|i| options.get(*i)) else {
            return bad(crate::i18n::msg!(
                "errors-choose-cost-option",
                count = options.len()
            ));
        };
        if !matches!(option, Cost::Mana(_)) {
            out.push(option.clone());
        }
    }
    Ok(out)
}

/// Rules 118.1 / 107.3g: the mana costs `Cost::ManaCostOf(what)` asks for,
/// without any {X}, which is 0.
pub(crate) fn mana_costs_of(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    what: &crate::effect::Objects,
) -> Vec<ManaCost> {
    let ctx = ResolutionContext::new(player, source);
    crate::engine::resolve::object_ids(s, &ctx, what)
        .into_iter()
        .filter_map(|id| s.characteristics(id)?.mana_cost.clone())
        .map(|mut mana| {
            mana.symbols.retain(|m| *m != ManaSymbol::X);
            mana
        })
        .collect()
}

/// Rules 602.2b / 601.2f / 118.8: an activation cost's "[cost] or pay
/// [mana]" parts paid with mana add that mana to the ability's mana cost
/// (its total cost, which cost reductions then reduce).
pub(super) fn add_or_pay_mana(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: &mut ActivatedAbility,
    payment: &Payment,
) {
    let mut extra: Vec<ManaCost> = ability
        .costs
        .iter()
        .filter_map(|c| or_pay_mana(c, payment).cloned())
        .collect();
    // Rule 602.2b: "exile a [card] and pay its mana cost": the mana cost
    // of the card named for it (the exiles are named in the order of the
    // costs that exile one).
    let mut exiles = payment.additional.iter().filter_map(|c| match c {
        AdditionalCost::Exile(id) => Some(*id),
        _ => None,
    });
    for cost in &ability.costs {
        match cost {
            Cost::ExileMatching(_) => {
                exiles.next();
            }
            Cost::ExilePayingItsManaCost(_) => {
                if let Some(mana) = exiles
                    .next()
                    .and_then(|id| s.object(id))
                    .and_then(|o| o.card.mana_cost.clone())
                {
                    // Rule 107.3h: an {X} in it is 0.
                    let mut symbols = mana.symbols;
                    symbols.retain(|m| *m != crate::mana::ManaSymbol::X);
                    extra.push(ManaCost::from(symbols));
                }
            }
            // Rules 118.1 / 602.2b: "pay enchanted creature's mana cost".
            Cost::ManaCostOf(what) => {
                extra.extend(mana_costs_of(s, player, source, what));
            }
            _ => {}
        }
    }
    for mana in extra {
        match ability.costs.iter_mut().find_map(|c| match c {
            Cost::Mana(m) => Some(m),
            _ => None,
        }) {
            Some(m) => m.symbols.extend(mana.symbols),
            None => ability.costs.insert(0, Cost::Mana(mana)),
        }
    }
}

/// Rules 601.2b and 601.2f: the total cost is the mana cost (or an
/// alternative cost, 118.9) plus any additional costs chosen, such as
/// kicker (rule 702.33a), minus cost reductions (118.7). Returns the total,
/// which kicker costs were paid and their parts that aren't mana.
/// `less_this_way` is the reduction of the static permission it's cast by
/// ("spells you cast this way cost {2} less"). It's locked in as the spell is cast: effects that change costs later don't
/// affect spells and abilities already on the stack (601.8, 602.4).
#[allow(clippy::too_many_arguments)]
pub(super) fn total_cost(
    s: &GameState,
    def: &CardDefinition,
    card: ObjectId,
    player: PlayerId,
    payment: &Payment,
    targets: Announced,
    modes: &[usize],
    x: u32,
    less_this_way: u32,
) -> Result<(ManaCost, bool, u32, Vec<Cost>), InvalidAction> {
    // Rules 601.2c / 601.2f: the targets are chosen before the total cost
    // is determined, so "spells that target a creature cost {2} less" sees
    // them.
    // A spell with no targets targets nothing.
    let mut proposed = s.clone();
    proposed.casting_targets = Some((card, targets.0.to_vec()));
    TARGETS_ASKED.set(false);
    // Rules 202.3e / 601.2b / 601.2f: X is announced before the total cost
    // is determined, so "spells with mana value 4 or greater" counts it.
    if let Some(o) = proposed.object_mut(card) {
        o.x = x;
    }
    // Rules 601.2b / 601.2f: so are the optional and alternative costs
    // ("flashback costs your opponents pay cost {2} more", 118.9).
    declare_costs(&mut proposed, card, payment);
    let s = &proposed;
    let _layers = s.layer_session();
    // Rule 113.6d: the card's own alternative costs and cost reductions
    // apply to casting it (they're read here, as it becomes a spell);
    // 610.5: so do those statics give it as it's cast ("each legendary
    // spell you cast has web-slinging").
    let abilities = abilities_as_cast(s, def, card, player);
    // The parts of a keyword's alternative cost that aren't mana (702.34a
    // "Flashback—{1}{R}, Discard a card", 702.185a "Warp—{B}, Pay 2 life").
    let mut keyword_costs = vec![];
    let mut total = match payment.alternative {
        // Rule 118.6: a card with no mana cost has an unpayable cost; it
        // can be cast only with an alternative cost (118.6a), whatever
        // additional costs or increases apply.
        None => def
            .mana_cost
            .clone()
            .ok_or_else(|| InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-no-mana-cost",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            })?,
        // Rule 118.9a: a keyword's alternative cost (flashback 702.34a,
        // warp 702.185a, mayhem 702.187b, sneak 702.190a, web-slinging
        // 702.188a, evoke 702.74a, ...) replaces the mana cost.
        Some(
            alt @ (AlternativeCost::Flashback
            | AlternativeCost::Disturb
            | AlternativeCost::MoreThanMeetsTheEye
            | AlternativeCost::Cleave
            | AlternativeCost::Overload
            | AlternativeCost::Miracle
            | AlternativeCost::Madness
            | AlternativeCost::Offered
            | AlternativeCost::Warp
            | AlternativeCost::Blitz
            | AlternativeCost::Dash
            | AlternativeCost::Freerunning
            | AlternativeCost::Mayhem
            | AlternativeCost::Airbend
            | AlternativeCost::Foretell
            | AlternativeCost::Harmonize
            | AlternativeCost::Emerge
            | AlternativeCost::Escape
            | AlternativeCost::BeamMeUp
            | AlternativeCost::Sneak
            | AlternativeCost::WebSlinging
            | AlternativeCost::Evoke
            | AlternativeCost::Impending
            | AlternativeCost::Bestow
            | AlternativeCost::Mutate
            | AlternativeCost::Morph
            | AlternativeCost::Disguise),
        ) => {
            let (mut mana, other) = crate::mechanics::alternative_cost(
                s,
                player,
                card,
                &abilities,
                def,
                alt,
                payment.alternative_instance,
            )?;
            keyword_costs = other;
            // Rule 118.7a: "blitz costs you pay cost {1} less".
            for (st, controller, src) in cost_statics(s, &all_active_statics(s)) {
                if let StaticAbility::AlternativeCostReduction { cost, amount } = &st
                    && *cost == alt
                    && controller == player
                {
                    let src = src.unwrap_or(card);
                    let less = static_cost_amount(s, amount, player, src, card, Announced(&[]));
                    reduce_generic(&mut mana, less);
                }
            }
            mana
        }
        // Rule 118.9: an alternative cost a static ability allows.
        // Its parts that aren't mana ("collect evidence 10") are paid
        // with it.
        Some(AlternativeCost::Allowed) => {
            let allowed = allowed_alternative_cost(s, player, card, payment)?;
            keyword_costs = allowed.other;
            allowed.mana
        }
        // Rule 118.9: "without paying its mana cost" (checked in `cast_spell`).
        Some(AlternativeCost::WithoutPayingManaCost) => ManaCost::default(),
        // Rule 118.9: life rather than mana (paid in `cast_spell`, which
        // checks an effect requires it).
        Some(AlternativeCost::LifeEqualToManaValue) => ManaCost::default(),
        // Rules 118.9 / 701.67a: waterbend {X}, X its mana value (checked
        // in `cast_from`: an effect requires it).
        Some(AlternativeCost::WaterbendManaValue) => {
            let mana = crate::mechanics::waterbend::mana_value_cost(def);
            keyword_costs.push(Cost::Waterbend(mana.clone()));
            mana
        }
        // Rule 118.9: a printed alternative cost, if its condition holds
        // (118.9b: paying it is optional).
        Some(AlternativeCost::Printed) => {
            let alt = abilities.iter().find_map(|a| match a {
                Ability::AlternativeCost {
                    cost,
                    condition,
                    additional,
                    ..
                } => Some((cost.clone(), condition.clone(), additional.clone())),
                _ => None,
            });
            let Some((cost, condition, additional)) = alt else {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!(
                        "errors-no-alternative-cost",
                        card = crate::i18n::Arg::name(&def.name)
                    ),
                });
            };
            if let Some(c) = condition
                && !condition_holds(s, &c, player, Some(card), false)
            {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!("errors-alternative-condition"),
                });
            }
            // Rule 118.9: its parts that aren't mana.
            keyword_costs = additional;
            cost
        }
    };
    // Rules 107.3b / 118.7a: a keyword's cost that is "its mana cost reduced
    // by {N}" has its {X} cut once that's chosen, and before anything adds to
    // the cost (601.2f).
    let x_reduced = total.x_count() > 0 && !total.then.is_empty();
    if x_reduced
        && !abilities
            .iter()
            .any(|a| matches!(a, Ability::SpendOnlyColorOnX(_)))
    {
        total = total.with_x(x).settled();
    }
    // Rules 118.8 / 702.33f: keywords' optional additional costs (kicker),
    // and which kicker costs are paid.
    let (kicked, kicker_costs) =
        crate::mechanics::optional_additional_costs(s, def, &abilities, payment, &mut total)?;
    // Rules 700.2h / 601.2f: the costs of the chosen modes that list one
    // are additional costs (tiered, 702.183a).
    if let Some(spell) = def.spell_ability() {
        for cost in modes
            .iter()
            .filter_map(|m| spell.modes.get(*m))
            .filter_map(|m| m.cost.as_ref())
        {
            total.symbols.extend(cost.symbols.iter().cloned());
        }
    }
    // Rules 702.120a / 601.2f: the escalate cost for each mode beyond the
    // first; its parts that aren't mana are paid with the other costs.
    keyword_costs.extend(crate::mechanics::escalate::add_costs(
        &abilities,
        modes.len(),
        &mut total,
    ));
    // Rules 702.42a / 601.2f: the entwine cost, when every mode is chosen.
    keyword_costs.extend(crate::mechanics::entwine::add_costs(def, modes, &mut total));
    for extra in &payment.additional {
        match extra {
            AdditionalCost::Kicker { .. } | AdditionalCost::KickerAt(_) => {}
            // Rule 702.175a: added by `mechanics::optional_additional_costs`.
            AdditionalCost::Offspring(_) => {}
            // Rule 702.56a: added by `mechanics::optional_additional_costs`.
            AdditionalCost::Replicate { .. } => {}
            // Rule 118.8: added by `mechanics::optional_additional_costs`.
            AdditionalCost::Repeatable { .. } => {}
            // Rule 702.27a: added by `mechanics::optional_additional_costs`.
            AdditionalCost::Buyback => {}
            // Taken by `engine::costs`; convoke and delve apply
            // to the total cost once it is determined (702.51b, 702.66b).
            AdditionalCost::Sacrifice(_)
            | AdditionalCost::Exile(_)
            | AdditionalCost::Discard(_)
            | AdditionalCost::Reveal(_)
            | AdditionalCost::Behold(_)
            | AdditionalCost::Tap(_)
            | AdditionalCost::RemoveCountersOfKind(_)
            | AdditionalCost::Convoke(_)
            | AdditionalCost::Improvise(_)
            | AdditionalCost::Waterbend(_)
            | AdditionalCost::Delve(_)
            // Rule 702.153a: casualty adds no mana (`mechanics::declared_costs`).
            | AdditionalCost::Casualty(_)
            // Not a cost: a mana ability's colors and X
            // (`activate_mana_sources`).
            | AdditionalCost::ManaCombination { .. }
            | AdditionalCost::ManaAbilityX { .. }
            | AdditionalCost::OwnManaChoice { .. }
            | AdditionalCost::ManaAbilityPlayer { .. }
            | AdditionalCost::ManaAbilityChoice { .. }
            | AdditionalCost::TriggeredManaChoice { .. }
            | AdditionalCost::DeclineTriggeredMana { .. }
            // Part of an alternative cost (702.190a; `mechanics::declared_costs`).
            | AdditionalCost::Return(_)
            // Paid by `engine::costs` (701.68a, 118.8b, 118.3).
            | AdditionalCost::PutIntoGraveyard(_)
            | AdditionalCost::Unattach(_)
            | AdditionalCost::Blight(_)
            | AdditionalCost::PayLife
            | AdditionalCost::OptionalCost
            // Rule 702.174a: choosing an opponent costs no mana.
            | AdditionalCost::Gift(_)
            // Rule 702.132a: another player's help changes no cost
            // (`mechanics::assist`).
            | AdditionalCost::Assist(_)
            // Rule 702.78a: conspire taps creatures (`mechanics::declared_costs`).
            | AdditionalCost::Conspire(_)
            // Rule 702.194a: teamwork adds no mana (`mechanics::declared_costs`).
            | AdditionalCost::Teamwork(_)
            // Rule 702.180a: harmonize's creature reduces the total cost
            // once it's determined (`mechanics::declared_cost_reductions`).
            | AdditionalCost::Harmonize(_)
            // Rule 702.119a: emerge's sacrifice reduces the total cost
            // once it's determined (`mechanics::declared_cost_reductions`).
            | AdditionalCost::Emerge(_)
            // Rule 702.48a: so does offering's.
            | AdditionalCost::Offering(_)
            // Rule 702.47a: added by `mechanics::optional_additional_costs`.
            | AdditionalCost::Splice(_)
            // Rules 118.8 / 601.2f: a life cost with its reduction, and any
            // amount of mana for counters (below).
            | AdditionalCost::LifeForReduction(_)
            | AdditionalCost::ManaForCounters { .. }
            // Rule 601.2b: choices that cost no mana (`engine::costs`).
            | AdditionalCost::Choose(_)
            | AdditionalCost::CreatureType(_)
            // Rule 701.59a: collecting evidence costs no mana (`engine::costs`).
            | AdditionalCost::CollectEvidence(_)
            // Rule 118.8: a mana option is added above (`or_pay_mana`);
            // others are paid by `engine::costs`.
            | AdditionalCost::OneOf(_)
            // Rule 701.26b: untapping costs no mana (`engine::costs`).
            | AdditionalCost::Untap(_) => {}
            // Rule 601.3: which permission casts it; no cost.
            AdditionalCost::OwnFlash => {
                if !def.abilities.iter().any(is_own_flash) {
                    return Err(InvalidAction::InvalidChoice {
                        reason: crate::i18n::msg!(
                            "errors-no-own-flash",
                            card = crate::i18n::Arg::name(&def.name)
                        ),
                    });
                }
            }
            // "You may cast this as though it had flash if you pay [cost] more".
            AdditionalCost::FlashSurcharge => {
                let Some(extra) = def.abilities.iter().find_map(|a| match a {
                    Ability::FlashIfPaying(cost) => Some(cost),
                    _ => None,
                }) else {
                    return Err(InvalidAction::InvalidChoice {
                        reason: crate::i18n::msg!("errors-no-flash-surcharge", card = crate::i18n::Arg::name(&def.name)),
                    });
                };
                total.symbols.extend(extra.symbols.iter().cloned());
            }
        }
    }
    for a in &def.abilities {
        match a {
            // Rule 118.8: "[cost] or pay [mana]" pays the mana when nothing
            // is named for the other way.
            Ability::AdditionalCost(cost) if or_pay_mana(cost, payment).is_some() => {
                if let Some(mana) = or_pay_mana(cost, payment) {
                    total.symbols.extend(mana.symbols.iter().cloned());
                }
            }
            // Rules 118.8 / 701.67a: "as an additional cost to cast this
            // spell, waterbend [cost]": its mana is part of the total cost
            // (tapping permanents pays some of it, `tap_to_pay`).
            Ability::AdditionalCost(Cost::Mana(mana) | Cost::Waterbend(mana)) => {
                total.symbols.extend(mana.symbols.iter().cloned());
            }
            // Rule 118.8b: "you may pay [mana]" or "you may waterbend
            // [cost]", when chosen.
            Ability::OptionalAdditionalCost(Cost::Mana(mana) | Cost::Waterbend(mana))
                if payment.additional.contains(&AdditionalCost::OptionalCost) =>
            {
                total.symbols.extend(mana.symbols.iter().cloned());
            }
            _ => {}
        }
    }
    // Rule 118.9d: additional costs (above) and reductions apply to an
    // alternative cost too. Rule 118.9c: the card's mana cost itself is
    // unchanged (its mana value still comes from `def.mana_cost`).
    // Rule 601.2f: the total cost is the mana or alternative cost plus
    // additional costs and cost increases, minus cost reductions (which
    // reduce only generic mana, never below {0}).
    let active = all_active_statics(s);
    let statics = cost_statics(s, &active);
    for (st, controller, src) in &statics {
        let (spells, increase) = match st {
            StaticAbility::CostIncrease { spells, amount } if *amount > 0 => {
                (spells, vec![ManaSymbol::Generic(*amount)])
            }
            StaticAbility::CostIncreaseMana { spells, mana } => (spells, mana.symbols.clone()),
            _ => continue,
        };
        if being_cast(s, spells, def, player, card, *controller, *src) {
            total.symbols.extend(increase);
        }
    }
    // Rule 601.2f: "[spells] cost {X} more, where X is ..." ("for each
    // target": the spell's chosen targets, 601.2c).
    for (st, controller, src) in &statics {
        if let StaticAbility::CostIncreaseBy { spells, amount } = st
            && being_cast(s, spells, def, player, card, *controller, *src)
        {
            let n = static_cost_amount(s, amount, *controller, src.unwrap_or(card), card, targets);
            if n > 0 {
                total.symbols.push(ManaSymbol::Generic(n));
            }
        }
    }
    // Rule 601.2f: "spells your opponents cast that target this creature
    // cost {N} more", determined with the chosen targets (601.2c).
    let targeting = targeting_cost_increase(s, player, targets.look_to_add());
    if targeting > 0 {
        total.symbols.push(ManaSymbol::Generic(targeting));
    }
    // Rule 601.2f: "this spell costs {1} more for each target beyond the
    // first", determined with the chosen targets.
    for ability in &def.abilities {
        if let Ability::CostsMoreBy(more) = ability {
            let mut ctx = ResolutionContext::new(player, card);
            ctx.targets = targets.for_context();
            ctx.x = x;
            let n = crate::engine::resolve::amount(s, &ctx, more).max(0) as u32;
            if n > 0 {
                total.symbols.push(ManaSymbol::Generic(n));
            }
        }
        // "{W}{U} more for each target beyond the first": the symbols, that
        // many times.
        if let Ability::CostsMoreMana { mana, times } = ability {
            let mut ctx = ResolutionContext::new(player, card);
            ctx.targets = targets.for_context();
            ctx.x = x;
            let n = crate::engine::resolve::amount(s, &ctx, times).max(0);
            for _ in 0..n {
                total.symbols.extend(mana.symbols.iter().cloned());
            }
        }
    }
    // Rules 601.2f / 400.7h: "each spell cast this way costs {N} more":
    // the effect that let the card be cast applies to the spell it becomes.
    // Rules 601.2c / 601.2f: "if that spell doesn't target [a creature you
    // control]": judged with the targets chosen.
    let increase: u32 = s
        .permissions_to_play(player, card)
        .filter(|p| {
            p.extra_generic_unless_targets.as_ref().is_none_or(|f| {
                !targets.look().iter().any(|t| {
                    matches!(t, Target::Object(id)
                        if targets::object_matches(s, f, *id, Asker::new(player, p.source)))
                })
            })
        })
        .map(|p| p.extra_generic)
        .sum();
    if increase > 0 {
        total.symbols.push(ManaSymbol::Generic(increase));
    }
    // Rules 118.8 / 601.2f / 400.7h: "by paying {R}{R} in addition to its
    // other costs".
    for extra in s
        .permissions_to_play(player, card)
        .filter_map(|p| p.extra_mana.as_ref())
    {
        total.symbols.extend(extra.symbols.iter().cloned());
    }
    // Rules 118.8 / 601.2b / 601.2f: any amount of mana permanents offer
    // for counters, each paid at most once, added to the total cost.
    let offers = mana_for_counters_offers(s, def, card, player);
    let mut named: Vec<ObjectId> = vec![];
    for extra in &payment.additional {
        let AdditionalCost::ManaForCounters { source, amount } = extra else {
            continue;
        };
        if named.contains(source) || !offers.iter().any(|(o, _)| o == source) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-no-mana-for-counters",
                    card = crate::error::object_name(s, *source)
                ),
            });
        }
        named.push(*source);
        if *amount > 0 {
            total.symbols.push(ManaSymbol::Generic(*amount));
        }
    }
    // Rule 107.3a: whether the cost being paid has an X (before a reduction
    // counts it as the generic mana it was chosen to be).
    let has_x = x_reduced || total.x_count() > 0;
    // Rules 107.3 / 601.2h: "spend only [color] mana on X", of whichever of
    // the costs added so far has the X (a kicker's too). It's still generic
    // mana that a reduction may cut, after the rest.
    if let Some(mana) = def.abilities.iter().find_map(|a| match a {
        Ability::SpendOnlyColorOnX(mana) => Some(*mana),
        _ => None,
    }) {
        total = total.with_x_paid_in(mana, x);
    }
    // Rules 601.2f / 118.7a / 400.7h: "that copy costs {N} less to cast":
    // the effect that let the card be cast reduces the spell's cost.
    let permission_reduction: u32 = s
        .permissions_to_play(player, card)
        .map(|p| p.generic_reduction)
        .sum();
    reduce_generic_with_x(
        &mut total,
        cost_reduction(s, def, card, player, targets, payment, x)
            + permission_reduction
            + less_this_way,
        x,
    );
    // Rules 118.7b-d: "spells you cast cost {W}{U}{B}{R}{G} less" [for
    // each matching object, counted for the reducing permanent's
    // controller with it as "this"].
    let symbol_reductions: Vec<(ManaCost, u32, bool)> = {
        let _layers = s.layer_session();
        s.static_sources()
            .filter(|o| o.controller == player)
            .flat_map(|src| {
                s.active_statics(src)
                    .into_iter()
                    .filter_map(|st| match st {
                        StaticAbility::CostReductionMana {
                            spells,
                            mana,
                            per,
                            colored_only,
                        } if being_cast(s, &spells, def, player, card, player, Some(src.id)) => {
                            let times = per.as_ref().map_or(1, |f| {
                                targets::matching_objects(s, f, Asker::new(player, Some(src.id)))
                                    .len() as u32
                            });
                            Some((mana, times, colored_only))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    for (mana, times, colored_only) in &symbol_reductions {
        reduce_by_mana_symbols(&mut total, mana, *times, x, *colored_only);
    }
    for ability in &def.abilities {
        if let Ability::CostsLessMana { mana, times } = ability {
            // "If it targets ...": the chosen targets.
            let mut ctx = ResolutionContext::new(player, card);
            ctx.targets = targets.for_context();
            ctx.x = x;
            let times = crate::engine::resolve::amount(s, &ctx, times).max(0) as u32;
            reduce_by_mana(&mut total, mana, times, x);
        }
    }
    // Rules 118.8 / 601.2b / 601.2f: optional life costs permanents offer,
    // each paid at most once, with the reduction linked to it.
    let offers = life_for_reduction_offers(s, def, card, player);
    let mut named: Vec<ObjectId> = vec![];
    for extra in &payment.additional {
        let AdditionalCost::LifeForReduction(id) = extra else {
            continue;
        };
        if named.contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-life-cost-once",
                    card = crate::error::object_name(s, *id)
                ),
            });
        }
        let Some((_, life, mana)) = offers.iter().find(|(o, _, _)| o == id) else {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-no-life-payment",
                    card = crate::error::object_name(s, *id)
                ),
            });
        };
        named.push(*id);
        keyword_costs.push(Cost::PayLife(*life));
        // "This effect reduces only the amount of [color] mana you pay."
        reduce_by_mana_symbols(&mut total, mana, 1, x, true);
    }
    // Rule 601.2f: "each spell that would cost less than three mana to cast
    // costs three mana to cast", after everything else.
    let least = statics
        .iter()
        .filter_map(|(st, controller, src)| match st {
            StaticAbility::MinimumTotalMana { spells, mana }
                if being_cast(s, spells, def, player, card, *controller, *src) =>
            {
                Some(*mana)
            }
            _ => None,
        })
        .max();
    if let Some(least) = least {
        // A {B} paid with life is still a mana of the cost, only paid another
        // way (`StaticAbility::PayLifeForMana`); a Phyrexian symbol paid with
        // life isn't one (107.4f).
        let mut paid_with_life = symbols_paid_with_life(s, player, &total, payment)?;
        paid_with_life.retain(|symbol| !symbol.is_phyrexian());
        total = tap_to_pay::with_x(&total, x);
        total.at_least(least.saturating_sub(paid_with_life.len() as u32));
    }
    // Rule 702.33a: and the parts of the kicker costs paid that aren't mana.
    keyword_costs.extend(kicker_costs);
    Ok((total, has_x, kicked, keyword_costs))
}

/// Rules 118.8 / 601.2b: the permanents `player` controls whose static
/// ability offers an optional life payment for `card` as `player` casts it
/// (`StaticAbility::OptionalLifeForReduction`): each with the life and the
/// mana it reduces.
pub(crate) fn life_for_reduction_offers(
    s: &GameState,
    def: &CardDefinition,
    card: ObjectId,
    player: PlayerId,
) -> Vec<(ObjectId, u32, ManaCost)> {
    let _layers = s.layer_session();
    s.static_sources()
        .filter(|o| o.controller == player)
        .flat_map(|src| {
            s.active_statics(src)
                .into_iter()
                .filter_map(|st| match st {
                    StaticAbility::OptionalLifeForReduction { spells, life, mana }
                        if being_cast(s, &spells, def, player, card, player, Some(src.id)) =>
                    {
                        Some((src.id, life, mana))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Rules 118.8 / 601.2b: the permanents `player` controls whose static
/// ability offers to pay any amount of mana for counters as `player` casts
/// `card` (`StaticAbility::OptionalManaForCounters`), each with the kind of
/// counter.
pub(crate) fn mana_for_counters_offers(
    s: &GameState,
    def: &CardDefinition,
    card: ObjectId,
    player: PlayerId,
) -> Vec<(ObjectId, CounterKind)> {
    let _layers = s.layer_session();
    s.static_sources()
        .filter(|o| o.controller == player)
        .flat_map(|src| {
            s.active_statics(src)
                .into_iter()
                .filter_map(|st| match st {
                    StaticAbility::OptionalManaForCounters { spells, counter }
                        if being_cast(s, &spells, def, player, card, player, Some(src.id)) =>
                    {
                        Some((src.id, counter))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Rules 614.1c / 611.3a / 122.6: the counters a permanent entering from
/// a spell gets for the mana paid for them (`CostsPaid::mana_for_counters`),
/// from each permanent that offered it whose ability still applies.
pub(crate) fn counters_for_mana_paid(s: &GameState, id: ObjectId) -> Vec<(CounterKind, u32)> {
    let Some(obj) = s.object(id) else {
        return vec![];
    };
    obj.costs_paid
        .mana_for_counters
        .iter()
        .filter(|(_, n)| *n > 0)
        .filter_map(|(source, n)| {
            let src = s.object(*source).filter(|o| o.is_on_battlefield())?;
            s.active_statics(src).into_iter().find_map(|st| match st {
                StaticAbility::OptionalManaForCounters { counter, .. } => Some((counter, *n)),
                _ => None,
            })
        })
        .collect()
}

/// Rules 601.2f / 118.8: "spells your opponents cast that target this
/// creature cost an additional N life to cast": a life cost for each such
/// ability of each permanent the spell targets.
pub(super) fn targeting_life_costs(
    s: &GameState,
    player: PlayerId,
    targets: &[Target],
) -> Vec<Cost> {
    let _layers = s.layer_session();
    let mut targeted: Vec<ObjectId> = vec![];
    for t in targets {
        if let Target::Object(id) = t
            && !targeted.contains(id)
        {
            targeted.push(*id);
        }
    }
    let mut costs = vec![];
    for id in targeted {
        let Some(obj) = s.object(id).filter(|o| o.is_on_battlefield()) else {
            continue;
        };
        for st in s.active_statics(obj) {
            if let StaticAbility::TargetingThisCostsLife { casters, life } = st {
                let applies = GameState::who_ok(casters, player, obj.controller);
                if applies {
                    costs.push(Cost::PayLife(life));
                }
            }
        }
    }
    costs
}

/// Rule 601.2f: "spells your opponents cast that target this creature cost
/// {N} more to cast": the generic mana added for each such ability of each
/// permanent the spell targets, and of each spell it targets that says so
/// while it's on the stack (113.6g).
fn targeting_cost_increase(s: &GameState, player: PlayerId, targets: &[Target]) -> u32 {
    let _layers = s.layer_session();
    let mut targeted: Vec<ObjectId> = vec![];
    for t in targets {
        if let Target::Object(id) = t
            && !targeted.contains(id)
        {
            targeted.push(*id);
        }
    }
    let mut more = 0;
    for id in targeted {
        let Some(obj) = s
            .object(id)
            .filter(|o| o.is_on_battlefield() || o.has_static_working_on_the_stack())
        else {
            continue;
        };
        for st in s.active_statics(obj) {
            if let StaticAbility::TargetingThisCostsMore { casters, amount } = st
                && GameState::who_ok(casters, player, obj.controller)
            {
                more += amount;
            }
        }
    }
    more
}

/// Rules 107.4f / 118.13: the symbols of `cost` the payment pays with life
/// (`Payment::phyrexian_life`, `Payment::life_for`), refused unless they all
/// may be: Phyrexian ones, and those an effect lets `player` pay life for.
pub(crate) fn symbols_paid_with_life(
    s: &GameState,
    player: PlayerId,
    cost: &ManaCost,
    payment: &Payment,
) -> Result<Vec<ManaSymbol>, InvalidAction> {
    LIFE_PAYABLE.with_borrow_mut(|told| {
        // The action's own cost is the first asked about.
        if let Some(told @ None) = told {
            *told = Some(cost.life_symbols(&s.life_for_mana(player)));
        }
    });
    let n = payment.phyrexian_life as usize;
    if n == 0 && payment.life_for.is_empty() {
        return Ok(vec![]);
    }
    let payable = cost.life_symbols(&s.life_for_mana(player));
    let mut left = payable.clone();
    let named = payment.life_for.iter().all(|paid| {
        let found = left.iter().position(|s| s == paid);
        found.map(|i| left.remove(i)).is_some()
    });
    if n > payable.len() || !named || !(payment.life_for.is_empty() || payment.life_for.len() == n)
    {
        return Err(InvalidAction::NotPayableWithLife {
            cost: cost.clone(),
            payable,
        });
    }
    Ok(if payment.life_for.is_empty() {
        payable[..n].to_vec()
    } else {
        payment.life_for.clone()
    })
}

/// Rule 107.4f: the cost left to pay with mana once the symbols the payment
/// chose are paid with 2 life each, and that life (checked against rule
/// 119.4).
pub(crate) fn phyrexian_payment(
    s: &GameState,
    player: PlayerId,
    cost: &ManaCost,
    payment: &Payment,
    paying: CostFor,
) -> Result<(ManaCost, i32), InvalidAction> {
    let paid = symbols_paid_with_life(s, player, cost, payment)?;
    let life = 2 * paid.len() as i32;
    if life > 0 && (s.player(player).life < life || cant_pay_life(s, player, paying)) {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-need-life", life = life),
        });
    }
    Ok((cost.without_symbols(&paid), life))
}

/// Rules 116.2 / 118.13c / 601.2g-h: pays the mana of a special action's
/// cost: the symbols the payment chooses with 2 life each, the rest from the
/// pool once its mana abilities are activated. `object`: what the action is
/// taken with, which none of them may have taken.
pub(crate) fn pay_special_action_mana(
    s: &mut GameState,
    player: PlayerId,
    cost: &ManaCost,
    x: u32,
    payment: &Payment,
    purpose: PaymentPurpose,
    object: Option<ObjectId>,
) -> Result<(), InvalidAction> {
    let (mana, life) = phyrexian_payment(s, player, cost, payment, CostFor::Other)?;
    activate_mana_sources(s, player, payment)?;
    if let Some(object) = object {
        check_not_given_up(s, object)?;
    }
    pay_from_pool(s, player, &mana, x, purpose, payment.pool.as_deref())?;
    // Rule 119.4: the life its mana abilities cost is gone.
    if s.player(player).life < life {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-need-life", life = life),
        });
    }
    crate::engine::damage::pay_life(s, player, life);
    Ok(())
}

/// Rule 116.2c: a special action an effect allows: pay its cost, and its
/// effect happens at once, without using the stack (116.1); the player
/// then gets priority again (116.3).
pub(crate) fn take_special_action(
    s: &mut GameState,
    player: PlayerId,
    index: usize,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    // Rules 116.2c / 116.2d: one an effect allows, or a static offers.
    let grant = s
        .all_special_actions()
        .get(index)
        .filter(|g| g.controller == player && g.live(s))
        .cloned()
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-such-special-action"),
        })?;
    if (grant.costs.is_empty() && !payment.additional.is_empty()) || payment.alternative.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-special-action-only-mana"),
        });
    }
    let payer = CostPayer {
        player,
        source: grant.source,
        payment,
        x: 0,
        kind: AbilityPayKind::default(),
        paying: CostFor::Other,
        life_beside: 0,
        targets: &[],
    };
    payer.check(s, &grant.costs)?;
    pay_special_action_mana(
        s,
        player,
        &grant.cost,
        0,
        payment,
        PaymentPurpose::Other,
        None,
    )?;
    payer.pay(s, &grant.costs)?;
    s.log(msg!(
        "log-pays-for",
        player = s.player_arg(player),
        cost = crate::queries::special::grant_cost(&grant),
        source = crate::mechanics::face_down::name_arg(&grant.source_name)
    ));
    // Rule 116.2c: stopping a delayed triggered ability from triggering;
    // the action ends with it.
    if let Some(key) = grant.stops {
        s.delayed_triggers.retain(|d| d.key != Some(key));
        s.special_actions.retain(|g| g.stops != Some(key));
    }
    // Rule 116.2c: ending the effect.
    if let Some(key) = grant.ends {
        s.special_actions.retain(|g| g.ends != Some(key));
        zones::end_keyed_effects(s, key);
    }
    let mut ctx = crate::state::ResolutionContext::new(player, grant.source);
    ctx.targets = grant.targets.clone();
    crate::engine::resolve::execute(s, &grant.effect, &ctx);
    Ok(())
}

/// Rule 601.2b: the creature type the payment names for the spell's
/// "choose a creature type" cost (`Cost::ChooseCreatureType`, printed or,
/// when it's paid, optional), checked: one is needed exactly when the cost
/// is paid, and it must be a creature type (205.3m).
pub(super) fn chosen_creature_type_for_cost(
    def: &CardDefinition,
    payment: &Payment,
    optional_cost: bool,
) -> Result<Option<String>, InvalidAction> {
    let asks = asks_creature_type(def, optional_cost);
    let named: Vec<&String> = payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::CreatureType(t) => Some(t),
            _ => None,
        })
        .collect();
    match (asks, named.as_slice()) {
        (false, []) => Ok(None),
        (true, [t]) => crate::subtypes::creature_type_named(t)
            .map(|t| Some(t.to_string()))
            .ok_or_else(|| InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-isnt-creature-type", name = t.as_str()),
            }),
        (true, _) => Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-choose-one-creature-type"),
        }),
        (false, _) => Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-cost-no-creature-type"),
        }),
    }
}
