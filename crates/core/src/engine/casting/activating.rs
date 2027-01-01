//! Activating abilities (rule 602).

use super::{
    AbilityPayKind, Announced, activate_mana_sources_paying, activated_ability, add_or_pay_mana,
    all_active_statics, being_cast, check_mana_choice, cost_statics, mana_ability_choice,
    mana_ability_player, mana_chosen, mana_combination, mana_rider_triggers, mana_spent_from,
    own_mana_choice, reduce_by_mana, reduce_generic_with_x, resolve_mana_ability,
    sorcery_timing_ok, split_second_check, targets_picked, total_cost, triggered_mana_choices,
};
use crate::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use crate::action::{AdditionalCost, Payment};
use crate::card::CardDefinition;
use crate::engine::asker::Asker;
use crate::engine::costs::{CostFor, CostPayer, check_sacrifice_ban, sacrifice_bans};
use crate::engine::resolve::condition_holds_with;
use crate::engine::{history, status, tap_to_pay, targets, triggers};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaRider, ManaSymbol, ManaType, ManaUnit};
use crate::object::{AbilityIdentity, times_listed};
use crate::stack::{StackEntry, StackSource, TargetedBy};
use crate::state::{GameState, ResolutionContext};
use crate::target::Target;
use crate::zone::Zone;

/// "You may activate loyalty abilities of [filter] on any player's turn
/// any time you could cast an instant": does such an ability of a permanent
/// `player` controls apply to `source`?
fn loyalty_at_instant_speed(s: &GameState, player: PlayerId, source: ObjectId) -> bool {
    let _layers = s.layer_session();
    s.static_sources()
        .filter(|o| o.controller == player)
        .any(|src| {
            s.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::LoyaltyAbilitiesAtInstantSpeed { filter }
                    if targets::object_matches(s, filter, source, Asker::new(player, Some(src.id))))
            })
        })
}

/// Rule 606.3's exceptions that `player` has (static abilities of
/// permanents they control, or given to them until end of turn) applying
/// to `source`: the N of each "you may activate the loyalty abilities of
/// [filter] N times each turn rather than only once", and how many "you may
/// activate one of its loyalty abilities once this turn as though none ...
/// have been activated" there are.
pub(crate) fn loyalty_activation_statics(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
) -> (Vec<usize>, usize) {
    let _layers = s.layer_session();
    let mut times = vec![];
    let mut additional = 0;
    for src in s.static_sources().filter(|o| o.controller == player) {
        for st in s.active_statics(src).iter() {
            match st {
                StaticAbility::LoyaltyActivationsEachTurn { filter, times: n }
                    if targets::object_matches(
                        s,
                        filter,
                        source,
                        Asker::new(player, Some(src.id)),
                    ) =>
                {
                    times.push(*n as usize)
                }
                StaticAbility::AdditionalLoyaltyActivation { filter }
                    if targets::object_matches(
                        s,
                        filter,
                        source,
                        Asker::new(player, Some(src.id)),
                    ) =>
                {
                    additional += 1
                }
                _ => {}
            }
        }
    }
    (times, additional)
}

/// Rules 302.6 / 602.5a: may `source`'s {T} or {Q} abilities be activated
/// now: it isn't a summoning-sick creature, or it has haste, or a static
/// ability of a permanent its controller controls lets them activate its
/// abilities as though it had haste.
pub(crate) fn can_activate_tap_abilities(s: &GameState, source: ObjectId) -> bool {
    if status::can_tap_creature(s, source) {
        return true;
    }
    let Some(controller) = s.object(source).map(|o| o.controller) else {
        return false;
    };
    let _layers = s.layer_session();
    s.static_sources()
        .filter(|o| o.controller == controller)
        .any(|src| {
            s.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::ActivateAsThoughHaste { filter }
                    if targets::object_matches(s, filter, source, Asker::new(controller, Some(src.id))))
            })
        })
}

/// The mana, life and other costs effects add to the cost of activating
/// `ability` (rules 602.2b / 601.2f: "activated abilities of enchanted
/// creature cost {3} more to activate"), with these targets chosen.
/// Rule 605.1a: some apply only to abilities that are (or aren't) mana
/// abilities.
fn activation_cost_increases(
    s: &GameState,
    ability: &ActivatedAbility,
    player: PlayerId,
    source: ObjectId,
    targets: &[Target],
) -> (Vec<ManaSymbol>, u32, Vec<Cost>) {
    let _layers = s.layer_session();
    let mut increase: Vec<ManaSymbol> = vec![];
    let mut more_life = 0;
    let mut more_costs = vec![];
    for src in s.static_sources() {
        for st in s.active_statics(src).iter() {
            if let StaticAbility::ActivationCostIncrease {
                sources,
                mana,
                life,
                costs,
                abilities,
                targeting,
                activators,
                per_symbol,
            } = st
                && abilities.covers(ability)
                // Rule 602.2: only those the named players activate.
                && activators
                    .as_ref()
                    .is_none_or(|who| GameState::who_ok(*who, player, src.controller))
                && targets::object_matches(s, sources, source, Asker::new(src.controller, Some(src.id)))
                // Rule 601.2f: "that target [filter]", judged with the
                // targets chosen (601.2c), once however many match.
                && targeting.as_ref().is_none_or(|filter| {
                    targets.iter().any(|t| match t {
                        Target::Object(id) => {
                            targets::object_matches(s, filter, *id, Asker::new(src.controller, Some(src.id)))
                        }
                        _ => false,
                    })
                })
            {
                // Rules 107.4 / 602.1a: "for each [color] mana symbol in
                // their activation costs".
                let times = per_symbol.map_or(1, |color| {
                    ability
                        .costs
                        .iter()
                        .map(|c| match c {
                            Cost::Mana(m) => symbols_of(m, color),
                            _ => 0,
                        })
                        .sum()
                });
                for _ in 0..times {
                    // ({0}: a life payment only.)
                    increase.extend(
                        mana.symbols
                            .iter()
                            .filter(|m| **m != ManaSymbol::Generic(0))
                            .cloned(),
                    );
                    more_life += life;
                    more_costs.extend(costs.iter().cloned());
                }
            }
        }
    }
    (increase, more_life, more_costs)
}

/// Rule 107.4: how many of the mana symbols of a cost are of `color` (a
/// hybrid or Phyrexian symbol of it counts).
fn symbols_of(cost: &ManaCost, color: crate::mana::Color) -> usize {
    cost.symbols.iter().filter(|m| m.is_of_color(color)).count()
}

/// Rules 118.8 / 601.2f: the costs other than mana effects add to casting
/// `card` as `def` ("spells cost an additional \"Sacrifice a Swamp\" to cast
/// for each black mana symbol in their mana costs").
pub(crate) fn costs_added_to_casting(
    s: &GameState,
    def: &CardDefinition,
    player: PlayerId,
    card: ObjectId,
) -> Vec<Cost> {
    let mut added = vec![];
    for (st, controller, src) in cost_statics(s, &all_active_statics(s)) {
        if let StaticAbility::SpellCostsAlso {
            spells,
            costs,
            per_symbol,
        } = &st
            && being_cast(s, spells, def, player, card, controller, src)
        {
            let times = per_symbol.map_or(1, |color| {
                def.mana_cost.as_ref().map_or(0, |c| symbols_of(c, color))
            });
            for _ in 0..times {
                added.extend(costs.iter().cloned());
            }
        }
    }
    added
}

/// The costs other than mana and life effects add to activating `ability`
/// (`activation_cost_increases`), for the choices a client offers.
pub(crate) fn costs_added_to_activation(
    s: &GameState,
    ability: &ActivatedAbility,
    player: PlayerId,
    source: ObjectId,
) -> Vec<Cost> {
    activation_cost_increases(s, ability, player, source, &[]).2
}

/// Rules 602.2b / 601.2f / 118.7a: an activated ability's cost reductions,
/// determined once its targets and X are chosen: its own "this ability costs
/// {N} more / less to activate [if / for each ...]" and statics reducing the
/// activated abilities of its source ("activated abilities of artifact
/// tokens you control cost {1} less to activate"). Each reduces the generic
/// mana in its cost, never below {0}. `keyword`: the keyword ability it's
/// the activated form of (ninjutsu), if any.
pub(super) fn reduce_activation_cost(
    s: &GameState,
    ability: &mut ActivatedAbility,
    keyword: Option<&Ability>,
    player: PlayerId,
    source: ObjectId,
    targets: &[Target],
    x: u32,
) {
    let _layers = s.layer_session();
    // Rules 602.2b / 601.2f: cost increases are added to the activation cost
    // before reductions apply; 119.4: "an additional N life" is a life
    // payment added to the cost.
    let (mut increase, more_life, mut more_costs) =
        activation_cost_increases(s, ability, player, source, targets);
    let own = |amount: &crate::effect::Amount| {
        let mut ctx = ResolutionContext::new(player, source);
        ctx.targets = targets.iter().map(|t| Some(*t)).collect();
        ctx.x = x;
        crate::engine::resolve::amount(s, &ctx, amount).max(0) as u32
    };
    if let Some(more) = ability.costs_more.as_ref().map(own).filter(|n| *n > 0) {
        increase.push(ManaSymbol::Generic(more));
    }
    if more_life > 0 {
        ability.costs.push(Cost::PayLife(more_life));
    }
    ability.costs.append(&mut more_costs);
    if !increase.is_empty() {
        match ability.costs.iter_mut().find_map(|c| match c {
            Cost::Mana(m) => Some(m),
            _ => None,
        }) {
            Some(mana) => mana.symbols.extend(increase),
            None => ability.costs.push(Cost::Mana(ManaCost::from(increase))),
        }
    }
    // Rule 601.2f: reductions that can't take the cost's mana below a
    // floor first, each on its own (the order that reduces the most).
    let mut floored: Vec<(u32, u32)> = vec![];
    let mut n = 0;
    if let Some(less) = &ability.costs_less {
        n += own(less);
    }
    let own_less = ability.costs_less_mana.as_ref();
    let mut mana_less: Vec<(ManaCost, u32)> = own_less
        .map(|less| (less.mana.clone(), own(&less.times)))
        .into_iter()
        .collect();
    if let Some(keyword) = keyword {
        let (generic, mana) = crate::mechanics::activation_cost_reductions(
            s, keyword, ability, player, source, targets,
        );
        n += generic;
        mana_less.extend(mana.map(|mana| (mana, 1)));
    }
    for src in s.static_sources() {
        for st in s.active_statics(src).iter() {
            if let StaticAbility::ActivationCostReduction {
                sources,
                amount,
                targeting,
                min_mana,
                abilities,
                activators,
            } = st
                // Rules 605.1a / 606.3: only abilities of that kind; 602.2:
                // only those the named players activate.
                && abilities.covers(ability)
                && activators
                    .as_ref()
                    .is_none_or(|who| GameState::who_ok(*who, player, src.controller))
                && targets::object_matches(s, sources, source, Asker::new(src.controller, Some(src.id)))
                // Rule 601.2f: "that target [filter]", judged with the
                // targets chosen (601.2c).
                && targeting.as_ref().is_none_or(|filter| {
                    targets.iter().any(|t| match t {
                        Target::Object(id) => {
                            targets::object_matches(s, filter, *id, Asker::new(src.controller, Some(src.id)))
                        }
                        _ => false,
                    })
                })
            {
                let less = s
                    .evaluate_amount(amount, src.controller, Some(src.id))
                    .max(0) as u32;
                if *min_mana > 0 {
                    floored.push((less, *min_mana));
                } else {
                    n += less;
                }
            }
            // Rules 702.193a / 702.177a / 702.49a: "[power-up / exhaust]
            // abilities of [permanents] cost {N} less", "ninjutsu
            // abilities you activate cost {1} less", for its controller's
            // activations.
            if let StaticAbility::KeywordAbilitiesCostLess {
                keyword: class,
                filter,
                amount,
                for_each,
            } = st
                && src.controller == player
                && class.marks(keyword, ability)
                && targets::object_matches(s, filter, source, Asker::new(player, Some(src.id)))
            {
                // "For each Dragon you control" (rule 118.7a).
                n += match &for_each {
                    Some(f) => {
                        amount
                            * targets::matching_objects(
                                s,
                                f,
                                Asker::new(src.controller, Some(src.id)),
                            )
                            .len() as u32
                    }
                    None => *amount,
                };
            }
        }
    }
    // "This effect can't reduce the mana in that cost to less than one
    // mana": only as far as leaves that much (the mana value, X as chosen).
    for (less, floor) in floored {
        let mana_now: u32 = ability
            .costs
            .iter()
            .map(|c| match c {
                Cost::Mana(m) => m.mana_value() + m.x_count() * x,
                _ => 0,
            })
            .sum();
        reduce_activation_generic(ability, less.min(mana_now.saturating_sub(floor)), x);
    }
    // Rules 118.7a-d: the reductions with colored mana in them.
    if let Some(mana) = ability.costs.iter_mut().find_map(|c| match c {
        Cost::Mana(m) => Some(m),
        _ => None,
    }) {
        for (less, times) in &mana_less {
            reduce_by_mana(mana, less, *times, x);
        }
    }
    reduce_activation_generic(ability, n, x);
}

/// Rule 118.7a: takes up to `n` generic mana (X counting as its chosen
/// value) off an activation cost's mana, never below {0}.
fn reduce_activation_generic(ability: &mut ActivatedAbility, n: u32, x: u32) {
    let mut left = n;
    for cost in &mut ability.costs {
        if left == 0 {
            break;
        }
        if let Cost::Mana(mana) = cost {
            let there = |mana: &ManaCost| tap_to_pay::with_x(mana, x).most_generic();
            let before = there(mana);
            reduce_generic_with_x(mana, left, x);
            left -= before - there(mana);
        }
    }
}

/// Rules 602.5 / 101.2: a prohibited ability can't even begin to be
/// activated, a mana ability activated while paying a cost included.
fn check_activation_allowed(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: &ActivatedAbility,
) -> Result<(), InvalidAction> {
    if s.activation_prohibited(source, player, ability) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-ability-prohibited",
                card = crate::error::object_name(s, source)
            ),
        });
    }
    Ok(())
}

/// Rule 602.5b: "Activate only once each turn".
fn check_once_per_turn(
    s: &GameState,
    ability: &ActivatedAbility,
    source: ObjectId,
    index: usize,
    identity: &AbilityIdentity,
) -> Result<(), InvalidAction> {
    if activations_left(s, ability, source, index, identity) == Some(0) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-ability-once-per-turn",
                index = index,
                card = crate::error::object_name(s, source)
            ),
        });
    }
    Ok(())
}

/// Rule 602.5b: how many more times `source`'s ability may be activated this
/// turn, if it's one that says "activate only once each turn".
pub(crate) fn activations_left(
    s: &GameState,
    ability: &ActivatedAbility,
    source: ObjectId,
    index: usize,
    identity: &AbilityIdentity,
) -> Option<u32> {
    let obj = s.object(source).filter(|_| ability.once_per_turn)?;
    let so_far = times_listed(&obj.abilities_activated_this_turn, identity, index) as u32;
    Some(times_each_turn(s, ability, source, index).saturating_sub(so_far))
}

/// Rule 602.5b: how many times an "only once each turn" ability of
/// `source` may be activated this turn: once, or more when a
/// `StaticAbility::KeywordAbilitiesMoreTimesEachTurn` of the source's
/// controller covers it ("can boast twice").
fn times_each_turn(
    s: &GameState,
    ability: &ActivatedAbility,
    source: ObjectId,
    index: usize,
) -> u32 {
    let Some(obj) = s.object(source) else {
        return 1;
    };
    let keyword = s.ability_list(source).get(index).cloned();
    let mut times = 1;
    for src in s.static_sources() {
        if src.controller != obj.controller {
            continue;
        }
        for st in s.active_statics(src).iter() {
            if let StaticAbility::KeywordAbilitiesMoreTimesEachTurn {
                keyword: class,
                filter,
                times: n,
            } = st
                && class.marks(
                    keyword
                        .as_ref()
                        .filter(|a| !matches!(a, Ability::Activated(_))),
                    ability,
                )
                && targets::object_matches(
                    s,
                    filter,
                    source,
                    Asker::new(src.controller, Some(src.id)),
                )
            {
                times = times.max(*n);
            }
        }
    }
    times
}

/// "Activate only once" (exhaust 702.177a, power-up 702.193a): refused
/// once the ability of this object has been activated, unless an effect
/// allows more activations (`mechanics::activations_allowed`; an exhaust
/// mana ability activated while paying for an exhaust ability is
/// `exhaust_begun`, rule 702.177b).
fn check_once_ever(
    s: &GameState,
    ability: &ActivatedAbility,
    player: PlayerId,
    source: ObjectId,
    (index, identity): (usize, &AbilityIdentity),
    exhaust_begun: bool,
) -> Result<(), InvalidAction> {
    if ability.once_ever
        && s.object(source).is_some_and(|o| {
            times_listed(&o.abilities_activated_ever, identity, index) as u32
                >= crate::mechanics::activations_allowed(
                    s,
                    ability,
                    s.ability_list(source).get(index),
                    player,
                    source,
                    exhaust_begun,
                )
        })
    {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-ability-once-ever",
                card = crate::error::object_name(s, source)
            ),
        });
    }
    Ok(())
}

fn record_activation(
    s: &mut GameState,
    ability: &ActivatedAbility,
    source: ObjectId,
    identity: &AbilityIdentity,
) {
    if ability.once_per_turn
        && let Some(obj) = s.object_mut(source)
    {
        obj.abilities_activated_this_turn.push(identity.clone());
    }
    if ability.once_ever
        && let Some(obj) = s.object_mut(source)
    {
        obj.abilities_activated_ever.push(identity.clone());
    }
}

/// Rules 602.2b / 601.2h: what paying an activated ability's costs took, for
/// the event of activating it.
#[derive(Clone)]
struct PaidToActivate {
    mana: u32,
    sacrificed: u32,
    life: u32,
    mana_sources: Vec<crate::object::ManaSpentFrom>,
}

/// Rules 602.2b / 605.3a: the event of `player` activating `ability`
/// (`index`) of `source`, which was in `from`.
#[allow(clippy::too_many_arguments)]
fn activation_event(
    player: PlayerId,
    source: ObjectId,
    ability: &ActivatedAbility,
    keyword: Option<&Ability>,
    (index, identity): (usize, AbilityIdentity),
    loyalty_removed: u32,
    pay_kind: AbilityPayKind,
    on_stack: Option<ObjectId>,
    from: Option<Zone>,
    paid: PaidToActivate,
) -> crate::event::GameEvent {
    crate::event::GameEvent::AbilityActivated {
        player,
        source,
        loyalty: ability.is_loyalty(),
        loyalty_removed,
        equip: pay_kind.equip,
        ability: on_stack,
        index: Some(index),
        identity: Some(identity),
        // Rules 702.177a / 702.193a / 702.49a: an exhaust, power-up or
        // ninjutsu ability.
        keyword: crate::ability::ActivatedKeyword::of(keyword, ability),
        mana_ability: ability.mana_ability,
        mana_spent: paid.mana,
        // Rules 602.1a / 107.5: {T} among its costs.
        tap_cost: ability.costs.iter().any(|c| matches!(c, Cost::Tap)),
        // Rules 602.1a / 107.3: {X} among them, before a reduction counted
        // it as the generic mana it was chosen to be.
        x_in_cost: pay_kind.contains_x,
        from,
        sacrificed: paid.sacrificed,
        life_paid: paid.life,
        mana_spent_sources: paid.mana_sources,
    }
}

/// Rule 700.2: whether mode `mode` was chosen before for a "choose one
/// that hasn't been chosen" ability of `source` (the same object, 400.7).
pub(crate) fn mode_chosen_before(s: &GameState, source: ObjectId, mode: usize) -> bool {
    s.object(source)
        .is_some_and(|o| o.chosen_modes.contains(&mode))
}

/// Rule 700.2: whether `mode` of `source`'s "choose one that hasn't been
/// chosen this turn" ability was chosen this turn.
pub(crate) fn mode_chosen_this_turn(s: &GameState, source: ObjectId, mode: usize) -> bool {
    s.object(source)
        .is_some_and(|o| o.chosen_modes_this_turn.contains(&mode))
}

/// Rules 701.2 / 701.2a: to activate an activated ability is to put it
/// onto the stack (unless it's a mana ability, 605.3a) and pay its costs.
#[allow(clippy::too_many_arguments)]
pub(crate) fn activate_ability(
    s: &mut GameState,
    player: PlayerId,
    source: ObjectId,
    index: usize,
    targets: Vec<Target>,
    payment: &Payment,
    mana_choice: Option<ManaType>,
    x: u32,
    mode: Option<usize>,
) -> Result<(), InvalidAction> {
    activate_ability_through(
        s,
        player,
        source,
        index,
        targets,
        payment,
        mana_choice,
        x,
        mode,
        ActivationThrough::Activated,
    )
}

/// How far [`activate_ability_through`] goes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ActivationThrough {
    /// The whole activation.
    Activated,
    /// Up to and including the check of the costs other than mana, made
    /// before any mana ability is activated (rules 602.2b, 601.2g-h).
    CostsBeforeMana,
    /// The whole activation of a mana ability while its player pays a cost
    /// (rules 601.2g, 605.3a; `activate_mana_sources_paying`).
    WhilePaying {
        /// Rule 702.177b: they've begun to activate an exhaust ability.
        exhaust_begun: bool,
        /// What's paid for is on the stack or resolving.
        on_stack: bool,
    },
}

/// Rules 601.2c / 601.2f: how much mana casting `card` as `def` costs
/// `player` with these targets, modes and X, its increases and reductions
/// applied, however it may be paid (but for what the permission it's cast by
/// takes off, the same for any targets); `None` if it can't be cast so.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spell_mana_value(
    s: &GameState,
    def: &CardDefinition,
    card: ObjectId,
    player: PlayerId,
    payment: &Payment,
    targets: &[Target],
    modes: &[usize],
    x: u32,
) -> Option<u32> {
    total_cost(
        s,
        def,
        card,
        player,
        payment,
        Announced(targets),
        modes,
        x,
        0,
    )
    .ok()
    .map(|(cost, ..)| tap_to_pay::with_x(&cost, x).mana_value())
}

/// Rules 602.2b / 601.2f: how much mana activating ability `index` of
/// `source` costs `player` with these targets (and this X, unless its text
/// defines it, 107.3c), its increases and reductions applied, however it may
/// be paid. `ability` is its activated form.
pub(crate) fn activation_mana_value(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    index: usize,
    ability: &ActivatedAbility,
    targets: &[Target],
    x: u32,
) -> u32 {
    let mut ability = ability.clone();
    let x = match &ability.x_is {
        Some(amount) => {
            let mut ctx = ResolutionContext::new(player, source);
            ctx.targets = targets.iter().copied().map(Some).collect();
            ctx.granted_by = ability.granted_by;
            crate::engine::resolve::amount(s, &ctx, amount).max(0) as u32
        }
        None => x,
    };
    let keyword = s.ability_list(source).get(index).cloned();
    reduce_activation_cost(
        s,
        &mut ability,
        keyword.as_ref(),
        player,
        source,
        targets,
        x,
    );
    ability
        .costs
        .iter()
        .map(|c| match c {
            Cost::Mana(m) => m.mana_value() + m.x_count() * x,
            _ => 0,
        })
        .sum()
}

/// Rules 602.2b / 601.2g-h: whether the costs of the activation `action`
/// asks for other than its mana can be paid as things stand, before any of
/// its mana sources is activated: the check [`activate_ability`] makes
/// there, made on a copy of `s`. The mana sources an action names don't
/// change the answer (activating them only spends what they cost), so a
/// search for mana sources (`queries::auto_payment`) asks it once instead
/// of trying every choice of sources against a cost no mana pays.
/// Ok for an action that isn't an activation.
pub(crate) fn activation_costs_before_mana(
    s: &GameState,
    action: &crate::action::GameAction,
) -> Result<(), InvalidAction> {
    // As `apply` reads it.
    let crate::action::GameAction::ActivateAbility {
        player,
        source,
        ability,
        targets,
        payment,
        mana_choice,
        x,
        mode,
    } = action.clone().without_trailing_unchosen_targets()
    else {
        return Ok(());
    };
    activate_ability_through(
        &mut s.clone(),
        player,
        source,
        ability,
        targets,
        &payment,
        mana_choice,
        x,
        mode,
        ActivationThrough::CostsBeforeMana,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn activate_ability_through(
    s: &mut GameState,
    player: PlayerId,
    source: ObjectId,
    index: usize,
    targets: Vec<Target>,
    payment: &Payment,
    mana_choice: Option<ManaType>,
    x: u32,
    mode: Option<usize>,
    through: ActivationThrough,
) -> Result<(), InvalidAction> {
    let mut ability = activated_ability(s, player, source, index)?;
    // Rule 602.1: where its source is before its costs move it.
    let from = s.object(source).map(|o| o.zone);
    // Rules 700.2 / 700.2a: a modal activated ability's mode is chosen as
    // it's activated; its targets and effect are the ability's.
    if ability.modes.is_empty() {
        if mode.is_some() {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-ability-not-modal"),
            });
        }
    } else {
        let Some(chosen) = mode.and_then(|m| ability.modes.get(m)).cloned() else {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-choose-ability-mode",
                    count = ability.modes.len(),
                    card = crate::error::object_name(s, source)
                ),
            });
        };
        // Rule 700.2: "choose one that hasn't been chosen".
        if ability.modes_once && mode.is_some_and(|m| mode_chosen_before(s, source, m)) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-mode-already-chosen"),
            });
        }
        if ability.modes_once
            && let Some(m) = mode
            && let Some(obj) = s.object_mut(source)
        {
            obj.chosen_modes.push(m);
        }
        // Rule 700.2: "choose one that hasn't been chosen this turn".
        if ability.modes_once_each_turn && mode.is_some_and(|m| mode_chosen_this_turn(s, source, m))
        {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-mode-already-chosen"),
            });
        }
        if ability.modes_once_each_turn
            && let Some(m) = mode
            && let Some(obj) = s.object_mut(source)
        {
            obj.chosen_modes_this_turn.push(m);
        }
        ability.targets = chosen.targets;
        ability.effect = chosen.effect;
    }
    let dilemma = !ability.modes.is_empty();
    // Rule 107.3c: X defined by the text is that value; its controller
    // doesn't choose it.
    let x = match &ability.x_is {
        Some(amount) => {
            // "X is twice the mana value of that spell": its target.
            let mut ctx = crate::state::ResolutionContext::new(player, source);
            ctx.targets = targets.iter().copied().map(Some).collect();
            // Rule 201.5a: "remove all aim counters from [the granter]".
            ctx.granted_by = ability.granted_by;
            crate::engine::resolve::amount(s, &ctx, amount).max(0) as u32
        }
        None => x,
    };
    // Rules 107.3 / 601.2h: "spend only [color] mana on X".
    if let Some(paid_with) = ability.x_color {
        for cost in &mut ability.costs {
            if let Cost::Mana(mana) = cost {
                *mana = mana.with_x_paid_in(paid_with, x);
            }
        }
    }
    // Rules 107.7 / 107.3: "[−X]" removes the X chosen as it's activated.
    for cost in &mut ability.costs {
        if matches!(cost, Cost::LoyaltyMinusX) {
            *cost = Cost::Loyalty(-(x as i32));
        }
    }
    // Rules 107.3a / 602.2b: X is chosen before the targets (601.2b-c), so
    // a target restriction naming X reads that value, at activation and when
    // the targets are checked again as it resolves (608.2b).
    for spec in &mut ability.targets {
        if let crate::target::TargetFilter::Object(filter) = &mut spec.filter {
            filter.fix_x(x);
        }
    }
    // Rules 107.3a / 602.2b: so does a cost naming X ("sacrifice a creature
    // you control with mana value X"), paid with the announced value.
    for cost in &mut ability.costs {
        cost.fix_x(x);
    }
    // Rule 606.5: additional loyalty costs combine with the printed one
    // into a single cost to add or remove loyalty counters.
    let extra: i32 = s
        .player_statics(player, |st| {
            matches!(st, StaticAbility::AdditionalLoyaltyCost(_))
        })
        .iter()
        .filter_map(|st| match st {
            StaticAbility::AdditionalLoyaltyCost(n) => Some(*n),
            _ => None,
        })
        .sum();
    if extra != 0 {
        for cost in &mut ability.costs {
            if let Cost::Loyalty(change) = cost {
                *change += extra;
            }
        }
    }
    // Rule 201.5a: the costs of an ability another object granted name that
    // object, not others with its name.
    if let Some(granter) = ability.granted_by {
        for cost in &mut ability.costs {
            cost.name_granter(granter);
        }
    }
    let source_name = s.name_of(source);
    // "Activated abilities of [sources] can't be activated [unless they're
    // mana abilities]" (rules 101.2, 602.5: a prohibited ability can't even
    // begin to be activated).
    check_activation_allowed(s, player, source, &ability)?;
    // Rule 702.61a: nothing but mana abilities under split second.
    if !ability.mana_ability {
        split_second_check(s)?;
    }
    let loyalty_change = ability.costs.iter().find_map(|c| match c {
        Cost::Loyalty(n) => Some(*n),
        _ => None,
    });
    // Rules 602.5d / 606.3: "activate only as a sorcery" (a loyalty ability
    // may have its timing loosened by an effect).
    let instant_speed_loyalty =
        loyalty_change.is_some() && loyalty_at_instant_speed(s, player, source);
    // Rule 605.3a: also for a mana ability, which then can't pay for a spell
    // or ability on the stack (601.2a, 602.2a).
    let (while_paying, exhaust_begun, on_stack) = match through {
        ActivationThrough::WhilePaying {
            exhaust_begun,
            on_stack,
        } => (true, exhaust_begun, on_stack),
        _ => (false, false, false),
    };
    // Rules 702.6a / 602.5d: "activate equip abilities any time you could
    // cast an instant".
    let instant_speed_equip = ability.sorcery_speed
        && s.ability_list(source)
            .get(index)
            .is_some_and(crate::mechanics::equip::is_equip)
        && s.player_has(player, |st| {
            matches!(st, StaticAbility::EquipAtInstantSpeed)
        });
    if ability.sorcery_speed
        && !instant_speed_loyalty
        && !instant_speed_equip
        && (on_stack || !sorcery_timing_ok(s, player))
    {
        return Err(InvalidAction::SorceryTiming);
    }
    let identity = s.ability_identity(source, index);
    check_once_per_turn(s, &ability, source, index, &identity)?;
    // "Activate only once" (an effect may allow more activations,
    // `mechanics::activations_allowed`).
    check_once_ever(
        s,
        &ability,
        player,
        source,
        (index, &identity),
        exhaust_begun,
    )?;
    // Rule 602.5c: "Activate only if ..." / "only during your turn".
    // Rules 107.3a / 602.2b: the X announced for this activation is its X
    // ("X can't be 0").
    let kicked = s.object(source).is_some_and(|o| o.kicked);
    let mut condition_ctx = ResolutionContext::new(player, source);
    condition_ctx.kicked = s
        .object(source)
        .map(|o| o.kicked_with)
        .filter(|k| *k != 0 && kicked)
        .unwrap_or(u32::from(kicked));
    condition_ctx.x = x;
    // Rule 602.5b: "activate no more than twice each turn" counts this
    // ability's own activations (`EventPredicate::ThisAbility`).
    condition_ctx.ability_index = Some(index);
    condition_ctx.ability_identity = Some(identity.clone());
    if let Some(c) = &ability.condition
        && !condition_holds_with(s, c, &condition_ctx)
    {
        if while_paying {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-mana-ability-not-now",
                    card = crate::error::object_name(s, source)
                ),
            });
        }
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-ability-not-now",
                card = crate::error::object_name(s, source)
            ),
        });
    }
    // Rule 602.2b: targets, then costs. Kicker, flash surcharges and
    // "remove counters to cast" belong to spells, not abilities.
    if payment.additional.iter().any(|c| {
        matches!(
            c,
            AdditionalCost::Kicker { .. }
                | AdditionalCost::KickerAt(_)
                | AdditionalCost::FlashSurcharge
                | AdditionalCost::OwnFlash
                | AdditionalCost::Convoke(_)
                | AdditionalCost::Improvise(_)
                | AdditionalCost::Delve(_)
                | AdditionalCost::Casualty(_)
                | AdditionalCost::Teamwork(_)
                | AdditionalCost::OptionalCost
                | AdditionalCost::Gift(_)
                | AdditionalCost::Assist(_)
                | AdditionalCost::Conspire(_)
                | AdditionalCost::Choose(_)
                | AdditionalCost::CreatureType(_)
                | AdditionalCost::Harmonize(_)
                | AdditionalCost::Emerge(_)
                | AdditionalCost::Offering(_)
                | AdditionalCost::Splice(_)
        ) || (matches!(c, AdditionalCost::Return(_))
            && !ability
                .costs
                .iter()
                .any(|c| matches!(c, Cost::ReturnMatching { .. } | Cost::ReturnX(_))))
            || (matches!(c, AdditionalCost::PutIntoGraveyard(_))
                && !ability
                    .costs
                    .iter()
                    .any(|c| matches!(c, Cost::PutIntoGraveyard { .. })))
            || (matches!(c, AdditionalCost::Unattach(_))
                && !ability.costs.iter().any(|c| matches!(c, Cost::Unattach(_))))
    }) {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-ability-cost-extras"),
        });
    }
    // Rule 602.2b (601.2c): targets chosen at random are picked now.
    let picked = targets::pick_random_targets(
        s,
        &ability.targets,
        &targets,
        player,
        Some(source),
        TargetedBy::ActivatedAbility,
    )?;
    let targets = targets_picked(s, player, picked).unwrap_or(targets);
    targets::validate_targets(
        s,
        &ability.targets,
        &targets,
        player,
        Some(source),
        TargetedBy::ActivatedAbility,
    )?;
    let mut target_ctx = ResolutionContext::new(player, source);
    target_ctx.x = x;
    // Rule 601.2d: "damage equal to that Equipment's mana value divided as
    // you choose": what the payment unattaches or otherwise pays with.
    target_ctx.paid_for_cost =
        crate::engine::costs::to_be_paid_with(s, player, source, &ability.costs, payment);
    targets::check_target_set(s, &ability.targets, &targets, &target_ctx)?;
    targets::check_required_targets(s, &ability.targets, &targets, source, None, &target_ctx)?;
    targets::hold_attached(s, &mut ability.targets, source);
    // Rules 602.2b / 118.9: an alternative cost a static ability allows
    // replaces it.
    let keyword = s.ability_list(source).get(index).cloned();
    let alternative_used = match &keyword {
        Some(keyword) => crate::mechanics::activation_alternative_cost(
            s,
            keyword,
            &mut ability,
            player,
            payment,
        )?,
        None => false,
    };
    if payment.alternative.is_some() && !alternative_used {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-ability-no-alternative-cost"),
        });
    }
    // Rule 118.8: "[cost] or pay [mana]" (Equip—Pay {3} or discard a card).
    add_or_pay_mana(s, player, source, &mut ability, payment);
    let pay_kind = AbilityPayKind::of(keyword.as_ref(), &ability);
    reduce_activation_cost(
        s,
        &mut ability,
        keyword.as_ref(),
        player,
        source,
        &targets,
        x,
    );
    let mut combination = mana_combination(payment, source, index);
    // Rule 605.3b: only a mana ability's choices are made as it's
    // activated; an ability that uses the stack makes them as it resolves
    // (608.2d).
    let mana_choice = match ability.mana_ability {
        true => mana_chosen(s, payment, player, source, index, mana_choice)?,
        false => mana_choice,
    };
    if ability.mana_ability {
        combination = check_mana_choice(
            s,
            &ability,
            mana_choice,
            combination,
            source,
            player,
            x,
            payment,
        )?;
    }
    // Rules 602.1e / 701.67b: permanents tapped in place of some of the
    // mana.
    let tap_to_pay::AbilityCosts {
        costs: mut ability_costs,
        payment,
        tap,
        waterbends,
    } = tap_to_pay::reduce_ability_costs(s, player, source, &ability.costs, payment, x)?;
    // Rules 601.2h / 607.2d: "spend only mana of the chosen color to
    // activate this ability".
    if ability.only_chosen_color {
        let color = s.object(source).and_then(|o| o.chosen_color);
        for cost in &mut ability_costs {
            if let Cost::Mana(mana) = cost {
                *mana =
                    mana.paid_only_with(color, x)
                        .ok_or_else(|| InvalidAction::CannotPayCost {
                            reason: crate::i18n::msg!("errors-only-chosen-color"),
                        })?;
            }
        }
    }
    // Rule 602.2b: an amount in a cost is determined with the chosen
    // targets and X, and locked in (601.2f).
    {
        let mut ctx = ResolutionContext::new(player, source);
        ctx.targets = targets.iter().map(|t| Some(*t)).collect();
        ctx.x = x;
        crate::engine::costs::lock_amounts(s, &mut ability_costs, &ctx);
    }
    let payment = &payment;
    let cost_for = if ability.mana_ability {
        CostFor::ManaAbility
    } else {
        CostFor::SpellOrAbility
    };
    // Rules 602.2b / 601.2g-h / 121.8: as for a spell, the costs other than
    // mana are checked before mana abilities are activated (what those
    // abilities spend can only make them harder to pay; they're checked
    // again below, as they're about to be paid).
    let non_mana: Vec<Cost> = ability_costs
        .iter()
        .filter(|c| !matches!(c, Cost::Mana(_)))
        .cloned()
        .collect();
    let payer = CostPayer {
        player,
        source,
        payment,
        x,
        kind: pay_kind,
        paying: cost_for,
        life_beside: 0,
        targets: &targets,
    };
    payer.check(s, &non_mana)?;
    if through == ActivationThrough::CostsBeforeMana {
        return Ok(());
    }
    // Rule 702.167a: what moves while a craft ability's costs are paid
    // (mana abilities activated for it included, 601.2g) moves "while
    // [its controller is] activating a craft ability".
    let crafting = crate::mechanics::craft::is_craft(keyword.as_ref());
    if crafting {
        s.crafting = Some(player);
    }
    // Rule 700.17: choosing its mode (602.2b) is facing a dilemma, before its
    // costs are paid.
    if dilemma {
        crate::mechanics::dilemma::face(s, player, source);
    }
    // Rule 602.2a: an ability that isn't a mana ability is on the stack as
    // its costs are paid.
    activate_mana_sources_paying(s, player, payment, ability.exhaust, !ability.mana_ability)?;
    // Rules 601.2g-h / 602.2b: a permanent tapped by a mana ability while
    // paying can't then be tapped in place of mana (602.1e, 701.67a).
    if let Some(id) = tap
        .iter()
        .find(|id| !tap_to_pay::can_tap(s, player, **id, tap_to_pay::Tappable::ArtifactOrCreature))
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-cant-tap-to-pay", object = id.to_string()),
        });
    }
    // Rules 400.7 / 400.7j: a source that paid for one of those mana
    // abilities is a new object to this one, which finds only what its own
    // cost moves.
    let left = s.object(source).is_none();
    history::new_group(s);
    for c in tap {
        status::tap(s, c);
    }
    let pool_before = s.player(player).mana_pool.clone();
    let cycling = crate::mechanics::cycling::is_cycling(s.ability_list(source).get(index));
    // Rule 702.29a: the card discarded to pay this cost is being cycled.
    if cycling && let Some(o) = s.object_mut(source) {
        o.being_cycled = true;
    }
    // Rules 602.2b / 603.2c: paying the costs is its own event.
    history::new_group(s);
    let before_costs = s.history.this_turn.len();
    let since = before_costs;
    let sacrifice_bans = sacrifice_bans(s, cost_for);
    let sacrificed_for_cost = payer.pay(s, &ability_costs)?;
    let x = crate::mechanics::dice::result_paid(s, &ability_costs, since).unwrap_or(x);
    check_sacrifice_ban(s, player, since, &sacrifice_bans)?;
    // Rules 701.21a / 119.4: the permanents sacrificed and the life paid.
    let mut taken = PaidToActivate {
        mana: 0,
        sacrificed: 0,
        life: 0,
        mana_sources: vec![],
    };
    for event in s.history.this_turn.since(since).iter() {
        match event {
            crate::event::GameEvent::ZoneChange {
                sacrificed: true, ..
            } => taken.sacrificed += 1,
            crate::event::GameEvent::LifeLost {
                player: by,
                amount,
                paid: true,
                ..
            } if *by == player => taken.life += (*amount).max(0) as u32,
            _ => {}
        }
    }
    if crafting {
        s.crafting = None;
    }
    // Rule 701.67c: paying a waterbend cost is waterbending.
    if waterbends {
        crate::mechanics::waterbend::waterbent(s, player);
    }
    // Rule 702.29c: discarding it to pay a cycling cost is cycling it.
    if cycling
        && let Some(card) = s
            .objects
            .values()
            .find(|o| o.came_from(source))
            .map(|o| o.id)
    {
        // Rule 702.29a: remembered for the rest of the game.
        let name = s
            .object(card)
            .map(|o| o.card.name.clone())
            .unwrap_or_default();
        s.player_mut(player).cycled_this_game.push(name);
        triggers::fire(s, crate::event::GameEvent::Cycled { player, card, x });
    }
    // Rule 607.2e: what was spent, for "note the type of mana spent".
    let mut mana_spent = vec![];
    for kind in ManaType::ALL {
        let spent = pool_before
            .get(kind)
            .saturating_sub(s.player(player).mana_pool.get(kind));
        mana_spent.extend(std::iter::repeat_n(kind, spent as usize));
    }
    // Rules 602.2b / 106.3: where it came from: the units that left the
    // pool, their sources judged now (a Treasure sacrificed for its mana as
    // it last existed).
    let mut left_in_pool: Vec<&ManaUnit> = s.player(player).mana_pool.units.iter().collect();
    let spent_units: Vec<ManaUnit> = pool_before
        .units
        .iter()
        .filter(|u| match left_in_pool.iter().position(|l| l == u) {
            Some(i) => {
                left_in_pool.remove(i);
                false
            }
            None => true,
        })
        .cloned()
        .collect();
    let mana_spent_sources = mana_spent_from(s, &spent_units);
    let snow = spent_units.iter().filter(|u| u.snow);
    let mana_spent_snow: Vec<ManaType> = snow.map(|u| u.kind).collect();
    taken.mana_sources = mana_spent_sources.clone();
    taken.mana = mana_spent.len() as u32;
    record_activation(s, &ability, source, &identity);
    if !while_paying {
        s.log(msg!(
            "log-activates",
            player = s.player_arg(player),
            index = index,
            source = crate::mechanics::face_down::name_arg(&source_name)
        ));
    }

    // Rules 602.2a / 707.10: the ability as an object on the stack, controlled
    // by the player who activated it, with the choices made for it.
    let targets_chosen = targets.clone();
    let paid = sacrificed_for_cost.clone();
    let entry = |s: &GameState, ability: ActivatedAbility, id: ObjectId| StackEntry {
        source_transformations: s.object(source).map(|o| o.transformations),
        source_found: match left {
            true => Some(source),
            false => s.current_id(source),
        },
        granted_by: ability.granted_by,
        controller: player,
        source: StackSource::Ability {
            source,
            source_name,
            effect: Box::new(ability.effect),
        },
        target_specs: ability.targets,
        targets,
        extra_targets: vec![],
        roles: Default::default(),
        x,
        kicked: u32::from(kicked),
        mode: None,
        modes: vec![],
        event_amount: 0,
        event_excess: 0,
        event_mana: vec![],
        votes: vec![],
        event_counters: vec![],
        flashback: false,
        sacrificed_for_cost,
        ability_index: Some(index),
        ability_identity: Some(identity.clone()),
        text: ability.text,
        created_by: None,
        trigger_batch: None,
        ability_id: Some(id),
        triggered: false,
        loyalty: loyalty_change.is_some(),
        mana_spent,
        mana_spent_snow,
        mana_spent_sources,
        cant_be_copied: ability.cant_be_copied,
        backup: false,
        durations_begun: Vec::new(),
        triggering_targets: None,
    };
    let activated = |ability: &ActivatedAbility, id: Option<ObjectId>| {
        activation_event(
            player,
            source,
            ability,
            keyword.as_ref(),
            (index, identity.clone()),
            // Rule 606.4: the loyalty counters removed to pay for it.
            loyalty_change.map_or(0, |c| (-c).max(0) as u32),
            pay_kind,
            id,
            from,
            taken.clone(),
        )
    };
    let mut event = None;
    if ability.mana_ability {
        // Rule 707.10: a mana ability is never on the stack, but copying it
        // puts a copy there: what it would have been is kept, as for an
        // ability that has left the stack. Only for one with {X} in its
        // cost: whatever else copies an ability leaves mana abilities out.
        let id = pay_kind.contains_x.then(|| {
            let id = s.new_stack_ability_id();
            let entry = entry(s, ability.clone(), id);
            s.left_stack.push(entry);
            id
        });
        // Rules 605.3 / 605.3b-c / 405.6c: activated like any ability (602.2),
        // but mana abilities resolve immediately, without the stack.
        triggers::fire(s, activated(&ability, id));
        let own_choice = own_mana_choice(s, player, payment, source, index, &ability)?;
        let triggered = triggered_mana_choices(payment, source);
        let chosen_player = mana_ability_player(s, payment, source, index)?;
        let chosen_objects = mana_ability_choice(s, payment, player, source, index, &ability)?;
        resolve_mana_ability(
            s,
            player,
            source,
            index,
            &ability,
            mana_choice,
            combination,
            x,
            chosen_player,
            chosen_objects,
            own_choice,
            triggered,
            paid,
        );
    } else {
        let ability_id = s.new_stack_ability_id();
        event = Some(activated(&ability, Some(ability_id)));
        let entry = entry(s, ability, ability_id);
        s.stack.push(entry);
        // Rules 701.20a / 702.49b: a card revealed for its cost stays
        // revealed until the ability leaves the stack.
        crate::visibility::became_spell(s, source, ability_id);
        // Rule 702.21a: the ability becoming an object that targets them.
        // Rules 602.2b / 601.2c: they were chosen before its costs were paid.
        let left = history::departed_since(s, before_costs);
        triggers::fire_became_targets(s, &targets_chosen, ability_id, player, true, &left);
        triggers::fire_targets_chosen(s, &targets_chosen, ability_id, player, None, &left);
        triggers::fire_put_on_stack(s, ability_id);
        // Rule 700.13: activating an ability that targets an opponent or
        // what they control is a crime.
        crate::mechanics::crime::commit(s, player, ability_id, &targets_chosen);
        // Rule 106.6: "when you spend this mana to activate an ability".
        for unit in &spent_units {
            if let Some(ManaRider::WhenSpent {
                on_ability: Some(effect),
                ..
            }) = &unit.rider
            {
                mana_rider_triggers(s, player, unit, ability_id, (**effect).clone());
            }
        }
    }
    // Rules 602.2b / 601.2i: abilities that trigger when an ability is
    // activated trigger once it's activated (a mana ability's, above, as
    // it's activated).
    if let Some(event) = event {
        triggers::fire(s, event);
    }
    Ok(())
}
