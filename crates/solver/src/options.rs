//! The sensible legal actions of the player the game waits for: a list of
//! bounded length, for players that pick from one.
//!
//! It isn't every legal action (`crate::moves` lists those, for
//! puzzles): mana is paid in one way, never with life, X is as large
//! as can be paid, equal cards in a zone are listed once, mana abilities
//! aren't listed on their own, and where the choices multiply (attacks,
//! blocks, targets, sets of cards) the list is cut to representative ones.
//! A player that wants another action builds it itself.
//!
//! It works from a view as well as from the whole state, and lists the same
//! for both: nothing the player can't see is in it.

use crate::costs;
use crate::first_targets;
use crate::gaps::{Gaps, subsets_capped};
use crate::payments::payment_mut;
use mtg_engine_core::action::{
    AdditionalCost, AlternativeCost, AttackDeclaration, BlockDeclaration, CastSpellBuilder,
    DamageAssignment, ManaSource, Payment,
};
use mtg_engine_core::card::{SplitHalf, Supertype};
use mtg_engine_core::card_table::Registry;
use mtg_engine_core::mana::{ManaType, ManaUnit};
use mtg_engine_core::object::AttackTarget;
use mtg_engine_core::queries::{
    self, AbilityKind, Asked, CastInfo, CostChoice, DivisionAnswer, TargetQuery,
};
use mtg_engine_core::target::Target;
use mtg_engine_core::{
    ApplyFlags, GameAction, GameState, InvalidAction, ObjectId, OracleId, PlayerId,
    apply_with_cards,
};
use std::collections::{BTreeMap, BTreeSet};

/// At most this many ways to cast one card or activate one ability.
const MAX_WAYS: usize = 48;

/// At most this many answers to one decision, attacks and blocks included.
const MAX_ANSWERS: usize = 96;

/// The largest X tried.
const MAX_X: u32 = 20;

/// `apply` with no conveniences, taking card definitions the game turns out
/// to need from the registry.
pub fn play(state: &GameState, action: GameAction) -> Option<GameState> {
    apply_with_cards(state, action, &ApplyFlags::NONE, &Registry).ok()
}

/// What the player the game waits for can do: never empty while a game is
/// on (it can always pass or answer), and every action is legal.
pub fn options(state: &GameState) -> Vec<GameAction> {
    let Some(acting) = queries::acting(state) else {
        return vec![];
    };
    let me = acting.player;
    state.with_layers(|| {
        if state.pending.is_some() {
            answers(state, me)
        } else {
            let mut out = vec![GameAction::pass(me)];
            lands(state, me, &mut out);
            let mana = Mana::of(state, me);
            casts(state, me, &mana, &mut out);
            activations(state, me, &mana, &mut out);
            out
        }
    })
}

// ----- with priority ----------------------------------------------------------

/// The mana the player could make, to find what pays for an action.
///
/// `queries::auto_payment` tries one set of sources after another with
/// `apply`, which takes seconds when none pays. Here `apply` is given all
/// the mana at once, and what it leaves says which sources weren't needed.
struct Mana {
    /// Every way for the sources to make mana together, but for ways that
    /// make the same: each with the state as if all of them had.
    ways: Vec<(GameState, Vec<ManaSource>)>,
    /// With more than one way: the state with the mana of all ways together.
    /// What this can't pay for, none can.
    all: Option<GameState>,
    /// Some source isn't in `ways`: its mana takes more choices.
    more: bool,
    /// At most this much.
    most: u32,
}

/// At most this many ways to make mana.
const MAX_MANA_WAYS: usize = 128;

impl Mana {
    fn of(s: &GameState, me: PlayerId) -> Mana {
        let mut more = false;
        // By permanent: its abilities, and for each what it may add.
        let mut sources: BTreeMap<ObjectId, Vec<(ManaSource, Vec<ManaUnit>)>> = BTreeMap::new();
        for m in queries::mana_sources(s, me) {
            if m.names_objects() || m.combination > 0 || !m.players.is_empty() {
                more = true;
                continue;
            }
            let choices: Vec<Option<ManaType>> = if m.options.is_empty() || !m.produces.is_empty() {
                vec![None]
            } else {
                m.options.iter().copied().map(Some).collect()
            };
            let each = sources.entry(m.object).or_default();
            for choice in choices {
                let source = ManaSource::new(m.object, m.ability, choice);
                let kinds = choice.map_or(m.produces.clone(), |kind| vec![kind]);
                match made_by(s, me, &source, &kinds) {
                    Some(mana) => each.push((source, mana)),
                    None => more = true,
                }
            }
        }
        let floating = s.player(me).mana_pool.total();
        let most = floating
            + sources
                .values()
                .map(|w| w.iter().map(|(_, m)| m.len() as u32).max().unwrap_or(0))
                .sum::<u32>();
        // One source after another, keeping one of the ways that make the
        // same mana.
        type Made = Vec<(ManaSource, Vec<ManaUnit>)>;
        // By each mana's type, and whether only some things can be paid with it.
        type Kinds = Vec<(ManaType, bool)>;
        let mut ways: BTreeMap<Kinds, Made> = BTreeMap::from([(vec![], vec![])]);
        for choices in sources.values() {
            let mut next: BTreeMap<Kinds, Made> = BTreeMap::new();
            for (mana, made) in &ways {
                for choice in choices {
                    let mut mana = mana.clone();
                    mana.extend(choice.1.iter().map(|u| (u.kind, u.restriction.is_some())));
                    mana.sort();
                    if next.len() < MAX_MANA_WAYS || next.contains_key(&mana) {
                        next.entry(mana)
                            .or_insert_with(|| [made.clone(), vec![choice.clone()]].concat());
                    }
                }
            }
            ways = next;
        }
        let with = |units: &mut dyn Iterator<Item = ManaUnit>| {
            let mut state = s.clone();
            for unit in units {
                state.player_mut(me).mana_pool.add_unit(unit);
            }
            state
        };
        let units = |made: &Made| -> Vec<ManaUnit> {
            made.iter().flat_map(|(_, mana)| mana.clone()).collect()
        };
        let all = (ways.len() > 1).then(|| with(&mut sources.values().flat_map(units)));
        Mana {
            ways: ways
                .values()
                .map(|made| {
                    let sources = made.iter().map(|(source, _)| source.clone()).collect();
                    (with(&mut units(made).into_iter()), sources)
                })
                .collect(),
            all,
            more,
            most,
        }
    }

    /// `action` with mana sources that pay for it, or why there are none.
    fn pay(&self, s: &GameState, action: &GameAction) -> Result<GameAction, InvalidAction> {
        let me = action.player();
        let with_all = |state: &GameState| {
            apply_with_cards(state, action.clone(), &ApplyFlags::NONE, &Registry)
        };
        if let Some(all) = &self.all
            && !self.more
        {
            with_all(all)?;
        }
        let mut why = None;
        for (state, sources) in &self.ways {
            let after = match with_all(state) {
                Ok(after) => after,
                Err(e) => {
                    why = Some(e);
                    continue;
                }
            };
            // The sources with mana left over weren't needed. (One that makes
            // several may be, for the rest: then the payment is refused, and
            // all of those pay.)
            let left = &after.player(me).mana_pool.units;
            let count = |units: &[ManaUnit], id: ObjectId| {
                units.iter().filter(|u| u.source == Some(id)).count()
            };
            let made = &state.player(me).mana_pool.units;
            for partly in [false, true] {
                let needed = sources.iter().filter(|m| {
                    let (left, made) = (count(left, m.source), count(made, m.source));
                    left == 0 || (partly && left < made)
                });
                let mut paid = action.clone();
                let Some(payment) = payment_mut(&mut paid) else {
                    break;
                };
                payment.mana_sources = needed.cloned().collect();
                match apply_with_cards(s, paid.clone(), &ApplyFlags::NONE, &Registry) {
                    Ok(_) => return Ok(paid),
                    Err(e) => why = Some(e),
                }
            }
        }
        if self.more
            && let Ok(paid) = queries::auto_payment(s, action)
        {
            return Ok(paid);
        }
        Err(why.unwrap_or(InvalidAction::NoDecisionPending))
    }
}

/// The mana a source makes, as the engine adds it: of the chosen color, or
/// only for some spells. `kinds` is what it's listed to make, and is taken
/// for it when it can't be activated on its own; None if that says nothing.
fn made_by(
    s: &GameState,
    me: PlayerId,
    source: &ManaSource,
    kinds: &[ManaType],
) -> Option<Vec<ManaUnit>> {
    let id = source.source;
    let from_it = |s: &GameState| -> Vec<ManaUnit> {
        let units = s.player(me).mana_pool.units.iter();
        units.filter(|u| u.source == Some(id)).cloned().collect()
    };
    let basic = s
        .object(id)
        .is_some_and(|o| o.card.supertypes.contains(&Supertype::Basic));
    if !basic && from_it(s).is_empty() {
        let action = GameAction::activate(me, id, source.ability)
            .mana_choice(source.mana_choice)
            .build();
        if let Some(after) = play(s, action).filter(|after| after.pending.is_none()) {
            return Some(from_it(&after));
        }
    }
    let plain = |kind: &ManaType| ManaUnit {
        source: Some(id),
        ..ManaUnit::plain(*kind)
    };
    (!kinds.is_empty()).then(|| kinds.iter().map(plain).collect())
}

/// `action` with each of `targets`, mana found for it, if it's legal: the
/// first one's payment serves the others if it can.
fn push_aimed(
    s: &GameState,
    mana: &Mana,
    targets: Vec<Vec<Target>>,
    action: impl Fn(Vec<Target>, Payment) -> GameAction,
    payment: &Payment,
    room: usize,
    out: &mut Vec<GameAction>,
) {
    let mut found: Option<Payment> = None;
    for targets in targets.into_iter().take(room) {
        if let Some(paid) = &found {
            let again = action(targets.clone(), paid.clone());
            if play(s, again.clone()).is_some() {
                out.push(again);
                continue;
            }
        }
        // It may cost less aimed at something else.
        if let Ok(mut paid) = mana.pay(s, &action(targets, payment.clone())) {
            found = payment_mut(&mut paid).cloned();
            out.push(paid);
        }
    }
}

/// Spells, from every zone.
fn casts(s: &GameState, me: PlayerId, mana: &Mana, out: &mut Vec<GameAction>) {
    let player = s.player(me);
    let elsewhere = s
        .players
        .iter()
        .flat_map(|p| p.graveyard.iter().chain(p.library.first()))
        .chain(&s.exile)
        .chain(&s.command);
    // Equal cards in one zone are cast alike, if they can be: elsewhere than
    // in hand, an effect may allow only one of them.
    let mut seen: BTreeSet<(OracleId, String)> = BTreeSet::new();
    for &id in player.hand.iter().chain(elsewhere) {
        let Some(o) = s.object(id).filter(|o| !o.card.unknown) else {
            continue;
        };
        let card = o.card.oracle_id.clone();
        let card = card.map(|card| (card, format!("{:?}", o.zone)));
        if card.as_ref().is_some_and(|card| seen.contains(card)) {
            continue;
        }
        let before = out.len();
        casts_of(s, me, mana, id, false, out);
        if o.card.is_modal_double_faced() {
            casts_of(s, me, mana, id, true, out);
        }
        if player.hand.contains(&id) || out.len() > before {
            seen.extend(card);
        }
    }
}

/// How a card is cast: as itself, or as a part of it.
#[derive(Clone, Copy)]
enum Way {
    Whole,
    Adventure,
    Half(SplitHalf),
    Prototyped,
}

/// The ways to cast one card: its modes, targets, kicker and other optional
/// costs, and what its costs name.
fn casts_of(
    s: &GameState,
    me: PlayerId,
    mana: &Mana,
    object: ObjectId,
    back_face: bool,
    out: &mut Vec<GameAction>,
) {
    // Whether it can be cast from there now, whatever is chosen for it.
    let refused = |alternative: Option<AlternativeCost>, way: Way| {
        let action = cast(me, object, back_face, way)
            .payment(Payment {
                alternative,
                ..Payment::default()
            })
            .build();
        matches!(
            apply_with_cards(s, action, &ApplyFlags::NONE, &Registry),
            Err(InvalidAction::WrongZone { .. }
                | InvalidAction::CannotCastLand { .. }
                | InvalidAction::NotController { .. }
                | InvalidAction::NoSuchObject(_)
                | InvalidAction::SorceryTiming)
        )
    };
    let Ok(whole) = queries::cast_info(s, object, back_face) else {
        return;
    };
    let mut ways: Vec<(CastInfo, Way)> = vec![];
    for h in &whole.halves {
        ways.push(((*h.info).clone(), Way::Half(h.half)));
    }
    if let Some(a) = &whole.adventure {
        ways.push(((*a.info).clone(), Way::Adventure));
    }
    if let Some(p) = &whole.prototype {
        ways.push(((*p.info).clone(), Way::Prototyped));
    }
    if whole.halves.is_empty() {
        ways.insert(0, (whole, Way::Whole));
    }
    let start = out.len();
    for (info, way) in ways {
        let mut alternatives = vec![(None, None, vec![])];
        if info.flashback.is_some() {
            alternatives.push((Some(AlternativeCost::Flashback), None, vec![]));
        }
        if info.alternative.is_some() {
            alternatives.push((Some(AlternativeCost::Printed), None, vec![]));
        }
        for k in &info.keyword_costs {
            alternatives.push((Some(k.alternative), k.instance, k.costs.clone()));
        }
        if info.plotted || !s.play_permissions.is_empty() {
            alternatives.push((Some(AlternativeCost::WithoutPayingManaCost), None, vec![]));
        }
        for (alternative, instance, asked) in alternatives {
            if info.flash_surcharge.is_none() && refused(alternative, way) {
                continue;
            }
            let required: Vec<&CostChoice> = info.costs.iter().chain(&asked).collect();
            for (extra, paid) in optional_costs(&info) {
                for (mode, modes) in modes(&info) {
                    for x in xs(info.has_x, mana.most) {
                        let before = out.len();
                        let query = TargetQuery::spell(object)
                            .mode(mode)
                            .modes(modes.clone())
                            .kicked(paid == Paid::Kicker)
                            .gift(paid == Paid::Gift)
                            .optional_cost(paid == Paid::Optional)
                            .back_face(back_face)
                            .adventure(matches!(way, Way::Adventure))
                            .half(match way {
                                Way::Half(h) => Some(h),
                                _ => None,
                            })
                            .overloaded(alternative == Some(AlternativeCost::Overload))
                            .cleaved(alternative == Some(AlternativeCost::Cleave))
                            .bestowed(alternative == Some(AlternativeCost::Bestow))
                            .transformed(alternative == Some(AlternativeCost::Disturb));
                        let targets = target_choices(s, me, &query, info.has_x.then_some(x));
                        for named in named_costs(&required, x) {
                            push_aimed(
                                s,
                                mana,
                                targets.clone(),
                                |targets, payment| {
                                    cast(me, object, back_face, way)
                                        .mode(mode)
                                        .modes(modes.clone())
                                        .x(x)
                                        .targets(targets)
                                        .payment(payment)
                                        .build()
                                },
                                &Payment {
                                    additional: [extra.clone(), named].concat(),
                                    alternative,
                                    alternative_instance: instance,
                                    ..Payment::default()
                                },
                                (start + MAX_WAYS).saturating_sub(out.len()),
                                out,
                            );
                        }
                        // The largest X that can be paid is enough.
                        if info.has_x && out.len() > before {
                            break;
                        }
                    }
                }
            }
        }
    }
}

fn cast(me: PlayerId, object: ObjectId, back_face: bool, way: Way) -> CastSpellBuilder {
    let b = GameAction::cast(me, object).back_face(back_face);
    match way {
        Way::Whole => b,
        Way::Adventure => b.adventure(true),
        Way::Half(h) => b.half(h),
        Way::Prototyped => b.prototyped(),
    }
}

/// Which optional cost is paid: targets may depend on it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Paid {
    Nothing,
    Kicker,
    Gift,
    Optional,
}

/// Paying none of a spell's optional additional costs, or any one of them.
fn optional_costs(info: &CastInfo) -> Vec<(Vec<AdditionalCost>, Paid)> {
    let mut out = vec![(vec![], Paid::Nothing)];
    for (i, _) in info.kickers.iter().enumerate() {
        let entry = if info.kickers.len() == 1 {
            AdditionalCost::Kicker { times: 1 }
        } else {
            AdditionalCost::KickerAt(i)
        };
        let asked: Vec<&CostChoice> = info.kicker_costs.get(i).into_iter().flatten().collect();
        for named in named_costs(&asked, 0) {
            out.push(([vec![entry.clone()], named].concat(), Paid::Kicker));
        }
    }
    if let Some(cost) = &info.optional_cost {
        let asked: Vec<&CostChoice> = cost.costs.iter().collect();
        for named in named_costs(&asked, 0) {
            out.push((
                [vec![AdditionalCost::OptionalCost], named].concat(),
                Paid::Optional,
            ));
        }
    }
    if info.gift.is_some() {
        out.extend((0..2).map(|p| (vec![AdditionalCost::Gift(PlayerId(p))], Paid::Gift)));
    }
    for i in 0..info.offspring.len() {
        out.push((vec![AdditionalCost::Offspring(i)], Paid::Nothing));
    }
    if info.life_or_pay.is_some() {
        out.push((vec![AdditionalCost::PayLife], Paid::Nothing));
    }
    if info.flash_surcharge.is_some() {
        out.push((vec![AdditionalCost::FlashSurcharge], Paid::Nothing));
    }
    out
}

/// The choices of modes: `(mode, modes)` as a cast names them.
fn modes(info: &CastInfo) -> Vec<(Option<usize>, Vec<usize>)> {
    if info.modes == 0 {
        return vec![(None, vec![])];
    }
    let most = info.choose.max(1) as usize;
    let least = info.choose_min.unwrap_or(info.choose).max(1) as usize;
    let mut out = vec![];
    if least == 1 && most == 1 {
        return (0..info.modes).map(|m| (Some(m), vec![])).collect();
    }
    for set in subsets_capped(info.modes, least, most, MAX_WAYS) {
        out.push((None, set));
    }
    out
}

/// The values of X tried, the largest first.
fn xs(has_x: bool, mana: u32) -> Vec<u32> {
    if has_x {
        (0..=mana.min(MAX_X)).rev().collect()
    } else {
        vec![0]
    }
}

/// What the payment names for these costs, in up to `MAX_WAYS` ways.
fn named_costs(asked: &[&CostChoice], x: u32) -> Vec<Vec<AdditionalCost>> {
    let mut out: Vec<Vec<AdditionalCost>> = vec![vec![]];
    for cost in asked {
        let each = costs::answers(cost, x, &mut Gaps::default());
        out = out
            .iter()
            .flat_map(|before| {
                each.iter()
                    .map(|one| [before.clone(), one.clone()].concat())
            })
            .take(MAX_WAYS)
            .collect();
    }
    out
}

fn target_choices(
    s: &GameState,
    me: PlayerId,
    query: &TargetQuery,
    x: Option<u32>,
) -> Vec<Vec<Target>> {
    first_targets::first_target_vectors(s, me, query, x, MAX_WAYS)
        .map_or(vec![], |(first, _)| first)
}

/// Land plays: equal cards in one zone are played alike.
fn lands(s: &GameState, me: PlayerId, out: &mut Vec<GameAction>) {
    let mut seen: BTreeSet<(Option<OracleId>, String, bool)> = BTreeSet::new();
    for land in queries::playable_lands(s, me).cards {
        let card = s.object(land.object).and_then(|o| o.card.oracle_id.clone());
        if seen.insert((card, format!("{:?}", land.zone), land.back_face)) {
            out.push(land.action);
        }
    }
}

/// Abilities that aren't mana abilities, and the special actions.
fn activations(s: &GameState, me: PlayerId, mana: &Mana, out: &mut Vec<GameAction>) {
    let player = s.player(me);
    let sources = s
        .permanents()
        .map(|o| o.id)
        .chain(player.hand.iter().copied())
        .chain(player.graveyard.iter().copied());
    // Equal cards in hand or a graveyard are used alike.
    let mut seen: BTreeSet<(OracleId, usize)> = BTreeSet::new();
    for id in sources {
        for info in queries::abilities(s, id, None) {
            if info.kind != AbilityKind::Activated || info.mana_ability {
                continue;
            }
            if (info.from_hand || info.from_graveyard)
                && let Some(card) = s.object(id).and_then(|o| o.card.oracle_id.clone())
                && !seen.insert((card, info.index))
            {
                continue;
            }
            let modes: Vec<Option<usize>> = if info.modes.is_empty() {
                vec![None]
            } else {
                (0..info.modes.len()).map(Some).collect()
            };
            let start = out.len();
            for mode in modes {
                for x in xs(info.has_x, mana.most) {
                    let before = out.len();
                    let announced = info.has_x.then_some(x);
                    let with_x;
                    let asked = if info.has_x {
                        with_x = queries::abilities(s, id, announced);
                        match with_x.iter().find(|a| a.index == info.index) {
                            Some(asked) => asked,
                            None => continue,
                        }
                    } else {
                        &info
                    };
                    let query = TargetQuery::ability(id, info.index).mode(mode);
                    let targets = target_choices(s, me, &query, announced);
                    for named in named_costs(&asked.costs.iter().collect::<Vec<_>>(), x) {
                        push_aimed(
                            s,
                            mana,
                            targets.clone(),
                            |targets, payment| {
                                let b = GameAction::activate(me, id, info.index)
                                    .targets(targets)
                                    .x(x)
                                    .payment(payment);
                                match mode {
                                    Some(m) => b.mode(m).build(),
                                    None => b.build(),
                                }
                            },
                            &Payment {
                                additional: named,
                                ..Payment::default()
                            },
                            (start + MAX_WAYS).saturating_sub(out.len()),
                            out,
                        );
                    }
                    if info.has_x && out.len() > before {
                        break;
                    }
                }
            }
        }
    }
    for o in queries::face_up_options(s, me) {
        let payment = Payment {
            alternative: o.alternative,
            ..Payment::default()
        };
        let action = GameAction::turn_face_up(me, o.permanent).payment(payment);
        out.extend(mana.pay(s, &action.build()));
    }
    for o in queries::unlock_options(s, me) {
        let action = GameAction::unlock(me, o.permanent, o.door, Payment::default());
        out.extend(mana.pay(s, &action));
    }
    for o in queries::special_actions(s, me) {
        let action = GameAction::TakeSpecialAction {
            player: me,
            index: o.index,
            payment: Payment::default(),
        };
        out.extend(mana.pay(s, &action));
    }
}

// ----- decisions --------------------------------------------------------------

/// The answers to the pending decision, each accepted by `apply`.
fn answers(s: &GameState, me: PlayerId) -> Vec<GameAction> {
    let Some(asked) = queries::asked(s) else {
        return vec![];
    };
    let mut listed = proposals(s, me, &asked);
    listed.retain(|a| asked.settles(a) && asked.allows(a) || play(s, a.clone()).is_some());
    listed.truncate(MAX_ANSWERS);
    listed
}

fn proposals(s: &GameState, me: PlayerId, asked: &Asked) -> Vec<GameAction> {
    let option = |i: usize| GameAction::ChooseOption {
        player: me,
        option: i,
    };
    let objects = |o: Vec<ObjectId>| GameAction::ChooseObjects {
        player: me,
        objects: o,
    };
    let aimed = |t: Vec<Target>| GameAction::ChooseTargets {
        player: me,
        targets: t,
    };
    // The same from the whole state as from a view.
    let in_sight = || {
        let objects = s.objects.values();
        objects.filter(|o| !o.card.unknown && s.knows(o.id, me))
    };
    let named = |name: &String| GameAction::ChooseName {
        player: me,
        name: name.clone(),
    };
    match asked {
        Asked::Mulligan { may_mulligan, .. } => {
            let mut v = vec![GameAction::KeepHand { player: me }];
            if *may_mulligan {
                v.push(GameAction::Mulligan { player: me });
            }
            v
        }
        Asked::Attackers => attacks(s, me),
        Asked::Blockers {
            defending,
            proposed,
        } => blocks(s, me, *defending, proposed),
        Asked::Objects {
            from,
            min,
            max,
            or_none,
            limits,
            ..
        } => {
            let mut v: Vec<GameAction> = sets(from, *min, *max).into_iter().map(objects).collect();
            if *or_none && *min > 0 {
                v.push(objects(vec![]));
            }
            // What must be named together can leave nothing among the sets
            // listed: each object that may be, added one by one.
            if !limits.is_empty() {
                let mut most: Vec<ObjectId> = vec![];
                for id in from {
                    let more = [most.clone(), vec![*id]].concat();
                    if play(s, objects(more.clone())).is_some() {
                        most = more;
                    }
                }
                v.insert(0, objects(most));
            }
            v
        }
        Asked::Option { options, .. } => options.iter().map(|i| option(*i)).collect(),
        Asked::Several { labels } => (1..1usize << labels.len().min(6)).map(option).collect(),
        Asked::Name { names, .. } => {
            let mut v: Vec<&String> = names.iter().collect();
            if v.len() > MAX_ANSWERS {
                // Creature types: those of the cards in sight.
                let seen: BTreeSet<String> = in_sight()
                    .flat_map(|o| o.card.subtypes.iter().map(|t| t.to_string()))
                    .collect();
                let first = v[0];
                v.retain(|n| seen.contains(*n));
                v.push(first);
            }
            v.into_iter().map(named).collect()
        }
        Asked::CardName { .. } => {
            let names: BTreeSet<&String> = in_sight().map(|o| &o.card.name).collect();
            names.into_iter().map(named).collect()
        }
        Asked::Number {
            min, max, or_zero, ..
        } => {
            let max = max.unwrap_or(min + MAX_X);
            let zero = (*or_zero && *min > 0).then_some(0);
            zero.into_iter()
                .chain((*min..=max).rev().take(MAX_ANSWERS))
                .map(|n| option(n as usize))
                .collect()
        }
        Asked::Division {
            among,
            amount,
            answer,
        } => divisions(among, *amount)
            .into_iter()
            .map(|named| match answer {
                DivisionAnswer::Targets => aimed(named),
                DivisionAnswer::Objects => objects(
                    named
                        .into_iter()
                        .filter_map(|t| match t {
                            Target::Object(id) => Some(id),
                            _ => None,
                        })
                        .collect(),
                ),
            })
            .collect(),
        Asked::CombatDamage {
            amount,
            among,
            trample_to,
            as_though_unblocked,
            ..
        } => combat_damage(me, *amount, among, *trample_to, *as_though_unblocked),
        Asked::Targets { keep, .. } => {
            let mut v: Vec<GameAction> = target_choices(s, me, &TargetQuery::pending(), None)
                .into_iter()
                .map(aimed)
                .collect();
            v.extend(keep.clone().map(aimed));
            v
        }
        Asked::AnyOf { among } => subsets_capped(among.len(), 0, among.len(), MAX_ANSWERS)
            .into_iter()
            .map(|set| aimed(set.into_iter().map(|i| among[i]).collect()))
            .collect(),
        Asked::Payment { costs, .. } => {
            let mut v = vec![GameAction::PayCost {
                player: me,
                payment: None,
            }];
            let mana = Mana::of(s, me);
            for times in [0, 1] {
                for named in named_costs(&costs.iter().collect::<Vec<_>>(), 0) {
                    let pay = GameAction::PayCost {
                        player: me,
                        payment: Some(Payment {
                            additional: named,
                            times,
                            ..Payment::default()
                        }),
                    };
                    v.extend(mana.pay(s, &pay));
                }
            }
            v
        }
        Asked::Play {
            cards,
            lands,
            may_decline,
            ..
        } => {
            let mut v = vec![];
            if *may_decline {
                v.push(option(0));
            }
            v.extend(lands.iter().map(|l| GameAction::play_land(me, *l).build()));
            let alternative = queries::pending_cast(s).and_then(|p| p.alternative);
            let mana = Mana::of(s, me);
            for card in cards {
                casts_of(s, me, &mana, *card, false, &mut v);
                let found = queries::cast_action(s, *card, false, None).unwrap_or_else(|| {
                    GameAction::cast(me, *card)
                        .payment(Payment {
                            alternative,
                            ..Payment::default()
                        })
                        .build()
                });
                v.push(found);
            }
            v
        }
        Asked::ManaAbility {
            permanents,
            may_stop,
        } => {
            let mut v = vec![];
            for id in permanents {
                for info in queries::abilities(s, *id, None) {
                    if info.mana_ability {
                        v.extend(queries::activation_action(s, me, *id, info.index));
                    }
                }
            }
            if *may_stop {
                v.push(option(0));
            }
            v
        }
    }
}

/// Sets of `min` to `max` of these: all of them if there aren't many, else
/// the first of each size.
fn sets(from: &[ObjectId], min: usize, max: usize) -> Vec<Vec<ObjectId>> {
    let max = max.min(from.len());
    let sizes = min..=max;
    let each = (MAX_ANSWERS / sizes.clone().count().max(1)).max(2);
    sizes
        .flat_map(|k| subsets_capped(from.len(), k, k, each))
        .map(|set| set.into_iter().map(|i| from[i]).collect())
        .collect()
}

/// `amount` divided among some of these: as much as possible to one after
/// another, starting from each, and as evenly as possible.
fn divisions(among: &[(Target, u32)], amount: u32) -> Vec<Vec<Target>> {
    let mut out: Vec<Vec<Target>> = vec![];
    for start in 0..among.len() {
        let mut named = vec![];
        for (target, most) in among.iter().cycle().skip(start).take(among.len()) {
            let left = amount as usize - named.len();
            named.extend(std::iter::repeat_n(*target, left.min(*most as usize)));
        }
        out.push(named);
    }
    let mut given = vec![0u32; among.len()];
    let mut left = amount;
    while left > 0 {
        let before = left;
        for (g, (_, most)) in given.iter_mut().zip(among) {
            if left > 0 && *g < *most {
                *g += 1;
                left -= 1;
            }
        }
        if left == before {
            break;
        }
    }
    out.push(
        among
            .iter()
            .zip(&given)
            .flat_map(|((t, _), n)| std::iter::repeat_n(*t, *n as usize))
            .collect(),
    );
    out.dedup();
    out
}

/// Lethal damage to one creature after another, from each in turn, and what
/// is left to what's attacked (with trample) or to the last creature.
fn combat_damage(
    me: PlayerId,
    amount: u32,
    among: &[(ObjectId, u32)],
    trample_to: Option<Target>,
    as_though_unblocked: Option<Target>,
) -> Vec<GameAction> {
    let assign = |assignment: Vec<DamageAssignment>| GameAction::AssignCombatDamage {
        player: me,
        assignment,
    };
    let mut out = vec![];
    for start in 0..among.len().max(1) {
        let order: Vec<_> = among.iter().cycle().skip(start).take(among.len()).collect();
        let mut left = amount;
        let mut assignment: Vec<DamageAssignment> = vec![];
        for (id, lethal) in order {
            let n = left.min(*lethal);
            left -= n;
            if n > 0 {
                assignment.push(DamageAssignment {
                    target: Target::Object(*id),
                    amount: n,
                });
            }
        }
        if left > 0 {
            match (trample_to, assignment.last_mut()) {
                (Some(target), _) => assignment.push(DamageAssignment {
                    target,
                    amount: left,
                }),
                (None, Some(last)) => last.amount += left,
                (None, None) => {}
            }
        }
        out.push(assign(assignment));
    }
    if let Some(target) = as_though_unblocked {
        out.insert(0, assign(vec![DamageAssignment { target, amount }]));
    }
    // Everything to one creature, for when that matters.
    out.extend(among.iter().map(|(id, _)| {
        assign(vec![DamageAssignment {
            target: Target::Object(*id),
            amount,
        }])
    }));
    out
}

/// The declaration, with what it costs to attack or block that way (rules
/// 508.1h, 509.1d) paid, or `None` if it isn't legal.
fn paid(s: &GameState, declaration: GameAction) -> Option<GameAction> {
    match apply_with_cards(s, declaration.clone(), &ApplyFlags::NONE, &Registry) {
        Ok(_) => Some(declaration),
        Err(InvalidAction::CannotPayCost { .. }) => queries::auto_payment(s, &declaration).ok(),
        Err(_) => None,
    }
}

/// No attack, every set of attackers if there are few, else the strongest
/// one, two, ... of them, each alone and all but each; at the player, and
/// everything at each planeswalker.
fn attacks(s: &GameState, me: PlayerId) -> Vec<GameAction> {
    let mut able: Vec<(ObjectId, Vec<AttackTarget>)> = queries::attack_options(s, me)
        .into_iter()
        .map(|o| (o.attacker, o.targets))
        .collect();
    able.retain(|(_, targets)| !targets.is_empty());
    able.sort_by_key(|(id, _)| std::cmp::Reverse(s.power(*id)));
    let declare = |set: &[usize], at: Option<AttackTarget>| {
        let attackers = set
            .iter()
            .map(|&i| {
                let (attacker, targets) = &able[i];
                AttackDeclaration {
                    attacker: *attacker,
                    target: at.filter(|t| targets.contains(t)).unwrap_or(targets[0]),
                }
            })
            .collect();
        GameAction::declare_attackers(me, attackers).build()
    };
    let n = able.len();
    let mut sets: Vec<Vec<usize>> = vec![vec![]];
    if n <= 6 {
        sets.extend(subsets_capped(n, 1, n, 64));
    } else {
        sets.extend((1..=n).map(|k| (0..k).collect()));
        sets.extend((1..n).map(|i| vec![i]));
        sets.extend((0..n - 1).map(|i| (0..n).filter(|j| *j != i).collect()));
    }
    let mut out: Vec<GameAction> = sets.iter().map(|set| declare(set, None)).collect();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for (_, targets) in &able {
        for t in targets.iter().skip(1) {
            if seen.insert(format!("{t:?}")) {
                out.push(declare(&(0..n).collect::<Vec<_>>(), Some(*t)));
            }
        }
    }
    out.into_iter().filter_map(|a| paid(s, a)).collect()
}

/// No block, each creature blocking each attacker alone, each pair of them
/// on one attacker, and, if there are few, every way for them to block.
fn blocks(
    s: &GameState,
    me: PlayerId,
    defending: PlayerId,
    proposed: &[BlockDeclaration],
) -> Vec<GameAction> {
    let declare = |blocks: Vec<BlockDeclaration>| GameAction::declare_blockers(me, blocks).build();
    let legal = |blocks: &Vec<BlockDeclaration>| paid(s, declare(blocks.clone()));
    if !proposed.is_empty() {
        return [vec![], proposed.to_vec()]
            .iter()
            .filter_map(legal)
            .collect();
    }
    let attackers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.attacking.is_some())
        .map(|o| o.id)
        .collect();
    let blockers: Vec<ObjectId> = s
        .creatures_controlled_by(defending)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| !o.tapped))
        .collect();
    let mut out: Vec<GameAction> = legal(&vec![]).into_iter().collect();
    let mut singles: Vec<BlockDeclaration> = vec![];
    for &blocker in &blockers {
        for &attacker in &attackers {
            let block = BlockDeclaration { blocker, attacker };
            // (An attacker that takes two to block refuses one alone.)
            if let Some(action) = legal(&vec![block.clone()]) {
                out.push(action);
                singles.push(block);
            }
        }
    }
    let pairs: Vec<Vec<BlockDeclaration>> = blockers
        .iter()
        .enumerate()
        .flat_map(|(i, &a)| blockers[i + 1..].iter().map(move |&b| (a, b)))
        .flat_map(|(a, b)| {
            attackers.iter().map(move |&attacker| {
                [a, b]
                    .map(|blocker| BlockDeclaration { blocker, attacker })
                    .to_vec()
            })
        })
        .take(MAX_ANSWERS)
        .collect();
    out.extend(pairs.iter().filter_map(legal));
    // Different blockers on different attackers.
    let mut level: Vec<Vec<BlockDeclaration>> = singles.iter().map(|b| vec![b.clone()]).collect();
    while !level.is_empty() && out.len() < MAX_ANSWERS {
        let mut next = vec![];
        for chosen in &level {
            for more in &singles {
                let last = chosen.last().expect("not empty");
                if more.blocker > last.blocker
                    && !chosen.iter().any(|b| b.attacker == more.attacker)
                {
                    let set = [chosen.clone(), vec![more.clone()]].concat();
                    if out.len() < MAX_ANSWERS
                        && let Some(action) = legal(&set)
                    {
                        out.push(action);
                        next.push(set);
                    }
                }
            }
        }
        level = next;
    }
    // A creature that must block, when nothing above does all it must.
    if out.is_empty() {
        let mut set: Vec<BlockDeclaration> = vec![];
        for b in &singles_or_all(&blockers, &attackers) {
            if set.iter().any(|x| x.blocker == b.blocker) {
                continue;
            }
            set.push(b.clone());
            if let Some(action) = legal(&set) {
                out.push(action);
                break;
            }
        }
    }
    out
}

fn singles_or_all(blockers: &[ObjectId], attackers: &[ObjectId]) -> Vec<BlockDeclaration> {
    attackers
        .iter()
        .flat_map(|&attacker| {
            blockers
                .iter()
                .map(move |&blocker| BlockDeclaration { blocker, attacker })
        })
        .collect()
}
