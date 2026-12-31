//! Playing lands (rule 305), casting spells (rule 601) and activating
//! abilities (rules 602, 605, 606).
//!
//! Rules implemented here:
//! - 305.1-305.3, 505.6b, 116.2a, 117.1c: one land per turn (plus
//!   "additional land" effects, 305.2a), main phase, empty stack, your own
//!   turn, not using the stack.
//! - 601.2 / 601.2a-c, 601.2f-i: the casting process, as one action; 601.2e / 601.6 / 734.1: an
//!   illegal cast is rejected before anything changes; 601.3, 117.1a,
//!   505.6a, 304.1, 307.1, 702.8a: when a spell may be cast; 700.2a: the
//!   mode of a modal spell is chosen as it's cast; 303.4a / 702.5a: an Aura
//!   spell targets what its enchant ability allows.
//! - 118.7 / 118.7a: cost reductions apply to the generic part of the cost
//!   (affinity 702.41a, "costs {1} less"); 118.8: additional costs; 118.9 /
//!   118.9a: an alternative cost (flashback, 702.34a) replaces the mana cost.
//! - 602.1-602.2 (activation: cost, targets, payment), 602.2a (the ability
//!   becomes an object on the stack controlled by the activator), 602.5a
//!   ({T} abilities and summoning sickness), 602.5b ("activate only once
//!   each turn"), 602.5d ("activate only as a sorcery"), 117.1b.
//! - 605.1a (what makes a mana ability), 605.3a-c (activated with priority
//!   or while paying; no stack; resolves at once), 117.1d, 106.12 (tapping
//!   for mana).
//! - 606.1-606.4, 606.6: loyalty abilities: sorcery timing, once per
//!   permanent per turn, the cost is adding or removing loyalty counters.
//! - 702.6a: equip is an activated ability; 702.33a-e: kicker as an
//!   additional cost.

use crate::ability::{
    Ability, ActivatedAbility, Cost, Instead, Keyword, ProposedEvent, StaticAbility,
};
use crate::action::{AdditionalCost, AlternativeCost, Payment};
use crate::card::{CardDefinition, CardType};
use crate::effect::{Effect, Objects};
use crate::engine::ask::{Shown, ask, option_of};
use crate::engine::asker::Asker;
use crate::engine::costs::{
    CostFor, CostPayer, cant_pay_life, check_sacrifice_ban, sacrifice_bans,
};
use crate::engine::resolve::{condition_holds, condition_holds_with, execute};
use crate::engine::{history, status, tap_to_pay, targets, triggers, zones};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaSymbol, ManaType};
use crate::mana::{ManaRider, ManaUnit};
use crate::mechanics::assist::Assisted;
use crate::object::{AbilityIdentity, CounterKind, GameObject, times_listed};
use crate::stack::{StackEntry, StackSource, TargetedBy};
use crate::state::PendingTrigger;
use crate::state::{
    AbilitiesAsCast, ActiveStatics, AllowedCost, Decision, GameState, ResolutionContext, StaticPlay,
};
use crate::target::{ObjectFilter, Target, TargetSpec};
use crate::zone::Zone;

/// Rules 116.2a / 305.1 / 505.6a-b / 117.1a: sorcery-speed timing: the
/// active player, a main phase, an empty stack. Rule 307.5: "only as a
/// sorcery" means just this, whether or not the player could cast a
/// sorcery (304.5: "as an instant" needs only priority, which `apply`
/// already checks).
pub(crate) fn sorcery_timing_ok(s: &GameState, player: PlayerId) -> bool {
    s.turn.active_player == player && s.turn.step.is_main() && s.stack.is_empty()
}

/// Rules 702.61a-b: while a spell with split second is on the stack,
/// players can't cast spells or activate abilities that aren't mana
/// abilities (mana abilities and special actions stay available); 702.61c:
/// more instances change nothing.
fn split_second_check(s: &GameState) -> Result<(), InvalidAction> {
    let locked = s.stack.iter().any(|e| match e.source {
        StackSource::Spell(id) => s.has_keyword(id, crate::ability::Keyword::SplitSecond),
        _ => false,
    });
    if locked {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-split-second"),
        });
    }
    Ok(())
}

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

/// What kind of activated ability a cost is paid for, for mana spendable
/// only on some (rules 106.6, 702.6a, 717.2a).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AbilityPayKind {
    pub equip: bool,
    pub power_up: bool,
    pub level_up: bool,
    /// Rules 106.6 / 107.3: its activation cost contains {X}, even if a
    /// reduction has cut all the mana the X was chosen to be.
    pub contains_x: bool,
    /// Rule 609.4b: any mana may be spent on it as though it were mana of
    /// any color (`ActivatedAbility::any_color_mana`).
    pub any_color: bool,
    /// Rule 609.4b: mana of this color may
    /// (`ActivatedAbility::any_color_from`).
    pub any_color_from: Option<crate::mana::Color>,
}

impl AbilityPayKind {
    /// The kind of `ability`, the activated form of `keyword` if it's one.
    fn of(keyword: Option<&Ability>, ability: &ActivatedAbility) -> AbilityPayKind {
        AbilityPayKind {
            equip: keyword.is_some_and(crate::mechanics::equip::is_equip),
            power_up: ability.power_up,
            level_up: crate::mechanics::class::is_level_up(ability),
            contains_x: ability
                .costs
                .iter()
                .any(|c| matches!(c, Cost::Mana(m) | Cost::Waterbend(m) if m.contains_x())),
            any_color: ability.any_color_mana,
            any_color_from: ability.any_color_from,
        }
    }
}

/// What mana is being spent on, for rule 106.6 restrictions ("spend this
/// mana only to cast an Angel spell") and 609.4b "mana of any type".
#[derive(Copy, Clone, Debug)]
pub(crate) enum PaymentPurpose {
    /// Casting this card (still in the zone it's cast from).
    Spell(ObjectId),
    /// Activating an ability of this source; `kind`: an equip ability
    /// (rule 702.6a) or a Class's level-up ability (717.2a).
    Ability {
        source: ObjectId,
        kind: AbilityPayKind,
    },
    /// A special action's cost (rule 116.2): unlocking a door (116.2m) or
    /// turning a permanent face up (116.2b).
    SpecialAction(crate::mana::SpecialActionKind),
    /// A cumulative upkeep cost, as that ability resolves (rule 702.24a).
    CumulativeUpkeep,
    /// Anything else (a cost paid during resolution, such as ward).
    Other,
}

/// Which units of `player`'s pool may pay for `purpose` (rule 106.6).
pub(crate) fn usable_mana(
    s: &GameState,
    player: PlayerId,
    purpose: PaymentPurpose,
    cost: &ManaCost,
    has_x: bool,
) -> Vec<bool> {
    let units = &s.player(player).mana_pool.units;
    may_pay_for(s, player, purpose, cost, has_x, units)
}

/// [`usable_mana`] for these units, in the pool or not.
fn may_pay_for(
    s: &GameState,
    player: PlayerId,
    purpose: PaymentPurpose,
    cost: &ManaCost,
    has_x: bool,
    units: &[ManaUnit],
) -> Vec<bool> {
    let _layers = s.layer_session();
    let has_x = has_x || matches!(purpose, PaymentPurpose::Ability { kind, .. } if kind.contains_x);
    // Rules 106.6 / 107.4c: "or pay a cost that contains {C}".
    let has_c = cost.has_colorless_symbol();
    units
        .iter()
        .map(|u| match (&u.restriction, purpose) {
            (None, _) => true,
            // Rule 106.6: "only to cast spells", whatever else it allows.
            (Some(r), p) if r.spells_only && !matches!(p, PaymentPurpose::Spell(_)) => false,
            (Some(r), _) if has_c && r.costs_with_colorless_symbol => true,
            // Rules 106.6 / 107.3: "spend this mana only on costs that
            // contain {X}".
            (Some(r), _) if has_x && r.costs_with_x => true,
            // Rules 601.2f-h: the spell is judged as it's being cast, from
            // the zone it's cast from ("spend this mana only to cast a
            // spell from anywhere other than your hand").
            (Some(r), PaymentPurpose::Spell(card)) => r.spells.as_ref().is_some_and(|f| {
                let zone = s.object(card).map(|o| o.zone);
                let chars = s.characteristics_arc(card).map(|mut c| {
                    // Rule 610.5: with the abilities it's given as it's cast.
                    let granted = granted_to_spell(s, &c, card, player);
                    if !granted.is_empty() {
                        std::sync::Arc::make_mut(&mut c).abilities.extend(granted);
                    }
                    c
                });
                zone.zip(chars).is_some_and(|(zone, c)| {
                    targets::matches_as_cast(s, f, &c, player, card, zone, Asker::new(player, u.source))
                })
            }),
            // Rules 106.6 / 109.2: the source is judged in the filter's
            // zone: "abilities of creatures" are those of creatures on the
            // battlefield, "of creature sources" (`FilterZone::Any`) of
            // creature cards anywhere.
            (Some(r), PaymentPurpose::Ability { source, kind }) => {
                r.abilities_of
                    .as_ref()
                    .is_some_and(|f| targets::object_matches(s, f, source, Asker::new(player, u.source)))
                    // Rule 702.6a: "spend this mana only to activate equip
                    // abilities".
                    || (kind.equip && r.equip_abilities)
                    // Rule 702.193a: "... power-up abilities".
                    || (kind.power_up && r.power_up_abilities)
                    // Rule 717.2a: "or to gain a Class level".
                    || (kind.level_up && r.class_levels)
            }
            // Rule 106.6: "spend this mana only to ... unlock a door / turn
            // a permanent face up" (special actions, 116.2b / 116.2m).
            (Some(r), PaymentPurpose::SpecialAction(kind)) => {
                r.other_costs || r.special_actions.iter().any(|k| k.covers(kind))
            }
            (Some(r), PaymentPurpose::CumulativeUpkeep) => r.other_costs || r.cumulative_upkeep,
            (Some(r), PaymentPurpose::Other) => r.other_costs,
        })
        .collect()
}

/// The mana costs `player` may want to pay beside the one paid for now, of
/// the spell `casting` if it's one, each with what for: of the other cards
/// they could cast (from their hand, or elsewhere by a keyword or an effect)
/// and of the abilities they could activate.
fn costs_still_to_pay(
    s: &GameState,
    player: PlayerId,
    casting: Option<ObjectId>,
) -> Vec<(PaymentPurpose, ManaCost)> {
    let _layers = s.layer_session();
    let mut costs: Vec<(PaymentPurpose, ManaCost)> = vec![];
    let mut activated = |o: &GameObject, works: fn(&ActivatedAbility) -> bool| {
        let Some(card) = s.characteristics_arc(o.id) else {
            return;
        };
        for ability in s.ability_list(o.id).iter() {
            let form = crate::mechanics::as_activated(ability, &card);
            // Rule 602.5a: a permanent tapped already can't pay {T}.
            let Some(form) = form
                .filter(|a| works(a) && !(o.tapped && a.costs.contains(&Cost::Tap)))
                .filter(|_| !crate::mechanics::functions_only_from_hand(ability))
            else {
                continue;
            };
            let purpose = PaymentPurpose::Ability {
                source: o.id,
                kind: AbilityPayKind::of(Some(ability), &form),
            };
            costs.extend(form.costs.iter().filter_map(|c| match c {
                Cost::Mana(mana) => Some((purpose, mana.clone())),
                _ => None,
            }));
        }
    };
    let me = s.player(player);
    for o in s.permanents().filter(|o| o.controller == player) {
        activated(o, |a| !a.from_graveyard && !a.from_exile && !a.from_command);
    }
    let elsewhere: Vec<&GameObject> = me
        .graveyard
        .iter()
        .chain(&s.exile)
        .filter(|id| Some(**id) != casting)
        .filter_map(|id| s.object(*id))
        .collect();
    for o in elsewhere.iter().filter(|o| o.owner == player) {
        match o.zone {
            Zone::Graveyard(_) => activated(o, |a| a.from_graveyard),
            _ => activated(o, |a| a.from_exile),
        }
    }
    let of_cards = elsewhere
        .into_iter()
        .filter_map(|o| Some((o.id, cost_to_cast_from_elsewhere(s, player, o)?)));
    let hand = me.hand.iter().filter(|id| Some(**id) != casting);
    let in_hand = hand.filter_map(|id| Some((*id, s.object(*id)?.card.mana_cost.clone()?)));
    costs.extend(
        in_hand
            .chain(of_cards)
            .map(|(card, cost)| (PaymentPurpose::Spell(card), cost)),
    );
    costs
}

/// The mana cost with which `player` could cast this card from its
/// graveyard or exile: a keyword's (flashback), or its own where an effect
/// lets them; `None` if they can't cast it.
fn cost_to_cast_from_elsewhere(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
) -> Option<ManaCost> {
    let by_keyword = [
        AlternativeCost::Flashback,
        AlternativeCost::Harmonize,
        AlternativeCost::Escape,
        AlternativeCost::Disturb,
        AlternativeCost::Mayhem,
        AlternativeCost::Foretell,
        AlternativeCost::Warp,
    ]
    .into_iter()
    .find_map(|alternative| {
        let payment = Payment {
            alternative: Some(alternative),
            ..Payment::default()
        };
        crate::mechanics::cast_permission(s, player, card, &payment).ok()??;
        let abilities = s.ability_list(card.id);
        let cost = crate::mechanics::alternative_cost(
            s,
            player,
            card.id,
            &abilities,
            &card.card,
            alternative,
            None,
        );
        cost.ok().map(|(mana, _)| mana)
    });
    by_keyword.or_else(|| {
        let allowed = !permission_sources(s, player, card.id).is_empty();
        card.card.mana_cost.clone().filter(|_| allowed)
    })
}

/// What a cost the player may still want to pay needs, by which of the mana
/// there is could pay it.
pub(crate) struct StillNeeded {
    /// The permanent or card whose ability it's for.
    pub ability_of: Option<ObjectId>,
    /// For each mana of certain types (or snow mana), what could be it.
    pub typed: Vec<Vec<bool>>,
    /// How much more it takes, and what could be that.
    pub generic: usize,
    pub any: Vec<bool>,
}

/// What each of the other costs `player` may want to pay needs, of `units`.
/// `casting`: the spell paid for now, if it's one.
pub(crate) fn mana_still_needed(
    s: &GameState,
    player: PlayerId,
    casting: Option<ObjectId>,
    units: &[ManaUnit],
) -> Vec<StillNeeded> {
    let _layers = s.layer_session();
    let kinds: Vec<(ManaType, bool)> = units.iter().map(|u| (u.kind, u.snow)).collect();
    let of_cost = |(purpose, cost): (PaymentPurpose, ManaCost)| {
        // Rules 107.4e, 107.4h: any one of these types, or snow mana.
        // (Phyrexian mana may be paid with life, 107.4f, and {2/W} with any.)
        let asks = cost.symbols.iter().filter_map(|symbol| match symbol {
            ManaSymbol::Colored(c) => Some(vec![ManaType::from_color(*c)]),
            ManaSymbol::Colorless => Some(vec![ManaType::Colorless]),
            ManaSymbol::Hybrid(a, b) => {
                Some(vec![ManaType::from_color(*a), ManaType::from_color(*b)])
            }
            ManaSymbol::ColorlessHybrid(c) => {
                Some(vec![ManaType::Colorless, ManaType::from_color(*c)])
            }
            ManaSymbol::Snow => Some(vec![]),
            _ => None,
        });
        let usable = may_pay_for(s, player, purpose, &cost, cost.contains_x(), units);
        let as_though = types_spendable_as(s, player, purpose, &kinds);
        let typed = asks.map(|types| {
            let pays = |i: usize| match types.is_empty() {
                true => units[i].snow,
                false => types.iter().any(|kind| as_though[i][kind.index()]),
            };
            (0..units.len()).map(|i| usable[i] && pays(i)).collect()
        });
        // Rule 106.6: some mana can't pay generic costs.
        let not_generic = |u: &ManaUnit| u.restriction.as_ref().is_some_and(|r| r.not_generic);
        StillNeeded {
            ability_of: match purpose {
                PaymentPurpose::Ability { source, .. } => Some(source),
                _ => None,
            },
            typed: typed.collect(),
            generic: cost.generic() as usize,
            any: usable
                .iter()
                .zip(units)
                .map(|(ok, u)| *ok && !not_generic(u))
                .collect(),
        }
    };
    let costs = costs_still_to_pay(s, player, casting);
    costs.into_iter().map(of_cost).collect()
}

/// What `player` keeps their mana for as they pay `cost` for `purpose`
/// ([`mana_still_needed`]): nothing where the cost takes all of it, or it's
/// all alike.
fn mana_to_keep(
    s: &GameState,
    player: PlayerId,
    cost: &ManaCost,
    x: u32,
    purpose: PaymentPurpose,
) -> Vec<Vec<bool>> {
    let units = &s.player(player).mana_pool.units;
    let pays_alike = |u: &ManaUnit| {
        let first = &units[0];
        u.kind == first.kind
            && u.snow == first.snow
            && u.restriction == first.restriction
            && u.rider == first.rider
    };
    if units.len() <= crate::mana::ManaPool::fewest_to_pay(cost, x) as usize
        || units.iter().all(pays_alike)
    {
        return vec![];
    }
    let casting = match purpose {
        PaymentPurpose::Spell(card) => Some(card),
        _ => None,
    };
    let needed = mana_still_needed(s, player, casting, units);
    needed.into_iter().flat_map(|cost| cost.typed).collect()
}

/// Rule 118.3: pays a mana cost from the pool for `purpose`; returns the
/// units spent. It's paid with mana the player doesn't need for their other
/// cards when possible.
pub(crate) fn pay_from_pool(
    s: &mut GameState,
    player: PlayerId,
    cost: &ManaCost,
    x: u32,
    purpose: PaymentPurpose,
    chosen: Option<&[usize]>,
) -> Result<Vec<ManaUnit>, InvalidAction> {
    pay_from_pool_from(s, player, cost, cost.contains_x(), x, purpose, chosen, None)
        .map(|paid| paid.units)
}

/// [`pay_from_pool`] with only mana from sources matching `only_from`
/// usable (rules 118.9 / 601.2h: "spend only mana produced by Treasures to
/// cast it this way"), each source as it is or as it last existed (a
/// Treasure sacrificed for the mana, 608.2h); mana with no source isn't.
#[allow(clippy::too_many_arguments)]
pub(crate) fn pay_from_pool_from(
    s: &mut GameState,
    player: PlayerId,
    cost: &ManaCost,
    has_x: bool,
    x: u32,
    purpose: PaymentPurpose,
    chosen: Option<&[usize]>,
    only_from: Option<&ObjectFilter>,
) -> Result<crate::mana::ManaPaid, InvalidAction> {
    let mut usable = usable_mana(s, player, purpose, cost, has_x);
    if let Some(filter) = only_from {
        let units = &s.player(player).mana_pool.units;
        for (ok, unit) in usable.iter_mut().zip(units) {
            *ok = *ok
                && unit.source.is_some_and(|src| {
                    targets::matches_now_or_last_known(s, filter, src, Asker::new(player, None))
                });
        }
    }
    let as_though = spendable_as_though(s, player, purpose);
    // Rules 106.4, 601.2g-h: the player chooses which mana in their pool
    // pays the cost. A payment that names the units is followed exactly;
    // for a hybrid symbol, the chosen mana is the half chosen, also for a
    // cost paid while a spell or ability resolves (118.13b).
    if let Some(chosen) = chosen {
        if chosen == WHICH_MANA {
            let mut paid = s.clone();
            let itself =
                pay_from_pool_from(&mut paid, player, cost, has_x, x, purpose, None, only_from);
            note_choice(PoolChoice {
                units: s.player(player).mana_pool.units.clone(),
                cost: cost.clone(),
                pays: Some(PoolPays {
                    x,
                    usable: usable.clone(),
                    as_though: as_though.clone(),
                    leaving: itself
                        .ok()
                        .map(|_| paid.player(player).mana_pool.units.clone()),
                }),
            });
        }
        return s
            .player_mut(player)
            .mana_pool
            .pay_chosen(cost, x, &usable, &as_though, chosen)
            .inspect(|_| note_paid(player, cost, x))
            .map_err(|e| InvalidAction::CannotPayCost {
                reason: e.message(),
            });
    }
    let keep = mana_to_keep(s, player, cost, x, purpose);
    s.player_mut(player)
        .mana_pool
        .pay_keeping(cost, x, &usable, &as_though, &keep)
        .inspect(|_| note_paid(player, cost, x))
        .map_err(|e| {
            note_unpaid(s, player, purpose, cost, has_x, x);
            InvalidAction::CannotPayCost {
                reason: e.message(),
            }
        })
}

thread_local! {
    /// The last cost a pool on this thread couldn't pay, while `with_unpaid`
    /// asks for it.
    static UNPAID: std::cell::RefCell<Option<crate::mana::UnpaidMana>> = const { std::cell::RefCell::new(None) };
    /// The mana it asks about, while it does.
    static ASKS_UNPAID: std::cell::RefCell<Option<Vec<ManaUnit>>> = const { std::cell::RefCell::new(None) };
}

/// Keeps for `with_unpaid` that `player`'s pool can't pay `cost`.
fn note_unpaid(
    s: &GameState,
    player: PlayerId,
    purpose: PaymentPurpose,
    cost: &ManaCost,
    has_x: bool,
    x: u32,
) {
    let Some(asked) = ASKS_UNPAID.with_borrow(Clone::clone) else {
        return;
    };
    // A source given up for its mana may be what restricts how mana is
    // spent: then any mana may turn out to pay for anything.
    let restricted = s.player_has(player, |st| {
        matches!(st, StaticAbility::SpendManaOnlyAsColorless { .. })
    });
    let units: Vec<(ManaType, bool)> = ManaType::ALL
        .into_iter()
        .flat_map(|kind| [(kind, false), (kind, true)])
        .collect();
    let as_though = match restricted {
        true => vec![[true; 6]; units.len()],
        false => types_spendable_as(s, player, purpose, &units),
    };
    let as_though = units.into_iter().zip(as_though).collect();
    let usable = may_pay_for(s, player, purpose, cost, has_x, &asked);
    let unpaid = crate::mana::UnpaidMana::new(cost, x, as_though, usable);
    UNPAID.replace(Some(unpaid));
}

/// `try_it`, and the mana cost it failed to pay from the mana pool, if
/// that's how it failed, with whether each of `mana` may be spent on it.
pub(crate) fn with_unpaid<R>(
    mana: Vec<ManaUnit>,
    try_it: impl FnOnce() -> R,
) -> (R, Option<crate::mana::UnpaidMana>) {
    let asked = ASKS_UNPAID.replace(Some(mana));
    let before = UNPAID.take();
    let tried = try_it();
    ASKS_UNPAID.replace(asked);
    (tried, UNPAID.replace(before))
}

/// `Payment::pool` that names no mana there is: the payment is refused, once
/// the pool it would be paid from is known (`choices_of_mana`).
pub(crate) const WHICH_MANA: &[usize] = &[usize::MAX];

/// A cost a payment's `pool` says which mana pays, as it was to be paid.
#[derive(Clone, Debug)]
pub(crate) struct PoolChoice {
    /// The mana in the pool then, in the order `Payment::pool` counts it: the
    /// payment's mana abilities have been activated.
    pub units: Vec<ManaUnit>,
    pub cost: ManaCost,
    /// `None` where the mana paid decides the X (rule 107.3f).
    pub pays: Option<PoolPays>,
}

/// How a pool may pay a cost.
#[derive(Clone, Debug)]
pub(crate) struct PoolPays {
    pub x: u32,
    /// For each unit, whether it may be spent on the cost, and the types it
    /// may be spent as.
    pub usable: Vec<bool>,
    pub as_though: Vec<[bool; 6]>,
    /// What's left when the payment names no units; `None` if the pool
    /// can't pay.
    pub leaving: Option<Vec<ManaUnit>>,
}

impl PoolPays {
    /// Whether exactly the units at these positions pay `cost` (rules
    /// 601.2g-h).
    pub fn with(&self, units: &[ManaUnit], cost: &ManaCost, chosen: &[usize]) -> bool {
        let mut pool = crate::mana::ManaPool {
            units: units.to_vec(),
        };
        pool.pay_chosen(cost, self.x, &self.usable, &self.as_though, chosen)
            .is_ok()
    }
}

thread_local! {
    /// The costs whose payment named `WHICH_MANA`, while `choices_of_mana`
    /// asks for them.
    static CHOICES: std::cell::RefCell<Option<Vec<PoolChoice>>> = const { std::cell::RefCell::new(None) };
}

/// Keeps `choice` for `choices_of_mana`.
pub(crate) fn note_choice(choice: PoolChoice) {
    CHOICES.with_borrow_mut(|noted| {
        if let Some(noted) = noted {
            noted.push(choice);
        }
    });
}

/// `try_it`, which applies an action whose payment names `WHICH_MANA`, and
/// the costs that mana was to pay: several when one couldn't be paid as it
/// is and then may be another way (609.4b).
pub(crate) fn choices_of_mana<R>(try_it: impl FnOnce() -> R) -> (R, Vec<PoolChoice>) {
    let before = CHOICES.replace(Some(vec![]));
    let tried = try_it();
    (tried, CHOICES.replace(before).unwrap_or_default())
}

/// How much mana pays a cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManaNeeded {
    /// The fewest that pay it, whatever their types.
    pub least: u32,
    /// Whichever pay it, it takes that many (rule 107.4e: a monocolored
    /// hybrid symbol takes one or two).
    pub exactly: bool,
}

impl ManaNeeded {
    fn of(cost: &ManaCost, x: u32) -> ManaNeeded {
        ManaNeeded {
            least: crate::mana::ManaPool::fewest_to_pay(cost, x),
            exactly: crate::mana::ManaPool::takes_a_fixed_number(cost),
        }
    }
}

/// What the mana pools paid (`with_from_pool`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FromPool {
    /// The mana all the costs they paid take, and whose pool paid; `None` if
    /// none paid any.
    paid: Option<(PlayerId, ManaNeeded)>,
    /// Several players' pools paid.
    shared: bool,
}

impl FromPool {
    /// The mana the costs paid take of one player's pool; `None` if several
    /// players paid.
    pub(crate) fn paid(self) -> Option<ManaNeeded> {
        let none = ManaNeeded {
            least: 0,
            exactly: true,
        };
        (!self.shared).then(|| self.paid.map_or(none, |(_, paid)| paid))
    }
}

thread_local! {
    static FROM_POOL: std::cell::Cell<FromPool> = const {
        std::cell::Cell::new(FromPool { paid: None, shared: false })
    };
}

/// Notes that `player`'s pool paid `cost`.
fn note_paid(player: PlayerId, cost: &ManaCost, x: u32) {
    let mut noted = FROM_POOL.get();
    let cost = ManaNeeded::of(cost, x);
    noted.paid = Some(match noted.paid {
        None => (player, cost),
        Some((by, before)) => {
            noted.shared |= by != player;
            let both = ManaNeeded {
                least: before.least + cost.least,
                exactly: before.exactly && cost.exactly,
            };
            (by, both)
        }
    });
    FROM_POOL.set(noted);
}

/// `try_it`, and what it paid from the mana pools.
pub(crate) fn with_from_pool<R>(try_it: impl FnOnce() -> R) -> (R, FromPool) {
    let before = FROM_POOL.take();
    let tried = try_it();
    (tried, FROM_POOL.replace(before))
}

/// The mana a spell's total cost takes (rule 601.2f), as `casting_cost`
/// tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CastingCost {
    /// The fewest mana that pay it, whatever their types.
    pub mana: u32,
    /// How many of its symbols the player may pay with life instead (rule
    /// 107.4f); `mana` counts those the payment doesn't.
    pub payable_with_life: usize,
    /// Something looked at the spell's targets to determine it, so it may be
    /// less, or other symbols, with other targets. Otherwise it's the same
    /// whatever they are, but for generic mana some may add.
    pub by_targets: bool,
    /// The mana it takes of each type (`ManaType::index`) that no mana of
    /// another type pays, unless it may be spent as though it were (609.4b).
    pub of_one_type: [u32; 6],
}

thread_local! {
    /// What `casting_cost` is told by the cast it tries; `None` when it
    /// isn't trying one.
    static COST: std::cell::Cell<Option<Option<CastingCost>>> = const { std::cell::Cell::new(None) };
    /// Whether what the targets of the spell being cast are was asked since
    /// its total cost began to be determined.
    static TARGETS_ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `try_it` (casting one spell), and the mana that spell's total cost takes
/// if it got as far as determining it, whether or not it could then be paid
/// or its targets were legal.
pub(crate) fn casting_cost<R>(try_it: impl FnOnce() -> R) -> (R, Option<CastingCost>) {
    let before = COST.replace(Some(None));
    let tried = try_it();
    (tried, COST.replace(before).flatten())
}

thread_local! {
    /// What `with_life_payable` is told by the action it tries; `None` when
    /// it isn't trying one.
    static LIFE_PAYABLE: std::cell::RefCell<Option<Option<Vec<ManaSymbol>>>> =
        const { std::cell::RefCell::new(None) };
}

/// `try_it` (one action), and the symbols of its mana cost that the player
/// may pay with life (`symbols_paid_with_life`), if it got as far as
/// determining that.
pub(crate) fn with_life_payable<R>(try_it: impl FnOnce() -> R) -> (R, Option<Vec<ManaSymbol>>) {
    let before = LIFE_PAYABLE.replace(Some(None));
    let tried = try_it();
    (tried, LIFE_PAYABLE.replace(before).flatten())
}

thread_local! {
    /// Whether `total_cost_of` is trying a cast.
    static ASKS_TOTAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The total cost (rule 601.2f) of the one spell `try_it` casts with nothing
/// but what's in the pool, as something still to be paid, if it got as far as
/// determining it, whether or not its targets were legal.
pub(crate) fn total_cost_of<R>(try_it: impl FnOnce() -> R) -> Option<crate::mana::UnpaidMana> {
    let before = ASKS_TOTAL.replace(true);
    let ((_, cost), total) = casting_cost(|| with_unpaid(vec![], try_it));
    ASKS_TOTAL.set(before);
    total.and(cost)
}

/// How far casting a spell got before it was refused, as `how_far` tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum CastingStage {
    /// Nothing lets it be cast from where it is, for that cost.
    NotLet,
    /// Something lets it be cast from there (rule 601.3), but not now.
    Let,
    /// It may be cast now: what's left is its modes, targets and costs
    /// (601.2b-h).
    Begun,
}

thread_local! {
    /// What `how_far` is told by the cast it tries; `None` when it isn't
    /// trying one.
    static STAGE: std::cell::Cell<Option<CastingStage>> = const { std::cell::Cell::new(None) };
}

/// `try_it` (casting one spell), and how far that got. A cast that only a
/// condition of what lets it be cast from there keeps from beginning ("you
/// may cast this card from your graveyard as long as you control a Zombie",
/// with no Zombie) got to `CastingStage::Let`.
pub(crate) fn how_far<R>(try_it: impl FnOnce() -> R) -> (R, CastingStage) {
    let before = STAGE.replace(Some(CastingStage::NotLet));
    let tried = try_it();
    let stage = STAGE.replace(before).unwrap_or(CastingStage::NotLet);
    (tried, stage)
}

/// Notes, for `how_far`, that a cast got to `stage`.
fn note_stage(stage: CastingStage) {
    if let Some(before) = STAGE.get() {
        STAGE.set(Some(before.max(stage)));
    }
}

/// Notes that something asked what the targets of the spell being cast are.
pub(crate) fn note_targets_asked() {
    TARGETS_ASKED.set(true);
}

/// The targets chosen for a spell, as its total cost is determined (rules
/// 601.2c / 601.2f). Looking at them is noted, for `casting_cost`.
#[derive(Clone, Copy)]
struct Announced<'a>(&'a [Target]);

impl<'a> Announced<'a> {
    fn look(self) -> &'a [Target] {
        note_targets_asked();
        self.0
    }
    /// For what only ever adds to the cost, and nothing with no targets.
    fn look_to_add(self) -> &'a [Target] {
        self.0
    }
    fn for_context(self) -> Vec<Option<Target>> {
        self.look().iter().map(|t| Some(*t)).collect()
    }
}

/// Rule 106.6: a mana with the restriction that `ability` of `source` puts on
/// what it makes for `player`, if it does.
pub(crate) fn restricted_mana(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: &ActivatedAbility,
) -> Option<ManaUnit> {
    fn made(effect: &Effect) -> Vec<&Effect> {
        match effect {
            Effect::Sequence(effects) => effects.iter().flat_map(made).collect(),
            other if crate::card_table::mana_said(other).1 => vec![other],
            _ => vec![],
        }
    }
    let [Effect::ProduceMana { restriction, .. }] = made(&ability.effect)[..] else {
        return None;
    };
    let mut ctx = ResolutionContext::new(player, source);
    ctx.granted_by = ability.granted_by;
    let mut restriction = restriction.as_ref().map(|r| ctx.capture(s, r));
    if ability.costs.contains(&Cost::Tap) && tapped_mana_is_for_spells(s, player, source) {
        restriction = Some(crate::mana::ManaRestriction::for_spells_only(restriction));
    }
    Some(ManaUnit {
        restriction: Some(restriction?),
        source: Some(source),
        ..ManaUnit::plain(ManaType::Colorless)
    })
}

/// The least mana activating `ability` of `source` takes (rule 602.2b): what
/// its text says, or less if effects reduce that.
pub(crate) fn least_mana_to_activate(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: &ActivatedAbility,
) -> usize {
    let mana = |a: &ActivatedAbility| -> usize {
        let of = |c: &Cost| match c {
            Cost::Mana(m) => crate::mana::UnpaidMana::new(m, 0, vec![], vec![]).fewest(),
            _ => 0,
        };
        a.costs.iter().map(of).sum()
    };
    let said = mana(ability);
    if said == 0 {
        return 0;
    }
    let mut reduced = ability.clone();
    reduce_activation_cost(s, &mut reduced, None, player, source, &[], 0);
    said.min(mana(&reduced))
}

/// Rules 601.3 / 601.3e: whether `player` could cast the card `id` as a
/// spell matching `spells` (when given) with mana value at most
/// `max_mana_value` (when given), each spell it could be cast as judged by
/// that spell's own characteristics: the card itself, either half of a
/// split card (709.3a), the other face of a modal double-faced card
/// (712.8b-c), its Adventure or Omen (716.3a, 721.3a), or prototyped
/// (719.3a). A mana cost with {X} may get any X (107.3, 202.3e). A land
/// can't be cast (305.9). Only which spell it could be is judged here;
/// whether it may be cast that way (timing, costs, the spell as actually
/// proposed) is checked as it's cast.
pub(crate) fn could_be_cast_as(
    s: &GameState,
    player: PlayerId,
    id: ObjectId,
    spells: Option<&ObjectFilter>,
    max_mana_value: Option<u32>,
    source: Option<ObjectId>,
) -> bool {
    let Some(obj) = s.object(id) else {
        return false;
    };
    // Rule 406.3a: a card exiled face down is cast as the card it is (its
    // player may look at it), not as a face-down object.
    let card = match s.characteristics_arc(id) {
        Some(c) if !obj.face_down => (*c).clone(),
        _ => (*obj.card).clone(),
    };
    let mut faces = vec![card.clone()];
    if card.split.is_some() {
        for half in crate::card::SplitHalf::BOTH {
            faces.push(card.with_halves(&[half]));
        }
    }
    if let Some(inset) = card.inset_spell.as_deref() {
        faces.push(inset.clone());
    }
    if let Some(df) = card.double_faced.as_deref()
        && df.kind == crate::card::DoubleFacedKind::Modal
        && !df.back
    {
        faces.push(df.other_face.clone());
    }
    if let Some(prototyped) = card.prototyped() {
        faces.push(prototyped);
    }
    faces.iter().any(|face| {
        if face.is_land() {
            return false;
        }
        let x_count = face.mana_cost.as_ref().map_or(0, |c| c.x_count());
        let mv = face.mana_value();
        // Rule 107.3: with {X}, the smallest mana value is with X = 0.
        if max_mana_value.is_some_and(|max| mv > max) {
            return false;
        }
        let Some(filter) = spells else {
            return true;
        };
        if x_count == 0 {
            return targets::matches_as_cast(
                s,
                filter,
                face,
                player,
                id,
                obj.zone,
                Asker::new(player, source),
            );
        }
        // Rules 107.3 / 202.3e: the mana value on the stack is what X makes
        // it: some X fits the filter's bounds if one value reachable from
        // this one does.
        let (min, max) = filter.mana_value_bounds();
        let rest = filter
            .clone()
            .without(&crate::target::Predicate::ManaValue { min, max });
        let reachable = |n: u32| n >= mv && (n - mv).is_multiple_of(x_count);
        let fits = match (min, max) {
            (Some(lo), Some(hi)) => (lo.max(mv)..=hi).any(reachable),
            (_, Some(hi)) => mv <= hi,
            _ => true,
        };
        fits && targets::matches_as_cast(
            s,
            &rest,
            face,
            player,
            id,
            obj.zone,
            Asker::new(player, source),
        )
    })
}

/// Rule 609.4b: for each unit of `player`'s pool, the types (by
/// `ManaType::index`) it may be spent as to pay for `purpose`, its own
/// included: "you may spend white mana as though it were
/// mana of any color". Several such effects each apply to the mana itself.
pub(crate) fn spendable_as_though(
    s: &GameState,
    player: PlayerId,
    purpose: PaymentPurpose,
) -> Vec<[bool; 6]> {
    let units = &s.player(player).mana_pool.units;
    let units: Vec<(ManaType, bool)> = units.iter().map(|u| (u.kind, u.snow)).collect();
    types_spendable_as(s, player, purpose, &units)
}

/// [`spendable_as_though`] for mana of these types, each with whether it's
/// from a snow source.
fn types_spendable_as(
    s: &GameState,
    player: PlayerId,
    purpose: PaymentPurpose,
    units: &[(ManaType, bool)],
) -> Vec<[bool; 6]> {
    let _layers = s.layer_session();
    // Rule 118.14: "mana of any type can be spent to cast that spell".
    let any_type = match purpose {
        PaymentPurpose::Spell(card) => s.any_mana_for_spell(player, card),
        _ => false,
    };
    let mut out = vec![[any_type; 6]; units.len()];
    for ((kind, _), types) in units.iter().zip(&mut out) {
        types[kind.index()] = true;
    }
    // The mana spent (`None`: any), what it counts as (`None`: any color),
    // and whether only mana from snow sources does.
    let mut allow =
        |mana: Option<ManaType>, as_color: Option<crate::mana::Color>, snow_only: bool| {
            for ((kind, snow), types) in units.iter().zip(&mut out) {
                if (snow_only && !snow) || mana.is_some_and(|m| *kind != m) {
                    continue;
                }
                for color in crate::mana::Color::ALL {
                    if as_color.is_none_or(|a| a == color) {
                        types[ManaType::from_color(color).index()] = true;
                    }
                }
            }
        };
    // Rules 609.4b / 400.7h: from the effect that lets the card be cast.
    if let PaymentPurpose::Spell(card) = purpose
        && (s.permissions_to_play(player, card).any(|p| p.any_color)
            || s.any_color_for_spell(player, card))
    {
        allow(None, None, false);
    }
    if let PaymentPurpose::Spell(card) = purpose
        && s.permissions_to_play(player, card)
            .any(|p| p.colorless_as_any_color)
    {
        allow(Some(ManaType::Colorless), None, false);
    }
    // "... to activate those abilities".
    if let PaymentPurpose::Ability { kind, .. } = purpose {
        if kind.any_color {
            allow(None, None, false);
        }
        if let Some(color) = kind.any_color_from {
            allow(Some(ManaType::from_color(color)), None, false);
        }
    }
    // Rule 609.4b: "mana of any type".
    let mut colorless_too = false;
    // Rule 611.2a: from a permanent, or an effect with a duration.
    let as_though = |st: &StaticAbility| {
        matches!(
            st,
            StaticAbility::SpendManaAsThough { .. } | StaticAbility::SpendAsThoughAnyColor { .. }
        )
    };
    for (st, _, src) in s.player_statics_with_sources(player, as_though) {
        match st {
            // For every cost, or "to cast [filter] spells" (the spell judged
            // as it's being cast, from the zone it's cast from, 601.2f-h).
            StaticAbility::SpendManaAsThough {
                mana,
                as_color,
                spells,
                snow_only,
            } => {
                let applies = spells.is_none_or(|f| {
                    let PaymentPurpose::Spell(card) = purpose else {
                        return false;
                    };
                    let zone = s.object(card).map(|o| o.zone);
                    let chars = s.characteristics_arc(card);
                    zone.zip(chars).is_some_and(|(zone, c)| {
                        targets::matches_as_cast(
                            s,
                            &f,
                            &c,
                            player,
                            card,
                            zone,
                            Asker::new(player, src),
                        )
                    })
                });
                if applies {
                    allow(mana.map(ManaType::from_color), as_color, snow_only);
                }
            }
            // "... to pay the activation costs of [its] abilities".
            StaticAbility::SpendAsThoughAnyColor {
                mana,
                abilities_of,
                any_type,
            } => {
                if let PaymentPurpose::Ability { source, .. } = purpose
                    && targets::matches_ignoring_zone(
                        s,
                        &abilities_of,
                        source,
                        Asker::new(player, src),
                    )
                {
                    allow(mana.map(ManaType::from_color), None, false);
                    if any_type {
                        colorless_too = true;
                    }
                }
            }
            _ => {}
        }
    }
    if colorless_too {
        for types in &mut out {
            types[ManaType::Colorless.index()] = true;
        }
    }
    // Rules 609.4b / 101.2: "only as though it were colorless mana".
    let only = |st: &StaticAbility| matches!(st, StaticAbility::SpendManaOnlyAsColorless { .. });
    for st in s.player_statics(player, only) {
        let StaticAbility::SpendManaOnlyAsColorless { except } = st else {
            continue;
        };
        for ((kind, _), types) in units.iter().zip(&mut out) {
            if except.is_none_or(|c| kind.color() != Some(c)) {
                *types = [false; 6];
                types[ManaType::Colorless.index()] = true;
            }
        }
    }
    out
}

/// What gives `player` "for one spell, you may spend mana as though it were
/// mana of any type to pay that spell's mana cost"
/// (`StaticAbility::AnyTypeForOneManaCost`), if anything does.
fn any_type_for_one(s: &GameState, player: PlayerId) -> Option<ObjectId> {
    let any = |st: &StaticAbility| matches!(st, StaticAbility::AnyTypeForOneManaCost);
    s.player_statics_with_sources(player, any)
        .into_iter()
        .find_map(|(_, _, src)| src)
}

/// Rules 106.6 / 603.7a: the delayed trigger of mana just spent on `about`,
/// a spell or an ability on the stack.
fn mana_rider_triggers(
    s: &mut GameState,
    player: PlayerId,
    unit: &ManaUnit,
    about: ObjectId,
    effect: Effect,
) {
    let source = unit.source.unwrap_or(about);
    let source_name = s.name_of(source);
    s.log(msg!("log-mana-rider-triggers", card = s.name_arg(source)));
    s.pending_triggers.push(PendingTrigger {
        event_counters: vec![],
        doubled_by: vec![],
        votes: vec![],
        source_found: None,
        granted_by: None,
        target_chooser: None,
        source_transformations: None,
        text: None,
        created_by: Some(Box::new(crate::state::CreatedBy {
            origin: s.origin_of(source, None),
            when: crate::state::TriggersWhen::ManaSpent,
        })),
        controller: player,
        source,
        source_name,
        targets: vec![],
        effect,
        triggering: Some(Target::Object(about)),
        triggering_player: None,
        triggering_related: None,
        triggering_targets: None,
        event_amount: 0,
        event_excess: 0,
        event_mana: vec![],
        preset_targets: vec![],
        outer_roles: Default::default(),
        ability_index: None,
        ability_identity: None,
        modes: vec![],
        modes_once: false,
        modes_choose: 0,
        modes_chosen: vec![],
        batch: None,
        x: 0,
        group: None,
        group_objects: vec![],
        ability_id: None,
        modes_up_to: false,
        modes_min: 0,
        modes_once_each_turn: false,
        modes_at_random: false,
        modes_choose_amount: None,
        backup: false,
    });
}

/// Rule 106.6: additional effects of the mana spent on a spell, once the
/// spell is on the stack: a delayed trigger ("copy that spell") or an
/// effect on the spell ("it gains haste until end of turn", which carries
/// over to the permanent, 400.7a).
fn apply_mana_riders(s: &mut GameState, player: PlayerId, spent: &[ManaUnit], spell: ObjectId) {
    for unit in spent {
        let Some(rider) = &unit.rider else { continue };
        match rider {
            // Rules 106.6 / 603.7a: "when that mana is spent to cast [a
            // spell], [effect]", a delayed triggered ability.
            ManaRider::CopySpell { spells } => {
                if targets::object_matches(s, spells, spell, Asker::new(player, unit.source)) {
                    let effect = Effect::copy_spell(Objects::Triggering);
                    mana_rider_triggers(s, player, unit, spell, effect);
                }
            }
            ManaRider::WhenSpent { spells, effect, .. } => {
                if targets::object_matches(s, spells, spell, Asker::new(player, unit.source)) {
                    mana_rider_triggers(s, player, unit, spell, (**effect).clone());
                }
            }
            ManaRider::SpellGainsKeyword {
                spells,
                keyword,
                lasts,
            } => {
                if targets::object_matches(s, spells, spell, Asker::new(player, unit.source)) {
                    if *lasts {
                        crate::engine::resolve::add_continuous_with(
                            s,
                            crate::state::ContinuousEffectKind::GainAbility(Box::new(
                                crate::ability::Ability::Keyword(*keyword),
                            )),
                            vec![spell],
                            crate::state::Duration::Permanent,
                        );
                    } else {
                        crate::engine::resolve::grant_keyword_until_end_of_turn(s, spell, *keyword);
                    }
                }
            }
            // Rules 106.6 / 400.7a: "it gains [ability]".
            ManaRider::SpellGainsAbility { spells, ability } => {
                if targets::object_matches(s, spells, spell, Asker::new(player, unit.source)) {
                    crate::engine::resolve::grant_ability_until_end_of_turn(
                        s,
                        spell,
                        (**ability).clone(),
                    );
                }
            }
            // Rules 106.6 / 101.2: "that spell can't be countered".
            ManaRider::SpellCantBeCountered { spells } => {
                if targets::object_matches(s, spells, spell, Asker::new(player, unit.source)) {
                    crate::engine::resolve::grant_ability_until_end_of_turn(
                        s,
                        spell,
                        crate::ability::Ability::Static(
                            crate::ability::StaticAbility::cant_be_countered(
                                crate::target::ObjectFilter::spell().this(),
                            ),
                        ),
                    );
                }
            }
        }
    }
}

/// Rules 305.1-305.3 / 101.2: whether nothing stops `player` from playing
/// the land `card` (with the face up it's played by) but where it is and
/// what else is going on: an effect that has them play it as it resolves
/// answers for those.
pub(crate) fn may_play_land_now(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> Result<(), InvalidAction> {
    let zone = s
        .object(card)
        .ok_or(InvalidAction::NoSuchObject(card))?
        .zone;
    // Rule 305.3: never on another player's turn.
    if s.turn.active_player != player {
        return Err(InvalidAction::SorceryTiming);
    }
    // Rules 305.1 / 101.2: "you can't play lands" wins over any permission.
    for src in s.static_sources() {
        for st in s.active_statics(src).iter() {
            if let StaticAbility::CantPlayLands {
                players,
                from,
                lands,
            } = st
                && GameState::who_ok(*players, player, src.controller)
                && from.is_none_or(|z| crate::engine::targets::zone_ok(z, zone))
                && lands.as_ref().is_none_or(|f| {
                    crate::engine::targets::object_matches(
                        s,
                        f,
                        card,
                        Asker::new(src.controller, Some(src.id)),
                    )
                })
            {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!(
                        "errors-cant-play-lands",
                        source = crate::error::object_name(s, src.id)
                    ),
                });
            }
        }
    }
    // Rules 305.1 / 101.2: "you can't play cards from your hand".
    if zone == Zone::Hand(player) && cant_play_from_hand(s, player) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    // Rules 305.2 / 305.2a / 305.3: one land per turn, plus extra lands
    // allowed by effects; 305.2b: never beyond that, whatever zone or
    // effect the land is played from.
    if s.lands_played_this_turn(player) >= s.lands_allowed_per_turn(player) {
        return Err(InvalidAction::LandLimitReached);
    }
    Ok(())
}

/// Rules 701.18 / 701.18a: to play a land is to put it onto the
/// battlefield from where it is; 701.18b: playing a card is playing it as a
/// land or casting it (`PlayPermission`, `StaticAbility::MayPlay`).
pub(crate) fn play_land(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    back_face: bool,
) -> Result<(), InvalidAction> {
    // Rule 712.9: the player chose to play a modal double-faced card's
    // back face; only that face is judged from here on (it must be a land,
    // and permissions are judged by it), and the card enters with it up.
    // (Refused, the turn is undone with the rest of the action.)
    if back_face {
        crate::mechanics::double_faced::play_back_face(s, card)?;
    }
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let zone = obj.zone;
    // Rules 305.1 / 712.9: the face played must be a land.
    if !obj.card.is_land() {
        return Err(InvalidAction::NotALand { object: card });
    }
    // Rule 305.1: from your hand, or from elsewhere if an effect allows it
    // (601.3: a permission with a condition only while it holds).
    let permission = play_permissions(s, player, card)
        .filter(|p| !p.cast_only)
        .min_by_key(|p| p.group.is_some());
    let (permitted, group) = (permission.is_some(), permission.and_then(|p| p.group));
    // A static "you may play [cards] from [zone]" that isn't cast-only.
    // (An unlimited one is used before one allowed once each turn.)
    let by_static = s
        .static_play_permissions(player, card)
        .into_iter()
        .filter(|p| !p.cast_only)
        .min_by_key(|p| p.once_each_turn);
    // Rule 601.3: the player may have named which of them they play it by
    // (the card itself, for its own keyword); it has to be one.
    let named = s.named_permission(card);
    // A keyword letting it be played from here (mayhem, 702.187c).
    let by_keyword =
        named.is_none_or(|n| n == card) && crate::mechanics::land_play_permission(s, player, obj);
    let by_rule = zone == Zone::Hand(player) && named.is_none();
    if !by_rule && !permitted && by_static.is_none() && !by_keyword {
        return Err(not_permitted_by(s, card, named));
    }
    if !sorcery_timing_ok(s, player) {
        return Err(InvalidAction::SorceryTiming);
    }
    may_play_land_now(s, player, card)?;
    s.log(msg!(
        "log-plays",
        player = s.player_arg(player),
        card = s.name_arg(card)
    ));
    // Rule 400.7i: "each land played this way enters tapped" applies to
    // the permanent the card becomes, as a replacement effect on its
    // entering (614.1c, applied with the others in `zones`).
    if s.permissions_to_play(player, card)
        .any(|p| p.lands_enter_tapped || p.permanents_enter_tapped)
        && let Some(o) = s.object_mut(card)
    {
        o.played_enters_tapped = true;
    }
    // Rule 601.3 (for lands, 305.1): a static permission is used only when
    // it's what allows playing the land from here.
    let by_static = by_static.filter(|_| !by_rule && !permitted && !by_keyword);
    // Rule 601.3 (Muldrotha): a land played this way is the land.
    let land_type = by_static
        .as_ref()
        .and_then(|p| p.permanent_types.first().copied());
    let permitted_by = by_static.as_ref().and_then(|p| p.source);
    let mut played = use_play_permission(s, player, card, by_static.as_ref(), group, land_type);
    played.land_enters_as(s, card);
    // Rule 305.9: playing a land doesn't use the stack.
    let land = zones::play_land_onto_battlefield(s, card, player);
    if let Some(land) = land {
        grant_for_the_game(s, land, played.grants);
    }
    // Rule 305.2: it counts toward the lands played this turn.
    let land = land.unwrap_or(card);
    triggers::fire(
        s,
        crate::event::GameEvent::LandPlayed {
            player,
            land,
            from: zone,
            permitted_by,
        },
    );
    Ok(())
}

/// Rule 601.3: the objects whose abilities or effects each let `player` play
/// `card` from where it is, in the order they came to, for the player to
/// name one (`GameState::playing_by`): the card itself for its own ability
/// or keyword. Of those that ask and give nothing beyond playing it, only
/// the first is there: which of them is used makes no difference.
pub(crate) fn permission_sources(s: &GameState, player: PlayerId, card: ObjectId) -> Vec<ObjectId> {
    let _layers = s.layer_session();
    let Some(obj) = s.object(card) else {
        return vec![];
    };
    let land = obj.card.is_land();
    let mut found: Vec<(ObjectId, bool)> = vec![];
    let own = if land {
        crate::mechanics::land_play_permission(s, player, obj)
    } else {
        crate::mechanics::cast_permission(s, player, obj, &Payment::default())
            .is_ok_and(|m| m.is_some())
            || own_permission(s, player, obj).is_some()
    };
    if own {
        found.push((card, false));
    }
    for p in s.static_play_permissions(player, card) {
        if let Some(source) = p.source
            && !(land && p.cast_only)
        {
            found.push((source, p.has_no_terms() && !uses_matter(s, source)));
        }
    }
    for p in play_permissions(s, player, card) {
        if let Some(source) = p.source
            && !(land && p.cast_only)
        {
            found.push((source, p.has_no_terms()));
        }
    }
    let mut out: Vec<ObjectId> = vec![];
    let mut plain = None;
    for (source, no_terms) in found {
        if out.contains(&source) || (no_terms && plain.is_some()) {
            continue;
        }
        if no_terms {
            plain = Some(source);
        }
        out.push(source);
    }
    out
}

/// Whether playing a card by the permission of `source` gives the card
/// something, or triggers an ability of `source`'s (rules 611.3d, 603.2).
fn uses_matter(s: &GameState, source: ObjectId) -> bool {
    s.ability_list(source).iter().any(|a| match a {
        Ability::Static(
            StaticAbility::GrantToPlayedThisWay(_) | StaticAbility::PlayedThisWayIs(_),
        ) => true,
        Ability::Triggered(t) => t.trigger.is_own_permission_used(),
        _ => false,
    })
}

/// Rule 601.3: why `card` can't be played from where it is: nothing lets it
/// be, or not the permission its player named.
fn not_permitted_by(s: &GameState, card: ObjectId, named: Option<ObjectId>) -> InvalidAction {
    match named {
        None => InvalidAction::WrongZone { object: card },
        Some(source) => InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-not-permitted-by",
                source = crate::error::object_name(s, source),
                card = crate::error::object_name(s, card)
            ),
        },
    }
}

/// Rules 601.3 / 305.1: the effects letting `player` play `card` from the
/// zone it's in now (a permission with a condition, "you may play it if
/// you control a Kavu", only while the condition holds). Several effects
/// may each allow it ("you may play that card this turn. You may cast
/// Equipment spells this way without paying their mana costs"): the
/// player plays it by whichever they choose.
fn play_permissions(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> impl Iterator<Item = &crate::state::PlayPermission> {
    s.permissions_to_play(player, card).filter(move |p| {
        p.has_begun(s)
            && p.condition
                .as_ref()
                .is_none_or(|c| condition_holds(s, c, player, p.source, false))
    })
}

/// Rule 601.3 / 305.1: a card played from another zone used up the effect
/// that allowed it: a one-shot play permission is spent, and a static
/// ability's "a permanent spell of each permanent type" records the type.
fn use_play_permission(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    by_static: Option<&StaticPlay>,
    group: Option<u64>,
    permanent_type: Option<crate::card::CardType>,
) -> PlayedThisWay {
    // Rule 601.3: a permission to play N cards among several (`group`, when
    // it's the one used) has one use fewer for the others; the Nth uses it
    // up for all of them.
    s.play_permissions
        .retain(|p| !(p.player == player && p.card == card));
    for p in &mut s.play_permissions {
        if p.group.is_some() && p.group == group {
            p.group_plays = p.group_plays.saturating_sub(1);
            // "For each nonland card type, you may cast a spell of that
            // type": the type it was cast as is used.
            p.one_of_each_type.retain(|t| Some(*t) != permanent_type);
        }
    }
    s.play_permissions
        .retain(|p| p.group.is_none() || p.group_plays > 0);
    // Rule 601.3: the permanent type it was played as is used up for the
    // permission's source this turn.
    if let (Some(t), Some(src)) = (permanent_type, by_static.and_then(|p| p.source))
        && let Some(o) = s.object_mut(src)
    {
        o.permanent_types_played_this_turn.push(t);
    }
    // Rules 611.3d / 400.7b: what the permission's source gives the card.
    let mut played = PlayedThisWay::default();
    let Some(src) = by_static.and_then(|p| p.source) else {
        return played;
    };
    // Rule 601.3: "once each turn" is used up; an unlimited permission of
    // the same permanent leaves it unused.
    if by_static.is_some_and(|p| p.once_each_turn)
        && let Some(o) = s.object_mut(src)
    {
        o.permission_used_this_turn = true;
    }
    if let Some(o) = s.object(src) {
        for st in s.active_statics(o) {
            match st {
                StaticAbility::GrantToPlayedThisWay(a) => played.grants.push(*a),
                // Rule 611.2e: what it is.
                StaticAbility::PlayedThisWayIs(changes) => played.is.push(changes),
                _ => {}
            }
        }
    }
    // Rule 601.3: a permission an effect gave the player to play one card
    // ("you may play a card you own from outside the game this turn")
    // ends as it's used.
    if let Some(given) = by_static
        .filter(|p| p.once_each_turn)
        .and_then(|p| p.given_by)
    {
        zones::end_effects_where(s, |e| e.timestamp == given);
    }
    played
}

/// What the effect that let a card be played gives it: abilities for the
/// rest of the game (rules 611.3d, 400.7b) and characteristic changes (611.2e).
#[derive(Default)]
struct PlayedThisWay {
    grants: Vec<Ability>,
    is: Vec<crate::effect::CharacteristicChanges>,
}

impl PlayedThisWay {
    /// Rule 611.2e: the changes wait for the land `card` becomes to enter the
    /// battlefield (`GameState::entering_with`).
    fn land_enters_as(&mut self, s: &mut GameState, card: ObjectId) {
        for changes in self.is.drain(..) {
            s.entering_with.push((card, changes));
        }
    }
}

/// Rules 611.3d / 400.7b: `object` (a spell or the permanent a land became)
/// gains these abilities for the rest of the game.
pub(crate) fn grant_for_the_game(s: &mut GameState, object: ObjectId, abilities: Vec<Ability>) {
    for a in abilities {
        let gains = crate::state::ContinuousEffectKind::GainAbility(Box::new(a));
        for_the_game(s, object, gains);
    }
}

/// Rule 611.2a: a continuous effect on `object` with no duration.
fn for_the_game(s: &mut GameState, object: ObjectId, kind: crate::state::ContinuousEffectKind) {
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    let origin = s.resolving_origin();
    s.continuous_effects.push(crate::state::ContinuousEffect {
        origin,
        kind,
        affected: vec![object],
        duration: crate::state::Duration::Permanent,
        timestamp,
        key: None,
    });
}

/// Rules 602.2 / 602.1b: whether the ability lets `player` activate an
/// ability `ability` of the permanent `obj`.
pub(crate) fn is_activator(
    s: &GameState,
    obj: &GameObject,
    ability: &ActivatedAbility,
    player: PlayerId,
) -> bool {
    use crate::ability::Activator;
    match ability.activator {
        Activator::Controller => {
            obj.controller == player || may_tap_for_mana(s, obj, ability, player)
        }
        Activator::AnyPlayer => true,
        Activator::Owner => obj.owner == player,
        Activator::Opponents => {
            GameState::who_ok(crate::ability::Who::Opponent, player, obj.controller)
        }
        Activator::Player(who) => {
            let mut ctx = ResolutionContext::new(obj.controller, obj.id);
            ctx.granted_by = ability.granted_by;
            crate::engine::resolve::players(s, &ctx, who).contains(&player)
        }
    }
}

/// Rules 602.1b / 106.12: whether an effect lets `player` tap `obj`, which
/// another player controls, for mana with this mana ability
/// (`StaticAbility::TapForMana`).
fn may_tap_for_mana(
    s: &GameState,
    obj: &GameObject,
    ability: &ActivatedAbility,
    player: PlayerId,
) -> bool {
    ability.mana_ability
        && ability.costs.contains(&Cost::Tap)
        && obj.is_on_battlefield()
        && s.static_sources()
            .filter(|src| src.controller == player)
            .any(|src| {
                s.active_statics(src).iter().any(|st| {
                    matches!(st, StaticAbility::TapForMana { filter, .. }
                        if targets::object_matches(s, filter, obj.id, Asker::new(player, Some(src.id))))
                })
            })
}

/// Rule 106.6: whether mana `player` gets by tapping `source` for mana may be
/// spent only to cast spells: another player controls it (or did, as it last
/// existed), and that's what the effect letting them tap it says.
pub(crate) fn tapped_mana_is_for_spells(s: &GameState, player: PlayerId, source: ObjectId) -> bool {
    s.last_known_object(source)
        .is_some_and(|o| o.controller != player)
        && {
            let _layers = s.layer_session();
            s.static_sources()
                .filter(|src| src.controller == player)
                .any(|src| {
                    s.active_statics(src).iter().any(|st| {
                        matches!(
                            st,
                            StaticAbility::TapForMana {
                                spells_only: true,
                                ..
                            }
                        )
                    })
                })
        }
}

/// Looks up an activated ability of a permanent the player controls. Rule
/// 602.1c: only activated abilities can be activated.
pub(crate) fn activated_ability(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    index: usize,
) -> Result<ActivatedAbility, InvalidAction> {
    let _layers = s.layer_session();
    let obj = s
        .object(source)
        .ok_or(InvalidAction::NoSuchObject(source))?;
    // Rules 113.6 / 113.6b: abilities of a card in a graveyard that say so work from
    // there ("from your graveyard"); everything else only on the battlefield.
    let abilities = s.ability_list(source);
    // Rules 702.6a / 702.29a / 702.128a: keywords that are activated
    // abilities, on the object as it is now.
    let keyword_form = match abilities.get(index) {
        Some(Ability::Activated(_)) | None => None,
        Some(other) => s
            .characteristics_arc(source)
            .and_then(|card| crate::mechanics::activated_form(other, &card)),
    };
    let from_graveyard = match abilities.get(index) {
        Some(Ability::Activated(a)) => a.from_graveyard,
        _ => keyword_form.as_ref().is_some_and(|a| a.from_graveyard),
    };
    // Rule 113.6b: one that says it works in exile ("activate only if this
    // card is exiled"), printed or granted to the card there.
    let from_exile = matches!(abilities.get(index), Some(Ability::Activated(a)) if a.from_exile);
    // Rule 113.6b: one that works in the command zone, there only or, for
    // one that works in a hand too (commander ninjutsu, 702.49d), in both.
    let from_command = match abilities.get(index) {
        Some(Ability::Activated(a)) => a.from_command,
        _ => keyword_form.as_ref().is_some_and(|a| a.from_command),
    };
    // Rule 702.29a: cycling functions only while the card is in its
    // owner's hand; 113.6j: so does any ability whose cost ("discard this
    // card") can't be paid on the battlefield.
    let from_hand = abilities
        .get(index)
        .is_some_and(crate::mechanics::functions_only_from_hand)
        || matches!(abilities.get(index), Some(Ability::Activated(a)) if a.functions_only_from_hand());
    if from_command && obj.zone == Zone::Command {
        // Rule 113.6b: a card in the command zone; its owner activates it.
        if obj.owner != player {
            return Err(InvalidAction::NotController {
                player,
                object: source,
            });
        }
    } else if from_hand {
        if obj.zone != Zone::Hand(player) {
            return Err(InvalidAction::WrongZone { object: source });
        }
    } else if from_graveyard || from_exile {
        // Rules 113.6b / 113.6k: the zones it says it works in, one or both
        // ("return this card from your graveyard or from exile"): its
        // owner's graveyard, or a face-up card in exile.
        let works_here = match obj.zone {
            Zone::Graveyard(_) => from_graveyard && obj.zone == Zone::Graveyard(player),
            Zone::Exile => from_exile && !obj.face_down,
            _ => false,
        };
        if !works_here {
            return Err(InvalidAction::WrongZone { object: source });
        }
        if obj.owner != player {
            return Err(InvalidAction::NotController {
                player,
                object: source,
            });
        }
    } else if from_command {
        // Not in the command zone (above).
        return Err(InvalidAction::WrongZone { object: source });
    } else if obj.zone == Zone::Command && !obj.is_card_in_command_zone() {
        // Rules 113.1b / 114.4: an ability a player has ("until end of
        // turn, any time you could activate a mana ability, you may pay 1
        // life. If you do, add {C}") is kept on an object in the command
        // zone, like an emblem's, and only that player activates it.
        // A card there isn't one of them (113.6).
        if obj.controller != player {
            return Err(InvalidAction::NotController {
                player,
                object: source,
            });
        }
    } else {
        // Rule 113.6g: a spell's ability that says it works on the stack.
        let from_stack =
            matches!(abilities.get(index), Some(Ability::Activated(a)) if a.from_stack);
        let works_here = match from_stack {
            true => obj.zone == Zone::Stack,
            false => obj.is_on_battlefield(),
        };
        if !works_here {
            return Err(InvalidAction::WrongZone { object: source });
        }
        // Rules 602.2 / 602.1a: only the controller may activate, and pays,
        // unless an activation instruction says who may (602.1b: "any
        // player may activate this ability", "only this creature's owner
        // may activate this ability"). Rules 301.5d / 303.4e: an Aura's or
        // Equipment's abilities belong to its controller; an ability it
        // grants to the permanent it's attached to belongs to that
        // permanent's controller.
        let allowed = match abilities.get(index) {
            Some(Ability::Activated(a)) => is_activator(s, obj, a, player),
            _ => obj.controller == player,
        };
        if !allowed {
            return Err(InvalidAction::NotController {
                player,
                object: source,
            });
        }
    }
    match abilities.get(index) {
        Some(Ability::Activated(a)) => Ok(a.clone()),
        _ => keyword_form.ok_or(InvalidAction::NoSuchActivatedAbility {
            object: source,
            index,
        }),
    }
}

/// Rules 106.7 / 602.2b: the objects that pay the cost of `source`'s mana
/// ability as `player` activates it, for one adding mana of a type they could produce ("the
/// sacrificed land"): those `payment` names or, with no payment, each one
/// that could be named. Empty for an ability that isn't about them.
pub(crate) fn objects_paying(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: &ActivatedAbility,
    payment: Option<&Payment>,
) -> Vec<ObjectId> {
    use crate::effect::{ManaProduce, Objects};
    if !matches!(
        ability.effect.mana_produced(),
        Some(ManaProduce::CouldProduce { of, .. }) if !matches!(of, Objects::Matching(_))
    ) {
        return vec![];
    }
    if let Some(payment) = payment {
        return payment
            .additional
            .iter()
            .flat_map(|c| match c {
                AdditionalCost::Sacrifice(id) | AdditionalCost::Exile(id) => vec![*id],
                AdditionalCost::Untap(ids) | AdditionalCost::Tap(ids) => ids.clone(),
                _ => vec![],
            })
            .collect();
    }
    if s.object(source).is_none() {
        return vec![];
    }
    crate::queries::cost_choices(s, player, source, &ability.costs)
        .into_iter()
        .flat_map(|c| c.candidates)
        .collect()
}

/// An "Add {A} or {B}" ability needs a choice among its options. Returns
/// the colors of an "any combination" ability's mana (`combination`).
#[allow(clippy::too_many_arguments)]
fn check_mana_choice(
    s: &GameState,
    ability: &ActivatedAbility,
    choice: Option<ManaType>,
    mut combination: Vec<ManaType>,
    source: ObjectId,
    player: PlayerId,
    x: u32,
    payment: &Payment,
) -> Result<Vec<ManaType>, InvalidAction> {
    let _layers = s.layer_session();
    // Rules 106.1a / 605.3b: "N mana in any combination of colors" needs
    // the color of each, chosen as it's activated; rule 107.3a: N may be
    // the X announced for its cost ("remove X storage counters: add X
    // mana in any combination of colors").
    if let Some(crate::effect::ManaProduce::AnyCombination {
        count,
        options,
        colors_of,
    }) = ability.effect.mana_produced()
    {
        let options = s.combination_types(
            options,
            colors_of.as_ref(),
            Asker::new(player, Some(source)),
        );
        // Rule 106.5: with no color to choose, it adds no mana.
        let n = if options.is_empty() {
            0
        } else {
            let mut ctx = ResolutionContext::new(player, source);
            ctx.x = x;
            crate::engine::resolve::amount(s, &ctx, count).max(0) as usize
        };
        // Rule 106.12b: "it produces mana of a color of your choice
        // instead": that choice is made, not these.
        if !options.is_empty() && !s.replaced_mana_choices(player, source, ability).is_empty() {
            combination = vec![options[0]; n];
        }
        if combination.len() != n || combination.iter().any(|m| !options.contains(m)) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-mana-combination",
                    card = crate::error::object_name(s, source),
                    count = n
                ),
            });
        }
    }
    // Rule 106.1a: "two mana of different colors": those the payment names; if
    // it names none, they're asked for as the ability resolves.
    if let Some(crate::effect::ManaProduce::DifferentColors { options, counts }) =
        ability.effect.mana_produced()
    {
        // Rule 106.12b: as above.
        if !s.replaced_mana_choices(player, source, ability).is_empty() {
            combination = crate::effect::different_colors(options, counts)
                .into_iter()
                .next()
                .unwrap_or_default();
        }
        if !combination.is_empty()
            && !crate::effect::is_of_different_colors(&combination, options, counts)
        {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-mana-different-colors",
                    card = crate::error::object_name(s, source),
                    count = counts.iter().sum::<u32>()
                ),
            });
        }
    }
    // "Add {B} or {R}" / "one mana of any color" needs the player's
    // choice. Rule 106.7: "any color that [a land an opponent controls]
    // could produce" offers what those permanents could produce right now;
    // with nothing to offer, the ability adds no mana (106.5) and needs no
    // choice.
    let paid = objects_paying(s, player, source, ability, Some(payment));
    let options = s.mana_choices_for(player, source, ability, &paid);
    if !options.is_empty() && !choice.is_some_and(|m| options.contains(&m)) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-mana-choice",
                card = crate::error::object_name(s, source),
                kinds = crate::queries::describe::or_list(
                    &options.iter().map(|m| m.to_string()).collect::<Vec<_>>()
                )
            ),
        });
    }
    // Rule 106.12a: "add one mana of any type that land produced" after a
    // land that produced several types needs its controller's choice among
    // them, given with the land's activation.
    let types = triggered_type_choices(s, source, ability, player, &combination);
    if !types.is_empty() && !choice.is_some_and(|m| types.contains(&m)) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-triggered-mana-choice",
                kinds = crate::queries::describe::or_list(
                    &types.iter().map(|m| m.to_string()).collect::<Vec<_>>()
                )
            ),
        });
    }
    Ok(combination)
}

/// Rules 106.12a / 605.3b: the types `player` chooses among for the
/// triggered mana abilities that add "one mana of any type that land
/// produced", as `ability` of `source` is activated: the several types it
/// will produce (`combination`: the colors chosen for its own mana). Empty
/// when no such ability triggers or it produces only one type.
pub(crate) fn triggered_type_choices(
    s: &GameState,
    source: ObjectId,
    ability: &ActivatedAbility,
    player: PlayerId,
    combination: &[ManaType],
) -> Vec<ManaType> {
    use crate::effect::ManaProduce;
    if !ability.costs.contains(&Cost::Tap) {
        return vec![];
    }
    let kinds = match ability.effect.mana_produced() {
        Some(ManaProduce::Fixed(kinds)) => kinds.clone(),
        Some(ManaProduce::AnyCombination { .. } | ManaProduce::DifferentColors { .. }) => {
            combination.to_vec()
        }
        Some(each @ ManaProduce::EachColorAmong(_)) => {
            let mut kinds = vec![];
            if let Some(o) = s.object(source) {
                s.types_produced(each, o, &mut vec![], &mut kinds);
            }
            kinds.sort();
            kinds.dedup();
            kinds
        }
        // The rest produce one type.
        _ => return vec![],
    };
    // 106.12b: the mana it produces, replaced: all of one type after an
    // effect that changes its type.
    let mut types: Vec<ManaType> =
        crate::engine::replacement::possible_replaced_mana(s, source, player, true, kinds)
            .into_iter()
            .filter(|mana| mana.iter().any(|m| *m != mana[0]))
            .flatten()
            .collect();
    types.sort();
    types.dedup();
    if types.is_empty() {
        return types;
    }
    let asks = s.trigger_sources().any(|src| {
        s.ability_list(src.id).iter().any(|a| {
            matches!(a, Ability::Triggered(t)
            if triggers::triggers_on_tapping(s, t, src.id, src.controller, source, player, &types)
            && match t.effect.mana_produced() {
                Some(ManaProduce::OneOfTypesProduced) => true,
                // With no mana to add, there is no type to choose.
                Some(ManaProduce::AnyOfTypesProduced { count }) => {
                    let mut ctx = ResolutionContext::new(src.controller, src.id);
                    ctx.roles = crate::state::Roles {
                        object: Some(Target::Object(source)),
                        player: Some(player),
                        other: None,
                    };
                    crate::engine::resolve::amount(s, &ctx, count) > 0
                }
                _ => false,
            })
        })
    });
    if asks { types } else { vec![] }
}

/// Rules 106.12 / 106.12b: the mana `ability` of `source` makes as `player`
/// taps it for mana, with the type (`choice`) and colors (`combination`)
/// chosen for it, as far as it's known before it resolves; empty when it
/// has no {T} in its cost.
fn mana_made_by_tapping(
    s: &GameState,
    source: ObjectId,
    ability: &ActivatedAbility,
    player: PlayerId,
    choice: Option<ManaType>,
    combination: &[ManaType],
) -> Vec<ManaType> {
    use crate::effect::ManaProduce;
    if !ability.mana_ability || !ability.costs.contains(&Cost::Tap) {
        return vec![];
    }
    if !s.replaced_mana_choices(player, source, ability).is_empty() {
        return choice.into_iter().collect();
    }
    let kinds = match ability.effect.mana_produced() {
        Some(ManaProduce::Fixed(kinds)) => kinds.clone(),
        Some(ManaProduce::AnyCombination { .. } | ManaProduce::DifferentColors { .. }) => {
            combination.to_vec()
        }
        Some(
            ManaProduce::Choice { .. }
            | ManaProduce::ChoiceCounted { .. }
            | ManaProduce::ChoiceOrChosenColor { .. }
            | ManaProduce::CircledColors
            | ManaProduce::CouldProduce { .. },
        ) => choice.into_iter().collect(),
        // (As many as there are, counted as it resolves: any.)
        Some(ManaProduce::Per { mana, .. }) => vec![*mana],
        Some(other) => {
            let mut kinds = vec![];
            if let Some(o) = s.object(source) {
                s.types_produced(other, o, &mut vec![], &mut kinds);
            }
            kinds
        }
        None => vec![],
    };
    crate::engine::replacement::possible_replaced_mana(s, source, player, true, kinds)
        .pop_first()
        .unwrap_or_default()
}

/// Rules 605.3b / 605.4a: what the triggered mana abilities ask for as
/// `player` activates `ability` of `source`, with the type and colors
/// chosen for its own mana (`triggers::triggered_mana_asked`).
pub(crate) fn triggered_mana_asked(
    s: &GameState,
    source: ObjectId,
    ability: &ActivatedAbility,
    player: PlayerId,
    choice: Option<ManaType>,
    combination: &[ManaType],
) -> Vec<(ObjectId, Vec<ManaType>)> {
    let made = mana_made_by_tapping(s, source, ability, player, choice, combination);
    // Rule 106.12a: one that makes no mana triggers nothing.
    if made.is_empty() {
        return vec![];
    }
    triggers::triggered_mana_asked(s, source, player, &made)
}

/// Rules 605.1b / 605.4a: the permanents whose triggered mana ability says
/// `source`'s controller "may add" mana as `ability` taps it for mana: each
/// adds it unless declined (`AdditionalCost::DeclineTriggeredMana`).
pub(crate) fn optional_triggered_mana(
    s: &GameState,
    source: ObjectId,
    ability: &ActivatedAbility,
) -> Vec<ObjectId> {
    if !ability.mana_ability || !ability.costs.contains(&Cost::Tap) {
        return vec![];
    }
    let Some(player) = s.object(source).map(|o| o.controller) else {
        return vec![];
    };
    let _layers = s.layer_session();
    s.trigger_sources()
        .filter(|src| {
            s.ability_list(src.id).iter().any(|a| {
                matches!(a, Ability::Triggered(t)
                if triggers::may_add_mana(&t.effect)
                    && triggers::triggers_on_tapping(
                        s,
                        t,
                        src.id,
                        src.controller,
                        source,
                        player,
                        &ManaType::ALL,
                    ))
            })
        })
        .map(|src| src.id)
        .collect()
}

/// "[Player] plays that card if able. While doing so, the player can
/// activate mana abilities only if they're from [these] and only if mana
/// they produce is spent to [play it]": those sources, while `player` is
/// playing it.
pub(crate) fn forced_play_mana(
    s: &GameState,
    player: PlayerId,
) -> Option<&crate::target::ObjectFilter> {
    match &s.pending {
        Some(crate::state::Decision::EffectChoice {
            player: p,
            choice: crate::state::EffectChoice::CastIfAble { mana_from, .. },
        }) if *p == player => mana_from.as_ref(),
        _ => None,
    }
}

/// How much of the mana in `player`'s pool each source named in the payment
/// produced, before and after a cost is paid, to tell what's left unspent.
pub(crate) fn mana_left_from(s: &GameState, player: PlayerId, payment: &Payment) -> Vec<usize> {
    payment
        .mana_sources
        .iter()
        .map(|m| {
            s.player(player)
                .mana_pool
                .units
                .iter()
                .filter(|u| u.source == Some(m.source))
                .count()
        })
        .collect()
}

/// Rule 601.2g: activates the mana abilities named in the payment, adding
/// their mana to the pool (rule 118.2: a mana payment is a chance to
/// activate them; 118.3c: only those the player lists).
pub(crate) fn activate_mana_sources(
    s: &mut GameState,
    player: PlayerId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    activate_mana_sources_paying(s, player, payment, false, false)
}

/// `activate_mana_sources` while paying for a spell or ability on the
/// stack, or as one resolves (`on_stack`): then no mana ability that may
/// be activated only as a sorcery can be (rule 602.5d).
pub(crate) fn activate_mana_sources_on_stack(
    s: &mut GameState,
    player: PlayerId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    activate_mana_sources_paying(s, player, payment, false, true)
}

/// `activate_mana_sources` while paying for an ability; `exhaust_begun`:
/// it's an exhaust ability, so its player has begun to activate an
/// exhaust ability (rule 702.177b); `on_stack`: what's paid for is on the
/// stack (601.2a, 602.2a) or resolving.
///
/// Each source is activated like any mana ability (605.3a), paid for with
/// what its `ManaSource::costs` name and the mana in the pool as it stands,
/// one after another and before the payment's other costs (601.2g-h): what
/// one of them gave up pays for nothing else (118.3).
fn activate_mana_sources_paying(
    s: &mut GameState,
    player: PlayerId,
    payment: &Payment,
    exhaust_begun: bool,
    on_stack: bool,
) -> Result<(), InvalidAction> {
    if payment.mana_sources.is_empty() {
        return Ok(());
    }
    // The objects to pay with, named while they're all there: refused by
    // name once a mana ability's cost has taken them.
    let names: Vec<(ObjectId, crate::i18n::Arg)> = payment
        .mana_sources
        .iter()
        .flat_map(|m| m.costs.iter().flat_map(objects_paid).chain([m.source]))
        .chain(payment.additional.iter().flat_map(objects_paid))
        .filter(|id| s.object(*id).is_some())
        .map(|id| (id, crate::error::object_name(s, id)))
        .collect();
    let still_there = |s: &GameState, ids: &[ObjectId]| match names
        .iter()
        .find(|(id, _)| ids.contains(id) && s.object(*id).is_none())
    {
        Some((_, name)) => Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-gone-for-mana", card = name.clone()),
        }),
        None => Ok(()),
    };
    // Rule 702.177b: an exhaust mana ability activated earlier in this
    // payment has begun one too.
    let mut exhaust_begun = exhaust_begun;
    // Rule 101.2: what their costs do isn't caused by what is resolving
    // while they're activated ("you may pay {2}").
    let resolving = s.resolving.take();
    for src in &payment.mana_sources {
        let paid_with: Vec<ObjectId> = src.costs.iter().flat_map(objects_paid).collect();
        still_there(s, &paid_with)?;
        still_there(s, &[src.source])?;
        if let Some(from) = forced_play_mana(s, player)
            && !targets::object_matches(s, from, src.source, Asker::new(player, None))
        {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-mana-only-from",
                    what = crate::queries::describe::describe_filter_plural(from)
                ),
            });
        }
        let ability = activated_ability(s, player, src.source, src.ability)?;
        if !ability.mana_ability {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-not-mana-ability",
                    index = src.ability,
                    card = crate::error::object_name(s, src.source)
                ),
            });
        }
        // Rules 602.5e / 605.3a: "activate only as an instant": only with
        // priority, not while paying a cost.
        if ability.only_as_instant {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-mana-ability-not-now",
                    card = crate::error::object_name(s, src.source)
                ),
            });
        }
        // Its costs are named with it; its choices (605.3b: the colors, X,
        // a player) with the whole payment, by source and ability.
        if src
            .costs
            .iter()
            .any(|c| mana_ability_choice_of(c).is_some())
        {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-ability-cost-extras"),
            });
        }
        let additional = payment
            .additional
            .iter()
            .filter(|c| mana_ability_choice_of(c) == Some(src.source))
            .chain(&src.costs)
            .cloned()
            .collect();
        activate_ability_through(
            s,
            player,
            src.source,
            src.ability,
            vec![],
            &Payment {
                additional,
                phyrexian_life: src.life,
                ..Payment::default()
            },
            src.mana_choice,
            // Rules 107.3a / 605.3b: the X chosen for its cost.
            mana_ability_x(payment, src.source, src.ability),
            None,
            ActivationThrough::WhilePaying {
                exhaust_begun,
                on_stack,
            },
        )?;
        exhaust_begun |= ability.exhaust;
    }
    s.resolving = resolving;
    let paid_with: Vec<ObjectId> = payment.additional.iter().flat_map(objects_paid).collect();
    still_there(s, &paid_with)
}

/// Rules 116.2 / 118.3: a special action is taken with `object` (exiled,
/// turned face up, unlocked) once its cost is paid, so a mana ability that
/// paid for it can't have taken that object.
pub(crate) fn check_not_given_up(s: &GameState, object: ObjectId) -> Result<(), InvalidAction> {
    if s.object(object).is_some() {
        return Ok(());
    }
    Err(InvalidAction::CannotPayCost {
        reason: crate::i18n::msg!(
            "errors-gone-for-mana",
            card = crate::error::object_name(s, object)
        ),
    })
}

/// Rule 605.3b: for an entry that isn't a cost but a choice made as a mana
/// ability is activated, the ability's source.
pub(crate) fn mana_ability_choice_of(cost: &AdditionalCost) -> Option<ObjectId> {
    match cost {
        AdditionalCost::ManaCombination { source, .. }
        | AdditionalCost::OwnManaChoice { source, .. }
        | AdditionalCost::DeclineTriggeredMana { source, .. }
        | AdditionalCost::TriggeredManaChoice { source, .. }
        | AdditionalCost::ManaAbilityX { source, .. }
        | AdditionalCost::ManaAbilityPlayer { source, .. }
        | AdditionalCost::ManaAbilityChoice { source, .. } => Some(*source),
        _ => None,
    }
}

/// Rules 605.3b / 106.12: a mana ability resolves at once. One with {T} in
/// its cost taps its permanent "for mana": replacement effects on that
/// modify the mana it produces as it resolves (106.12b, in the effect), and
/// abilities that trigger on it (106.12a) are triggered mana abilities
/// (605.1b) that resolve right after it, also without the stack.
#[allow(clippy::too_many_arguments)]
fn resolve_mana_ability(
    s: &mut GameState,
    player: PlayerId,
    source: ObjectId,
    index: usize,
    ability: &ActivatedAbility,
    mana_choice: Option<ManaType>,
    combination: Vec<ManaType>,
    x: u32,
    chosen_player: Option<PlayerId>,
    chosen_objects: Vec<ObjectId>,
    own_choice: Option<ManaType>,
    triggered_choices: TriggeredManaChoices,
    paid_for_cost: Vec<ObjectId>,
) {
    // Rule 109.4a: the player activating a mana ability controls it.
    let mut ctx = ResolutionContext::new(player, source);
    ctx.ability_index = Some(index);
    ctx.ability_identity = Some(s.ability_identity(source, index));
    // Rule 107.3a: X as chosen for its cost.
    ctx.x = x;
    // Rules 605.3b / 608.2h: the objects that paid its cost ("the
    // sacrificed artifact's mana value"), as they last existed.
    ctx.paid_for_cost = paid_for_cost;
    // Rule 106.12b: the same type for a replacement effect that has its
    // player choose, unless the ability's own choice was named apart.
    ctx.mana_choice = mana_choice;
    ctx.replaced_mana_choice = mana_choice;
    ctx.mana_combination = combination;
    ctx.mana_player = chosen_player;
    // Rule 605.3b: its choice of objects, made with the activation.
    ctx.mana_chosen = Some(chosen_objects);
    ctx.tapped_for_mana = ability.costs.contains(&Cost::Tap);
    ctx.granted_by = ability.granted_by;
    if own_choice.is_some() {
        ctx.mana_choice = own_choice;
    }
    // Rule 605.3b: what it asks as it resolves ("unless any player pays
    // {1}") is asked now.
    let done = execute(s, &ability.effect, &ctx);
    mana_ability_resolved(s, &done, index, mana_choice, &triggered_choices);
}

/// Once the mana ability `index` of `done.source` has resolved, as `done`
/// says (rules 608.2p, 106.12a).
fn mana_ability_resolved(
    s: &mut GameState,
    done: &ResolutionContext,
    index: usize,
    mana_choice: Option<ManaType>,
    triggered_choices: &TriggeredManaChoices,
) {
    let (source, player) = (done.source, done.controller);
    let identity = Some(s.ability_identity(source, index));
    // Rule 608.2p: abilities that trigger on it resolving trigger now,
    // knowing how much mana it produced.
    triggers::fire(
        s,
        crate::event::GameEvent::ManaAbilityResolved {
            source,
            amount: done.mana_produced.len() as i32,
            index: Some(index),
            identity,
        },
    );
    // Rule 106.12a: it triggers when the ability resolves and produces mana,
    // also when its cost sacrificed the permanent as it tapped it (a
    // Treasure): the ability exists apart from its source, whose last
    // known information then stands for it (113.7a).
    let was_permanent = s.object(source).is_some_and(|o| o.is_on_battlefield())
        || s.last_known
            .get(&source)
            .is_some_and(|o| o.zone == Zone::Battlefield);
    if !done.mana_produced.is_empty() && was_permanent {
        triggers::made_mana(
            s,
            source,
            // "Choose a player. That player adds ...".
            done.mana_player.unwrap_or(player),
            &done.mana_produced,
            done.tapped_for_mana.then_some(player),
            mana_choice,
            triggered_choices,
        );
    }
}

/// Rules 605.3b / 605.4a: the choices for the triggered mana abilities that
/// trigger as a permanent is tapped for mana, made with its activation.
#[derive(Clone, Debug, Default)]
pub(crate) struct TriggeredManaChoices {
    /// The mana chosen, in order (`AdditionalCost::TriggeredManaChoice`).
    pub mana: Vec<ManaType>,
    /// The permanents whose "may add" is declined
    /// (`AdditionalCost::DeclineTriggeredMana`).
    pub declined: Vec<ObjectId>,
}

/// Rules 106.1a / 605.3b: the mana the payment names for the triggered mana
/// abilities that trigger as `source` is tapped for mana.
fn triggered_mana_choices(payment: &Payment, source: ObjectId) -> TriggeredManaChoices {
    TriggeredManaChoices {
        mana: triggered_mana_named(payment, source),
        declined: payment
            .additional
            .iter()
            .filter_map(|c| match c {
                AdditionalCost::DeclineTriggeredMana { source: s, by } if *s == source => Some(*by),
                _ => None,
            })
            .collect(),
    }
}

fn triggered_mana_named(payment: &Payment, source: ObjectId) -> Vec<ManaType> {
    payment
        .additional
        .iter()
        .find_map(|c| match c {
            AdditionalCost::TriggeredManaChoice { source: s, mana } if *s == source => {
                Some(mana.clone())
            }
            _ => None,
        })
        .unwrap_or_default()
}

/// Rules 605.3b / 106.12b: the ability's own choice of mana where a
/// replacement effect's is `mana_choice` (`GameState::own_mana_choices`):
/// the one the payment names, else the type making the most mana.
fn own_mana_choice(
    s: &GameState,
    player: PlayerId,
    payment: &Payment,
    source: ObjectId,
    index: usize,
    ability: &ActivatedAbility,
) -> Result<Option<ManaType>, InvalidAction> {
    let _layers = s.layer_session();
    let options = s.own_mana_choices(player, source, ability);
    let named = payment.additional.iter().find_map(|c| match c {
        AdditionalCost::OwnManaChoice {
            source: s,
            ability: a,
            mana,
        } if *s == source && *a == index => Some(*mana),
        _ => None,
    });
    match named {
        None => Ok(options.first().copied()),
        Some(m) if options.contains(&m) => Ok(Some(m)),
        Some(_) => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-mana-choice",
                card = crate::error::object_name(s, source),
                kinds = crate::queries::describe::or_list(
                    &options.iter().map(|m| m.to_string()).collect::<Vec<_>>()
                )
            ),
        }),
    }
}

/// Rules 605.3a / 106.4: the player the payment names for a mana ability
/// of `source` that adds mana for a chosen player (none: its controller).
/// It must be a player in the game, and the ability must choose one.
fn mana_ability_player(
    s: &GameState,
    payment: &Payment,
    source: ObjectId,
    ability: usize,
) -> Result<Option<PlayerId>, InvalidAction> {
    let Some(player) = payment.additional.iter().find_map(|c| match c {
        AdditionalCost::ManaAbilityPlayer {
            source: s,
            ability: a,
            player,
        } if *s == source && *a == ability => Some(*player),
        _ => None,
    }) else {
        return Ok(None);
    };
    let chooses = s
        .ability_list(source)
        .get(ability)
        .is_some_and(|a| matches!(a, Ability::Activated(a) if chooses_mana_player(a)));
    if !chooses || !s.players_in_game().any(|p| p == player) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-mana-player-choice"),
        });
    }
    Ok(Some(player))
}

/// Rules 605.3a / 106.4: the mana a mana ability `player` activates adds,
/// when it adds it for another player, who chooses it ("that player adds one
/// mana of any color they choose"): they're asked, and the action can't
/// already name it. Else the choice the action names.
fn mana_chosen(
    s: &mut GameState,
    payment: &Payment,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    named: Option<ManaType>,
) -> Result<Option<ManaType>, InvalidAction> {
    let Some(chooser) = mana_ability_player(s, payment, source, ability)?.filter(|p| *p != player)
    else {
        return Ok(named);
    };
    let options = match s.ability_list(source).get(ability) {
        Some(Ability::Activated(a)) => s.mana_choices_of_ability(player, source, a),
        _ => vec![],
    };
    if options.len() < 2 {
        return Ok(named);
    }
    if named.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-chosen-player-chooses-mana"),
        });
    }
    let question = Decision::ChooseManaForChosenPlayer {
        player: chooser,
        activator: player,
        source,
        ability,
        options: options.clone(),
    };
    let chosen = ask(s, question, Shown::BeforeTheAction, |_, answer| {
        option_of(&options, answer)
    });
    // (Any, until they have.)
    Ok(chosen.or(options.first().copied()))
}

/// Rule 605.3b: the objects the payment names for the choice a mana
/// ability of `source` makes as it resolves (its `Effect::ChooseObjects`):
/// each one it could choose, different, no more than it chooses, and as
/// many as it must; none named, none chosen (when it may choose none).
fn mana_ability_choice(
    s: &GameState,
    payment: &Payment,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    activated: &ActivatedAbility,
) -> Result<Vec<ObjectId>, InvalidAction> {
    let named = payment.additional.iter().find_map(|c| match c {
        AdditionalCost::ManaAbilityChoice {
            source: s,
            ability: a,
            objects,
        } if *s == source && *a == ability => Some(objects.clone()),
        _ => None,
    });
    let bad = || InvalidAction::InvalidChoice {
        reason: crate::i18n::msg!("errors-no-mana-object-choice"),
    };
    let Some(Effect::ChooseObjects {
        filter,
        count,
        up_to,
        ..
    }) = mana_ability_choose(activated)
    else {
        return match named {
            Some(_) => Err(bad()),
            None => Ok(vec![]),
        };
    };
    let named = named.unwrap_or_default();
    let candidates = s.objects_matching(filter, player, Some(source));
    let count = s.evaluate_amount(count, player, Some(source)).max(0) as usize;
    let must = if *up_to {
        0
    } else {
        count.min(candidates.len())
    };
    let distinct = named
        .iter()
        .enumerate()
        .all(|(i, id)| !named[..i].contains(id));
    if !distinct
        || named.len() > count
        || named.len() < must
        || named.iter().any(|id| !candidates.contains(id))
    {
        return Err(bad());
    }
    Ok(named)
}

/// Rule 605.3b: the choice of objects a mana ability makes as it resolves,
/// if it makes one.
pub(crate) fn mana_ability_choose(ability: &ActivatedAbility) -> Option<&Effect> {
    fn find(effect: &Effect) -> Option<&Effect> {
        match effect {
            Effect::Sequence(effects) => effects.iter().find_map(find),
            e @ Effect::ChooseObjects { .. } => Some(e),
            _ => None,
        }
    }
    if ability.mana_ability {
        find(&ability.effect)
    } else {
        None
    }
}

/// Whether this is a mana ability whose mana goes to a player its
/// controller chooses (`PlayerRef::ChosenForManaAbility`, rule 106.4).
pub(crate) fn chooses_mana_player(ability: &ActivatedAbility) -> bool {
    fn names(effect: &Effect) -> bool {
        match effect {
            Effect::Sequence(effects) => effects.iter().any(names),
            Effect::ForEachPlayer { players, .. } => {
                *players == crate::effect::PlayerRef::ChosenForManaAbility
            }
            _ => false,
        }
    }
    ability.mana_ability && names(&ability.effect)
}

/// Rules 107.3a / 605.3b: the X the payment names for the cost of a mana
/// ability of `source` activated while paying (0 if none).
fn mana_ability_x(payment: &Payment, source: ObjectId, ability: usize) -> u32 {
    payment
        .additional
        .iter()
        .find_map(|c| match c {
            AdditionalCost::ManaAbilityX {
                source: s,
                ability: a,
                x,
            } if *s == source && *a == ability => Some(*x),
            _ => None,
        })
        .unwrap_or(0)
}

/// Rules 106.1a / 605.3b: the colors the payment names for an "any
/// combination of colors" mana ability of `source`.
fn mana_combination(payment: &Payment, source: ObjectId, ability: usize) -> Vec<ManaType> {
    payment
        .additional
        .iter()
        .find_map(|c| match c {
            AdditionalCost::ManaCombination {
                source: s,
                ability: a,
                mana,
            } if *s == source && *a == ability => Some(mana.clone()),
            _ => None,
        })
        .unwrap_or_default()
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
fn reduce_activation_cost(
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
fn next_spell_permission(ability: &Ability) -> bool {
    matches!(
        ability,
        Ability::Static(
            StaticAbility::CastWithoutPayingManaCost { .. }
                | StaticAbility::CastAsThoughFlash { .. }
                | StaticAbility::SpellAlternativeCost { .. }
        )
    )
}

fn granted_to_spell(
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
fn exiled_from_graveyards_since(s: &GameState, since: usize) -> Vec<ObjectId> {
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
fn being_cast(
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
fn granted_to_cast_spell(s: &GameState, spell: ObjectId, player: PlayerId) -> Vec<Ability> {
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
fn cost_statics<'a>(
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
fn all_active_statics(s: &GameState) -> Vec<(ActiveStatics, PlayerId, ObjectId)> {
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
fn declared_costs(payment: &Payment) -> crate::object::CostsPaid {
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
fn with_declared_costs<T>(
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
fn more_modes_as_proposed(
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
fn cost_names_object(cost: &AdditionalCost, object: ObjectId) -> bool {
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
fn allowed_alternative_cost(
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
fn one_of_named(payment: &Payment) -> Vec<usize> {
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
fn add_or_pay_mana(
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
fn total_cost(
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
fn targeting_life_costs(s: &GameState, player: PlayerId, targets: &[Target]) -> Vec<Cost> {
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

/// Rules 601.2h / 106.3: the sources of the mana `spent`, each as it is
/// now or, if it has left the battlefield (sacrificed for the mana), as it
/// last existed there (113.7a / 608.2h).
fn mana_spent_from(s: &GameState, spent: &[ManaUnit]) -> Vec<crate::object::ManaSpentFrom> {
    let _layers = s.layer_session();
    let mut out: Vec<crate::object::ManaSpentFrom> = vec![];
    for source in spent.iter().filter_map(|u| u.source) {
        if let Some(entry) = out.iter_mut().find(|e| e.source == source) {
            entry.amount += 1;
            continue;
        }
        let as_spent = match s.object(source) {
            Some(o) => s
                .characteristics_arc(source)
                .map(|card| (card, o.controller)),
            None => s
                .last_known
                .get(&source)
                .map(|o| (o.card.clone(), o.controller)),
        };
        if let Some((card, controller)) = as_spent {
            out.push(crate::object::ManaSpentFrom {
                source,
                as_spent: crate::event::LastKnown::new(card.clone(), controller, card.is_token),
                amount: 1,
            });
        }
    }
    out
}

/// Why a card may be cast from where it is (rule 601.3).
struct CastFrom {
    from_hand: bool,
    /// An effect's permission (`GameState::play_permissions`) is what lets it
    /// be cast; its terms apply only then.
    by_permission: bool,
    /// That permission's group (`PlayPermission::group`).
    permission_group: Option<u64>,
    /// A static ability allowing it ("you may cast ... from ...").
    by_static: Option<StaticPlay>,
    /// Rules 601.3 / 118.8: additional costs the way it's cast asks for
    /// ("you may cast this card from your graveyard by discarding a card in
    /// addition to paying its other costs", or a static permission's).
    permission_costs: Vec<Cost>,
    /// The static ability letting it be cast says "if a spell cast this way
    /// would be put into a graveyard, exile it instead" (614.1a).
    exiled_by_static: bool,
    /// The keyword it's cast with exiles it whenever it would leave the
    /// stack (jump-start, 702.133a).
    exiled_leaving_stack: bool,
    /// Rule 601.3: the type it's cast as, by a "permanent spell of each
    /// permanent type" permission (`by_static`) or a resolved effect's "for
    /// each nonland card type, ... a spell of that type".
    permanent_type: Option<crate::card::CardType>,
    /// The card's own ability is what lets it be cast
    /// (`GameObject::cast_by_its_permission`).
    by_its_permission: bool,
}

/// Rules 118.9 / 601.3: whether a static ability lets `player` cast
/// `card` (with characteristics `def`, being cast from `zone`) without
/// paying its mana cost, without itself letting it be cast from that zone
/// (`StaticAbility::CastWithoutPayingManaCost`), or "the next [filter]
/// spell you cast this turn" gets that ability as it's cast (611.2f,
/// `Effect::NextSpellThisTurn`). The spell is judged as proposed (601.3b).
pub(crate) fn may_cast_without_paying(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    zone: Zone,
) -> bool {
    let free = |st: &StaticAbility| matches!(st, StaticAbility::CastWithoutPayingManaCost { .. });
    if s.next_spell_effects.is_empty() && !s.could_have_static(free) {
        return false;
    }
    let _layers = s.layer_session();
    let as_cast = |f: &ObjectFilter, chooser: PlayerId, source: Option<ObjectId>| {
        targets::matches_as_cast(s, f, def, player, card, zone, Asker::new(chooser, source))
    };
    let by_static = s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(&st, StaticAbility::CastWithoutPayingManaCost { spells, casters, .. }
                if GameState::who_ok(*casters, player, src.controller)
                    && as_cast(spells, src.controller, Some(src.id)))
        })
    });
    // Rule 611.2f: each matching "next spell" effect applies to this spell.
    let next = s
        .next_spell_effects
        .iter()
        .filter(|(p, f, _)| *p == player && as_cast(f, player, None))
        .any(|(_, _, a)| {
            matches!(a, Ability::Static(StaticAbility::CastWithoutPayingManaCost { spells, .. })
                if as_cast(spells, player, None))
        });
    by_static || next
}

/// Rules 601.3 / 113.6f: the card's own ability lets `player` cast it from
/// the zone it's in ("you may cast this card from your graveyard [by
/// [costs] in addition to paying its other costs]", "from exile", "if
/// [condition]"): the costs it asks for (118.8). The card's abilities as
/// they are now (613.1f: an effect may have given it the ability, "creature
/// cards in your graveyard gain 'You may cast this card from your
/// graveyard'"); from exile only face up.
fn own_permission(s: &GameState, player: PlayerId, obj: &GameObject) -> Option<Vec<Cost>> {
    use crate::target::FilterZone;
    let zone = match obj.zone {
        Zone::Graveyard(_) if s.in_graveyard_to_play_from(player, obj.zone) => {
            FilterZone::Graveyard
        }
        Zone::Exile if obj.owner == player && !obj.face_down && !obj.turned_up_to_play => {
            FilterZone::Exile
        }
        Zone::Command if obj.owner == player => FilterZone::Command,
        _ => return None,
    };
    s.ability_list(obj.id).iter().find_map(|a| match a {
        Ability::MayCastThisFrom(z) if *z == zone => Some(vec![]),
        _ if zone != FilterZone::Graveyard => None,
        Ability::CastFromGraveyardWithCosts(costs) => Some(costs.clone()),
        // "You may cast this card from your graveyard if [condition]".
        Ability::CastFromGraveyardIf(condition)
            if condition_holds(s, condition, player, Some(obj.id), false) =>
        {
            Some(vec![])
        }
        _ => None,
    })
}

/// For `how_far`: whether `card` (`def` as proposed) may be cast from where
/// it is for the cost `payment` names, `refused` being why `cast_from` won't
/// have it now: also at another time (a plotted card outside a main phase,
/// 702.170d), or if the condition of what lets it were met.
fn lets_it_be_cast(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    payment: &Payment,
    refused: Option<&InvalidAction>,
) -> bool {
    let another_time = match refused {
        None | Some(InvalidAction::SorceryTiming) => true,
        Some(InvalidAction::WrongZone { .. }) if payment.alternative.is_none() => {
            let on_its_own = s.object(card).is_some_and(|o| {
                s.in_graveyard_to_play_from(player, o.zone)
                    && s.ability_list(card)
                        .iter()
                        .any(|a| matches!(a, Ability::CastFromGraveyardIf(_)))
            });
            on_its_own
                || s.permissions_to_play(player, card)
                    .any(|p| p.has_begun(s) && p.condition.is_some() && !p.free)
        }
        Some(_) => false,
    };
    // Rule 118.9: the keyword whose cost it is, on this card.
    another_time
        && match payment.alternative {
            None
            | Some(
                AlternativeCost::WithoutPayingManaCost
                | AlternativeCost::LifeEqualToManaValue
                | AlternativeCost::WaterbendManaValue,
            ) => true,
            Some(alternative) => crate::mechanics::alternative_cost(
                s,
                player,
                card,
                &abilities_as_cast(s, def, card, player),
                def,
                alternative,
                None,
            )
            .is_ok(),
        }
}

/// Rule 101.2: `player` has "you can't play cards from your hand"
/// (`StaticAbility::CantPlayFromHand`).
fn cant_play_from_hand(s: &GameState, player: PlayerId) -> bool {
    s.player_has(player, |st| matches!(st, StaticAbility::CantPlayFromHand))
}

/// Rules 601.3 / 118.9: whether `player` may cast `card` from the zone
/// it's in now for `alternative` (an alternative cost applies wherever the
/// card may be cast, and some let it be cast from elsewhere: 702.34a
/// flashback, 702.138a escape), or for its mana cost with `None`: only
/// where it is, not whether its costs can be paid; what casting it refuses
/// as the wrong zone.
pub(crate) fn may_cast_from_its_zone(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    alternative: Option<AlternativeCost>,
) -> bool {
    let payment = Payment {
        alternative,
        ..Payment::default()
    };
    !matches!(
        cast_from(s, player, card, 0, &payment, None),
        Err(InvalidAction::WrongZone { .. })
    )
}

/// Rule 601.3: a card may be cast from a zone other than its owner's hand
/// only if an effect allows it: a play permission (with its condition, if
/// any), flashback (702.34a), a static ability, "cast this from your
/// graveyard by [costs]", or another keyword or designation (plot
/// 702.170d, warp 702.185a, mayhem 702.187b, airbend 701.65a, foretell
/// 702.143a, ...). Also checks that "without paying its mana cost" (118.9)
/// is allowed, and that a permission requiring "pay life equal to its mana
/// value rather than pay its mana cost" (118.9b) is followed.
fn cast_from(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    x: u32,
    payment: &Payment,
    permanent_type: Option<crate::card::CardType>,
) -> Result<CastFrom, InvalidAction> {
    let _layers = s.layer_session();
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let zone = obj.zone;
    // "Players can't cast spells from [zone]" (a restriction beats any
    // permission, rule 101.2). Rule 601.3e: judged by the spell it would
    // be: an Adventure, an Omen or a back face is already the card's face
    // here; one cast face down has the face-down characteristics (708.4),
    // not those of a card exiled face down (406.3a).
    let as_spell = match obj.face_down_as {
        Some(_) => Some(obj.copiable_values()),
        None => s.characteristics_arc(card),
    };
    let forbidden = as_spell.is_some_and(|as_spell| {
        s.static_sources().any(|o| {
            s.active_statics(o).iter().any(|st| {
                matches!(st, StaticAbility::CantCastFrom { filter, casters }
                    if GameState::who_ok(*casters, player, o.controller) && targets::object_matches_as(s, filter, card, &as_spell, Asker::new(o.controller, Some(o.id))))
            })
        })
    });
    if forbidden {
        return Err(InvalidAction::WrongZone { object: card });
    }
    let from_hand = zone == Zone::Hand(player);
    // Rules 601.2a / 101.2: "you can't play cards from your hand".
    if from_hand && cant_play_from_hand(s, player) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    // Keywords and designations letting it be cast from here: flashback
    // (702.34a), plot (702.170d), a prepared permanent's prepare spell
    // (723.3c), warp, mayhem, airbend, foretell.
    let mechanic = crate::mechanics::cast_permission(s, player, obj, payment)?;
    // Rule 601.3: the player may have named which of the effects letting
    // them cast it they cast it by (the card itself, for its own ability).
    let named = s.named_permission(card);
    let mechanic = match named {
        Some(source) if source != card && mechanic.is_some() => {
            // One that lets it be cast whatever is paid is set aside; a cost
            // that is its own way to cast it (flashback, 702.34a) isn't paid
            // by another's permission.
            let any_payment = Payment::default();
            let whatever_is_paid = payment.alternative
                == Some(AlternativeCost::WithoutPayingManaCost)
                || crate::mechanics::cast_permission(s, player, obj, &any_payment)?.is_some();
            if !whatever_is_paid {
                return Err(not_permitted_by(s, card, named));
            }
            None
        }
        _ => mechanic,
    };
    // Rule 608.2g: a card offered by the resolving effect is cast by it
    // (on its terms alone) even from the hand.
    let offered_now = matches!(
        &s.pending,
        Some(crate::state::Decision::EffectChoice {
            choice: crate::state::EffectChoice::CastIfAble { card: c, or, .. },
            ..
        }) if *c == card || or.contains(&card)
    ) || matches!(
        &s.pending,
        Some(crate::state::Decision::EffectChoice {
            choice: crate::state::EffectChoice::CastAnyOf { cards, .. },
            ..
        }) if cards.contains(&card)
    );
    // Rule 601.2a: from the hand, unless another permission was named.
    let by_rule = from_hand && named.is_none() && !offered_now;
    // Rules 601.3 / 118.9: of the static abilities letting `player` cast
    // it from here (judged as proposed, with the X chosen, 601.3b), the one
    // they cast it by: one whose terms fit the payment (a free one only
    // when it's cast without paying its mana cost and nothing else lets it
    // be, one requiring life only when paying life), preferring one that
    // isn't limited to once each turn, so an ordinary cast doesn't use up
    // "once during each of your turns, you may cast a spell ... without
    // paying its mana cost".
    let by_static = {
        let paying = |a| payment.alternative == Some(a);
        let free_other = mechanic.as_ref().is_some_and(|m| m.free)
            || may_cast_without_paying(s, player, card, &obj.card, zone)
            || play_permissions(s, player, card).any(|p| p.free);
        let needs_free = paying(AlternativeCost::WithoutPayingManaCost) && !free_other;
        let life = paying(AlternativeCost::LifeEqualToManaValue);
        let now_only_with_flash = !sorcery_timing_ok(s, player);
        let permissions = s.static_play_permissions_as_proposed(player, card, Some(x));
        if permissions.len() > 1 {
            crate::lookups::step_now(s, |now| now.is_main());
        }
        permissions.into_iter().min_by_key(|p| {
            (
                (needs_free && !p.free) || p.life_for_mana_value != life,
                // Rule 601.3: one that lets it be the permanent type
                // named.
                permanent_type.is_some_and(|t| {
                    !p.permanent_types.is_empty() && !p.permanent_types.contains(&t)
                }),
                // One that allows casting it now.
                now_only_with_flash && !p.as_though_flash,
                p.free != needs_free,
                p.once_each_turn,
                // Rule 601.2f: the one that makes it cost least.
                std::cmp::Reverse(p.less),
            )
        })
    };
    // Rules 601.3 / 118.9: of the effects letting `player` cast it from
    // here, the one they cast it by: the first whose terms allow the cast
    // as proposed (its alternative cost, its mana value and kind of spell),
    // judged below; else the first, which refuses it.
    let free_elsewhere_than_static = mechanic.as_ref().is_some_and(|m| m.free)
        || may_cast_without_paying(s, player, card, &obj.card, zone);
    let free_elsewhere = by_static.as_ref().is_some_and(|p| p.free) || free_elsewhere_than_static;
    let by_effect = !by_rule && mechanic.is_none();
    let allows = |p: &crate::state::PlayPermission| {
        let by_it = by_effect;
        let def = obj.copiable_values();
        let x_count = def.mana_cost.as_ref().map_or(0, |c| c.x_count());
        let paying = |a| payment.alternative == Some(a);
        (!paying(AlternativeCost::WithoutPayingManaCost) || p.free || free_elsewhere)
            && !(by_it
                && p.spell_max_mana_value
                    .is_some_and(|max| def.mana_value() + x * x_count > max))
            && !(by_it
                && p.spells.as_ref().is_some_and(|spells| {
                    !targets::matches_as_cast(
                        s,
                        spells,
                        &def,
                        player,
                        card,
                        zone,
                        Asker::new(player, p.source).proposing(card, x),
                    )
                }))
            && !(by_it && !p.one_of_each_type.is_empty() && p.types_castable_as(&def).is_empty())
            && (!by_it
                || (p.life_for_mana_value == paying(AlternativeCost::LifeEqualToManaValue)
                    && p.waterbend_for_mana_value == paying(AlternativeCost::WaterbendManaValue)))
    };
    // Rules 601.3 / 118.9: "you may cast it without paying its mana cost"
    // lets it be cast from there only that way, not for its mana cost nor
    // another alternative cost (118.9a).
    let paying_free = payment.alternative == Some(AlternativeCost::WithoutPayingManaCost);
    let lets_it_be_cast = |p: &&crate::state::PlayPermission| paying_free || !p.free || !by_effect;
    // Of several that allow it, one that isn't shared with other cards ("a
    // spell from among those cards") first, so as not to use that up.
    let permission = play_permissions(s, player, card)
        .filter(lets_it_be_cast)
        .filter(|p| allows(p))
        .min_by_key(|p| p.group.is_some())
        .or_else(|| play_permissions(s, player, card).find(lets_it_be_cast));
    let by_static = by_static.filter(|p| paying_free || !p.free);
    // Rules 406.3b / 601.3f: a face-down card in exile is cast only by a
    // player an effect lets look at it and cast it (a play permission, or
    // foretell, 702.143a, or a static ability letting a player who may
    // look at it play it: "you may play ... from among the cards exiled
    // with this permanent"); the spell then has the card's own
    // characteristics.
    // A card turned face down only to be cast that way (708.4) was face up
    // there.
    if (obj.turned_up_to_play || (obj.face_down && obj.face_down_as.is_none()))
        && zone == Zone::Exile
        && permission.is_none()
        && mechanic.is_none()
        && !(by_static.is_some() && s.visible_to(card, player))
    {
        return Err(InvalidAction::WrongZone { object: card });
    }
    // Rule 601.3: with its own permission asking nothing more, a card doesn't
    // use up a static one that's limited each turn (unless it's cast on that
    // one's terms: for free, or as the permanent type named).
    let limited = by_static.as_ref().is_some_and(|p| {
        (p.once_each_turn || !p.permanent_types.is_empty())
            && permanent_type.is_none()
            && !(payment.alternative == Some(AlternativeCost::WithoutPayingManaCost)
                && !free_elsewhere_than_static)
    });
    // Rules 601.3 / 118.8: "you may cast this card from your graveyard by
    // [costs] in addition to paying its other costs", when nothing else
    // lets it be cast from there; with costs of its own, not even a limited
    // permission.
    let graveyard_costs = if named.is_none_or(|n| n == card)
        && permission.is_none()
        && (by_static.is_none() || limited)
        && mechanic.is_none()
    {
        own_permission(s, player, obj).filter(|costs| by_static.is_none() || costs.is_empty())
    } else {
        None
    };
    if !(by_rule
        || permission.is_some()
        || graveyard_costs.is_some()
        || by_static.is_some()
        || mechanic.is_some())
    {
        return Err(not_permitted_by(s, card, named));
    }
    // Rules 118.9 / 601.3: a static ability (or the next matching spell's,
    // 611.2f) letting the spell be cast without paying its mana cost,
    // wherever it's cast from.
    let free_by_rule = may_cast_without_paying(s, player, card, &obj.card, zone);
    // Rule 118.9: "without paying its mana cost" needs an effect allowing it.
    if payment.alternative == Some(AlternativeCost::WithoutPayingManaCost) {
        let allowed = permission.is_some_and(|p| p.free)
            || by_static.as_ref().is_some_and(|p| p.free)
            || mechanic.as_ref().is_some_and(|m| m.free)
            || free_by_rule;
        if !allowed {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-no-free-cast"),
            });
        }
    }
    // Rules 118.9 / 118.9b: "if you cast a spell this way, pay life equal
    // to its mana value rather than pay its mana cost": the alternative
    // cost the permission requires when it's what lets the card be cast.
    let by_permission = by_effect && permission.is_some(); // Rules 701.57a / 601.2b-c: "if the resulting spell's mana value is N
    // or less": the spell as proposed (its face or inset spell, X chosen).
    if by_permission && let Some(max) = permission.and_then(|p| p.spell_max_mana_value) {
        let def = obj.copiable_values();
        let x_count = def.mana_cost.as_ref().map_or(0, |c| c.x_count());
        if def.mana_value() + x * x_count > max {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-cast-max-mana-value", max = max),
            });
        }
    }
    // Rule 601.3: "you may cast an instant or sorcery spell from among
    // them": the spell as proposed (an Adventure as its inset spell, 716.3).
    if by_permission
        && let Some(p) = permission
        && let Some(spells) = &p.spells
    {
        let def = obj.copiable_values();
        if !targets::matches_as_cast(
            s,
            spells,
            &def,
            player,
            card,
            zone,
            Asker::new(player, p.source).proposing(card, x),
        ) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-cant-cast-this-way",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            });
        }
    }
    // A static permission ("you may play cards from the top of your
    // library. If you cast a spell this way, ...") when it alone lets the
    // card be cast from here.
    let by_static_only = !by_rule
        && mechanic.is_none()
        && permission.is_none()
        && graveyard_costs.is_none()
        && by_static.as_ref().is_some_and(|p| p.life_for_mana_value);
    // Rules 118.9b / 701.67a: likewise "by waterbending {X} rather than
    // paying its mana cost, where X is its mana value".
    for (required, alternative, what) in [
        (
            (by_permission && permission.is_some_and(|p| p.life_for_mana_value)) || by_static_only,
            AlternativeCost::LifeEqualToManaValue,
            crate::i18n::msg!("errors-by-life-equal-mana-value"),
        ),
        (
            by_permission && permission.is_some_and(|p| p.waterbend_for_mana_value),
            AlternativeCost::WaterbendManaValue,
            crate::i18n::msg!("errors-by-waterbending-mana-value"),
        ),
    ] {
        let paying = payment.alternative == Some(alternative);
        if required && !paying {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-cast-this-way-by", way = what.clone()),
            });
        }
        if paying && !required {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-nothing-lets-cast-by", way = what),
            });
        }
    }
    // Rule 601.3: a static permission is used (once each turn, a permanent
    // type recorded) only when it's what allows this cast: the card
    // couldn't be cast from here otherwise, or it lets it be cast without
    // paying its mana cost and nothing else does.
    let cast_otherwise =
        by_rule || permission.is_some() || graveyard_costs.is_some() || mechanic.is_some();
    let free_otherwise = permission.is_some_and(|p| p.free)
        || mechanic.as_ref().is_some_and(|m| m.free)
        || free_by_rule;
    let free = payment.alternative == Some(AlternativeCost::WithoutPayingManaCost);
    let by_static = by_static.filter(|_| !cast_otherwise || (free && !free_otherwise));
    // Rule 601.3 (Muldrotha: "if a card has multiple permanent types,
    // choose one as you play it"): the type named, one of those still
    // unused; with only one there's nothing to choose. Likewise by a
    // resolved effect ("for each nonland card type, you may cast a spell of
    // that type"), of the spell's types as proposed.
    let by_effect_types = permission
        .filter(|p| by_permission && !p.one_of_each_type.is_empty())
        .map(|p| p.types_castable_as(&obj.copiable_values()));
    let types = match by_effect_types {
        Some(types) => Some(types),
        None => by_static
            .as_ref()
            .map(|p| p.permanent_types.clone())
            .filter(|types| !types.is_empty()),
    };
    let permanent_type = match types.as_deref() {
        None => None,
        Some(types) => match permanent_type {
            Some(t) if types.contains(&t) => Some(t),
            Some(_) => {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!("errors-permanent-type-used"),
                });
            }
            None if types.is_empty() => {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!("errors-permanent-type-used"),
                });
            }
            None if types.len() == 1 => Some(types[0]),
            None => {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!("errors-choose-permanent-type"),
                });
            }
        },
    };
    let mut permission_costs = match (&graveyard_costs, &by_static) {
        (Some(costs), _) => costs.clone(),
        (None, Some(p)) => p.additional_costs.clone(),
        (None, None) => vec![],
    };
    // Rules 601.3 / 118.8: the costs of the keyword it's cast with
    // (jump-start's discard, 702.133a).
    if let Some(m) = &mechanic {
        permission_costs.extend(m.additional_costs.iter().cloned());
    }
    // Rule 702.127a: an aftermath half cast from any graveyard (by any
    // permission) is exiled as it leaves the stack, too.
    let exiled_leaving_stack = mechanic.as_ref().is_some_and(|m| m.exiled_leaving_stack)
        || crate::mechanics::aftermath::cast_from_a_graveyard(s, obj);
    // Rules 614.1a / 400.7h: "if a spell cast this way would be put into a
    // graveyard, exile it instead", when the static ability is what lets it
    // be cast from here.
    let exiled_by_static = by_static
        .as_ref()
        .is_some_and(|p| p.exiled_instead_of_graveyard)
        && !by_rule
        && mechanic.is_none()
        && permission.is_none()
        && graveyard_costs.is_none();
    // Rule 601.3: the play permission is what it's cast by when no keyword
    // or static ability is.
    let by_permission = permission
        .filter(|_| mechanic.is_none() && by_static.is_none() && graveyard_costs.is_none());
    // "You may cast this card from your graveyard [by paying ...]".
    let by_its_permission = graveyard_costs.is_some()
        || (mechanic.is_some()
            && matches!(zone, Zone::Graveyard(_))
            && payment.alternative.is_some_and(|a| {
                s.ability_list(card)
                    .contains(&Ability::CastFromGraveyardUsing(a))
            }));
    Ok(CastFrom {
        by_its_permission,
        from_hand,
        by_permission: by_permission.is_some(),
        permission_group: by_permission.and_then(|p| p.group),
        by_static,
        permission_costs,
        exiled_by_static,
        exiled_leaving_stack,
        permanent_type,
    })
}

/// Rule 601.2b: whether casting `def` asks for "a creature type" as part of
/// its cost, its optional additional cost paid or not.
pub(crate) fn asks_creature_type(def: &CardDefinition, optional_cost: bool) -> bool {
    def.abilities.iter().any(|a| match a {
        Ability::AdditionalCost(Cost::ChooseCreatureType) => true,
        Ability::OptionalAdditionalCost(Cost::ChooseCreatureType) => optional_cost,
        _ => false,
    })
}

/// Rule 601.2b: the creature type the payment names for the spell's
/// "choose a creature type" cost (`Cost::ChooseCreatureType`, printed or,
/// when it's paid, optional), checked: one is needed exactly when the cost
/// is paid, and it must be a creature type (205.3m).
fn chosen_creature_type_for_cost(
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

/// Rules 701.5 / 701.5a-b: to cast a spell (or a card, as a spell) is to
/// take it from its zone, put it on the stack and pay its costs.
/// Casts a spell (rule 601.2). With `during_resolution`, an effect of a
/// resolving spell or ability instructs or allows the cast (rule 608.2g):
/// the spell is cast by following 601.2a-i, but no timing permission is
/// needed (that's what the effect gives), and nobody receives priority
/// afterwards (the caller continues the resolution).
#[allow(clippy::too_many_arguments)]
pub(crate) fn cast_spell(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    targets: Vec<Target>,
    x: u32,
    payment: &Payment,
    mode: Option<usize>,
    modes: Vec<usize>,
    back_face: bool,
    during_resolution: bool,
    adventure: bool,
    permanent_type: Option<crate::card::CardType>,
) -> Result<(), InvalidAction> {
    // Rules 702.34a / 702.180a / 702.196a: cast with flashback or its
    // harmonize or beam me up cost paid, the card is exiled whenever it
    // would leave the stack.
    let flashback = matches!(
        payment.alternative,
        Some(AlternativeCost::Flashback | AlternativeCost::Harmonize | AlternativeCost::BeamMeUp)
    );
    // Rule 118.8b: the optional additional cost is paid.
    let optional_cost = payment.additional.contains(&AdditionalCost::OptionalCost);
    crate::mechanics::face_down::turn_up_to_play(s, player, card);
    // Rules 712.8b-c: the caster chose the back face of a modal
    // double-faced card; only that face is evaluated from here on (an
    // illegal cast is undone with everything else, 734.1).
    if back_face {
        crate::mechanics::double_faced::cast_back_face(s, card)?;
    }
    // Rules 702.146a / 712.8a: cast with disturb, the card is cast
    // transformed; only its back face is evaluated from here on.
    crate::mechanics::disturb::begin_casting(s, player, card, payment)?;
    // Rules 702.162a / 712.8a: likewise cast converted.
    crate::mechanics::more_than_meets_the_eye::begin_casting(s, card, payment)?;
    // Rules 702.148a-b: cast for its cleave cost, the card has its
    // cleaved text; only that is evaluated from here on.
    crate::mechanics::cleave::begin_casting(s, card, payment)?;
    // Rules 716.3 / 716.3a / 721.3 / 721.3a / 601.3e: cast as an Adventure
    // or an Omen, the card has the inset spell's characteristics from the
    // proposal on, and only those are evaluated to see if it can be cast.
    let adventure = if adventure {
        Some(crate::mechanics::inset_spell::begin_casting(s, card)?)
    } else {
        None
    };
    // Rules 708.4 / 702.37c / 702.168b: cast face down, the card is turned
    // face down first; only the face-down characteristics are evaluated.
    crate::mechanics::face_down::begin_casting(s, card, payment)?;
    // Rules 702.103a-b / 702.103d: cast bestowed, the card is a bestowed
    // Aura spell from the proposal on; only those characteristics are
    // evaluated to see if it can be cast.
    crate::mechanics::bestow::begin_casting(s, card, payment)?;
    // Rule 702.140a: cast for its mutate cost, it's a mutating creature
    // spell.
    crate::mechanics::mutate::begin_casting(s, card, payment);
    // Rules 702.47a-c / 601.2b: the cards spliced onto it are revealed, and
    // it has their text too.
    crate::mechanics::splice::begin_casting(s, player, card, payment)?;
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let def = if obj.bestowed {
        std::sync::Arc::new(crate::mechanics::bestow::bestowed(&obj.copiable_values()))
    } else {
        obj.copiable_values()
    };
    let def = super::text::as_cast(s, &def);
    // Rule 300.2a: an object that's both a land and another card type
    // (an artifact land, Dryad Arbor) can only be played as a land.
    if def.is_land() {
        return Err(InvalidAction::CannotCastLand { object: card });
    }
    // A card whose identity isn't known has nothing to cast.
    if def.unknown {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-unknown-card"),
        });
    }
    let from = cast_from(s, player, card, x, payment, permanent_type);
    if STAGE.get().is_some() && lets_it_be_cast(s, player, card, &def, payment, from.as_ref().err())
    {
        note_stage(CastingStage::Let);
    }
    let from = from?;
    // Rule 601.3: cast some other way (flashback, say), it isn't "a spell
    // cast this way", and leaves the permission to the other cards it was
    // given for.
    if !from.by_permission {
        s.play_permissions
            .retain(|p| !(p.player == player && p.card == card));
    }
    // Rule 601.2a: the card is on the stack by the time its costs are paid
    // (601.2h), so no cost can discard, exile, reveal or otherwise use the
    // card being cast from the zone it's cast from.
    if payment
        .additional
        .iter()
        .chain(payment.mana_sources.iter().flat_map(|m| &m.costs))
        .any(|c| cost_names_object(c, card))
        || payment.mana_sources.iter().any(|m| m.source == card)
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!(
                "errors-cost-names-the-spell",
                card = crate::i18n::Arg::name(&def.name)
            ),
        });
    }
    check_may_begin_casting(
        s,
        player,
        card,
        &def,
        x,
        payment,
        &targets,
        during_resolution,
    )?;
    let by_own_flash = cast_by_own_flash(
        s,
        player,
        card,
        &def,
        x,
        payment,
        &targets,
        during_resolution,
    );
    // Rule 601.2b: "choose a creature type" as part of a cost: the type
    // named in the payment is the spell's chosen type, for its other costs
    // (the card being cast is their "this") and as it resolves.
    let chosen_type = chosen_creature_type_for_cost(&def, payment, optional_cost)?;
    if let Some(t) = &chosen_type
        && let Some(o) = s.object_mut(card)
    {
        o.chosen_creature_type = Some(t.clone());
    }
    let chosen_modes: Vec<usize> = mode.into_iter().chain(modes.iter().copied()).collect();
    let (cost, cost_has_x, kicked, keyword_costs) = total_cost(
        s,
        &def,
        card,
        player,
        payment,
        Announced(&targets),
        &chosen_modes,
        x,
        from.by_static.as_ref().map_or(0, |p| p.less),
    )?;
    // Rules 601.2b / 702.33d: the kicker costs announced are known while
    // the spell's mana is paid ("spend this mana only to cast a kicked
    // spell", 601.2h); 106.6 / 702.146a: so is the alternative cost
    // chosen ("only to pay a disturb cost"), and both while "cast this
    // spell only" is judged ("if you cast this spell this way, X can't be
    // 0").
    if let Some(o) = s.object_mut(card) {
        o.kicked_with = kicked;
        o.alternative_cost_paid = payment.alternative;
    }
    // Rules 604.6 / 506.8: "cast this spell only [during combat ...]";
    // 601.2b: judged with the X and the kicker costs announced ("X can't
    // be greater than ...", "Kicker {X}. X can't be 0", 702.33a).
    let mut cast_only_ctx = ResolutionContext::new(player, card);
    cast_only_ctx.x = x;
    cast_only_ctx.kicked = kicked;
    // Rule 107.3c: X defined by the text, whether or not a cost with {X}
    // is paid.
    let x_is = def.abilities.iter().find_map(|a| match a {
        Ability::CastOnly(crate::effect::Condition::XIs(n)) => {
            Some(crate::engine::resolve::amount(s, &cast_only_ctx, n).max(0) as u32)
        }
        _ => None,
    });
    if !cost_has_x && x == 0 {
        cast_only_ctx.x = x_is.unwrap_or(x);
    }
    for a in &def.abilities {
        if let Ability::CastOnly(condition) = a
            && !condition_holds_with(s, condition, &cast_only_ctx)
        {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-cant-be-cast-now",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            });
        }
    }
    note_stage(CastingStage::Begun);
    let min_x = crate::mechanics::offered_min_x(s, card);
    if x < min_x {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-x-at-least", min = min_x),
        });
    }
    // Rule 118.9: the permanent allowing the alternative cost, found while
    // the card is still where it's cast from.
    let allowed_by = match payment.alternative {
        Some(AlternativeCost::Allowed) => allowed_alternative_cost(s, player, card, payment)?.by,
        _ => None,
    };
    // Rules 118.8 / 601.2b: optional non-mana additional costs of keywords
    // the spell has as it's cast (610.5: granted ones included).
    let as_cast = abilities_as_cast(s, &def, card, player);
    let declared = crate::mechanics::declared_costs(s, player, card, &as_cast, payment, x)?;
    // Rule 601.2f: reductions the declared costs make (harmonize's tapped
    // creature, 702.180a).
    let cost = crate::mechanics::declared_cost_reductions(s, &declared, cost, x);
    let payable_with_life = if COST.get().is_some() {
        cost.life_symbols(&s.life_for_mana(player)).len()
    } else {
        0
    };
    // Rules 107.4f / 118.13 / 118.13a: the symbols the player pays with
    // life, as chosen when proposing the spell (601.2f).
    let phyrexian_symbols = symbols_paid_with_life(s, player, &cost, payment)?
        .iter()
        .filter(|symbol| symbol.is_phyrexian())
        .count() as u32;
    let (cost, phyrexian_life) =
        phyrexian_payment(s, player, &cost, payment, CostFor::SpellOrAbility)?;
    // Rules 701.67a-b: the generic mana of the spell's waterbend costs,
    // which permanents tapped for waterbend may pay (an X in it being the
    // value chosen, 107.3).
    let mut waterbend = crate::mechanics::waterbend::spell_waterbend_costs(&def, optional_cost);
    waterbend.extend(keyword_costs.iter().filter_map(|c| match c {
        Cost::Waterbend(m) => Some(m.clone()),
        _ => None,
    }));
    let waterbend_generic: u32 = waterbend
        .iter()
        .map(|m| tap_to_pay::with_x(m, x).generic())
        .sum();
    // Rule 107.3a: X is chosen only for a cost that has one: the mana cost
    // being paid (107.3b: not when it isn't paid), or an additional cost
    // such as "pay X life", "blight X", "waterbend {X}" or "sacrifice a
    // creature with mana value X".
    // Rule 702.153a: casualty X's X, when it's paid.
    let x_in_additional_cost = def.additional_cost_has_x()
        || waterbend.iter().any(|m| m.x_count() > 0)
        || declared.casualty_x_paid()
        // The rest of a keyword's alternative cost with an X ("Flashback—
        // {3}{R}, Remove X loyalty counters from among planeswalkers you
        // control", "Flashback—{R}{R}, Discard X cards").
        || keyword_costs.iter().any(Cost::has_x);
    if !cost_has_x && cost.x_count() == 0 && x > 0 && !x_in_additional_cost {
        return Err(InvalidAction::UnexpectedX { x });
    }
    let x = x_is.unwrap_or(x);
    // Rules 106.6 / 107.3: whether the total cost contains {X}, for mana
    // spendable only on such costs.
    let cost_contains_x = cost_has_x || cost.contains_x();
    // Rules 107.3 / 601.2h: which of the colors allowed pay the X, when the
    // player says.
    let cost = if payment.x_colors.is_empty() {
        cost
    } else {
        cost.with_x_colors(&payment.x_colors)
            .ok_or_else(|| InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-x-colors"),
            })?
    };
    // Rules 107.3 / 601.2f: in the total cost, {X} is the number chosen, so
    // convoke, improvise, delve and waterbending (below) may pay for it too.
    let cost = tap_to_pay::with_x(&cost, x);
    // Rules 702.51b / 702.126b / 702.66b: convoke, improvise and delve (and
    // waterbending, 701.67b) apply once the total cost is determined.
    let cost =
        tap_to_pay::reduce_spell_cost(s, player, &as_cast, cost, payment, waterbend_generic)?;
    // (Rule 702.132a: another player may pay for part of it with assist.)
    if COST.get().is_some()
        && !as_cast
            .iter()
            .any(|a| matches!(a, Ability::Keyword(Keyword::Assist)))
    {
        COST.set(Some(Some(CastingCost {
            mana: crate::mana::ManaPool::fewest_to_pay(&cost, x),
            payable_with_life,
            by_targets: TARGETS_ASKED.get(),
            of_one_type: ManaType::ALL.map(|kind| match kind.color() {
                Some(color) => cost.colored_requirement(color),
                None => cost.colorless_requirement(),
            }),
        })));
        if ASKS_TOTAL.get() {
            // As it will be once it's paid for (601.2a).
            let mut paying = s.clone();
            if let Some(o) = paying.object_mut(card) {
                o.x = x;
            }
            zones::begin_to_pay_for(&mut paying, card);
            let purpose = PaymentPurpose::Spell(card);
            note_unpaid(&paying, player, purpose, &cost, cost_contains_x, x);
        }
    }
    // Rule 601.2b: a modal spell needs its mode chosen (700.2a); 601.2c:
    // choose targets, which for an Aura come from its enchant ability
    // (303.4a, 702.5a) and for a modal spell from the chosen mode.
    // Rule 700.2d: or the modes chosen, each at most once unless the spell
    // says otherwise.
    let teamwork = crate::mechanics::teamwork::declares(payment);
    let now: &GameState = s;
    let more = more_modes_as_proposed(now, &def, card, player, x, kicked, payment);
    // Rules 700.2d / 107.3a: "choose X" is as many modes as the X announced.
    if def.spell_ability().is_some_and(|sa| sa.choose_x) && modes.len() != x as usize {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-n-modes", n = x),
        });
    }
    let specs = if modes.is_empty() {
        // One mode is enough only if "one or more" allows it.
        if let Some((min, n)) = more.filter(|(min, _)| *min > 1) {
            return Err(InvalidAction::InvalidChoice {
                reason: if min == n {
                    crate::i18n::msg!("errors-choose-n-modes", n = n)
                } else {
                    crate::i18n::msg!("errors-choose-modes-range", min = min, max = n)
                },
            });
        }
        match s.object(card).and_then(crate::mechanics::mutate::targets) {
            Some(target) => target,
            None => def.cast_target_specs(mode)?,
        }
    } else if mode.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-one-mode-or-several"),
        });
    } else {
        def.cast_target_specs_for_modes(&modes, more.is_some())?
    };
    // Rules 702.33g / 702.194c / 601.2c: targets that depend on kicker or
    // teamwork are chosen only if it's kicked or cast using teamwork (and
    // those a kicked or teamwork version replaces only if not). Targets that depend on kicker are chosen only
    // if it's kicked (and those a kicked version replaces only if not).
    // Rule 702.174m: targets of a part that needs the gift promised are
    // chosen only if it was.
    let gift_promised = payment
        .additional
        .iter()
        .any(|c| matches!(c, AdditionalCost::Gift(_)));
    // Rule 702.166d: targets of a part that needs the spell bargained (its
    // optional additional cost paid) are chosen only if it is.
    let optional_cost = payment.additional.contains(&AdditionalCost::OptionalCost);
    let specs: Vec<TargetSpec> = specs
        .into_iter()
        .filter(|t| t.kicked.is_none_or(|k| k == (kicked > 0)))
        .filter(|t| t.gift.is_none_or(|g| g == gift_promised))
        .filter(|t| t.teamwork.is_none_or(|w| w == teamwork))
        .filter(|t| t.optional_cost.is_none_or(|o| o == optional_cost))
        // Rules 702.113a-b: the awaken target only if its awaken cost (the
        // printed alternative cost) is paid.
        .filter(|t| !t.awaken || payment.alternative == Some(AlternativeCost::Printed))
        // Rule 601.2c: targets chosen only if it's cast under a condition
        // ("during your main phase").
        .filter(|t| t.chosen_as_cast(s, player, card))
        .collect();
    // Rule 702.47d: and what the cards spliced onto it target.
    let specs = crate::mechanics::splice::with_spliced_targets(&def, specs);
    // Rules 601.2b / 601.2c: X is announced before targets are chosen, so a
    // target restriction naming X ("target artifact with mana value X")
    // sees the announced value. Rules 601.2c / 702.33d: so does a number
    // of targets set by how many times it's kicked (announced in 601.2b).
    if let Some(obj) = s.object_mut(card) {
        obj.x = x;
        obj.costs_paid.times_kicked = crate::mechanics::kicker::times_kicked(payment);
        obj.costs_paid.repeatable = crate::mechanics::repeatable_cost::declared(payment);
    }
    // Rules 601.2a / 202.3e: the spell is on the stack by then, so its mana
    // value counts that X ("protection from mana value 3 or less").
    s.casting_targets = Some((card, targets.clone()));
    // Rule 601.2c: targets chosen at random are picked now.
    let picked =
        targets::pick_random_targets(s, &specs, &targets, player, Some(card), TargetedBy::Spell)?;
    let targets = targets_picked(s, player, picked).unwrap_or(targets);
    targets::validate_targets(s, &specs, &targets, player, Some(card), TargetedBy::Spell)?;
    s.casting_targets = None;
    let mut target_ctx = ResolutionContext::new(player, card);
    target_ctx.x = x;
    target_ctx.kicked = kicked;
    targets::check_target_set(s, &specs, &targets, &target_ctx)?;
    // Rule 601.2c: "you can't choose [something] as this spell's target as
    // you cast it" limits only the targets announced now.
    for (index, target) in targets.iter().enumerate() {
        if !s.allowed_as_cast_target(&def, target, player, card) {
            return Err(InvalidAction::IllegalTarget {
                index,
                target: *target,
            });
        }
    }
    targets::check_required_targets(s, &specs, &targets, card, Some(&def), &target_ctx)?;
    // Rules 118.8 / 118.8a / 601.2f: additional costs printed on the spell,
    // any number of them. Mana is part of the total cost (above).
    // The rest of a keyword's alternative cost (702.34a flashback, 702.185a
    // warp) and the costs of the permission it's cast with (601.3) too.
    let mut extra_costs: Vec<Cost> = def
        .abilities
        .iter()
        .filter_map(|a| match a {
            Ability::AdditionalCost(Cost::Mana(_))
            | Ability::OptionalAdditionalCost(Cost::Mana(_)) => None,
            Ability::AdditionalCost(c) => Some(c.clone()),
            // Rule 118.8b: an optional additional cost, when chosen.
            Ability::OptionalAdditionalCost(c) if optional_cost => Some(c.clone()),
            _ => None,
        })
        // The parts of a keyword's alternative cost and of the kicker costs
        // paid that aren't mana (702.34a, 702.33a).
        .chain(keyword_costs)
        .chain(from.permission_costs.iter().cloned())
        .chain(targeting_life_costs(s, player, &targets))
        .chain(costs_added_to_casting(s, &def, player, card))
        // Rules 107.3a / 601.2b / 601.2h: a cost naming X ("sacrifice an
        // artifact or creature with mana value X") is paid with the X
        // announced.
        .map(|mut c| {
            c.fix_x(x);
            c
        })
        .collect();
    // Rule 601.2f: an amount in a cost ("collect evidence X, where X is the
    // total mana value of the permanents this spell targets", "sacrifice
    // half the lands you control") is determined with the chosen targets,
    // and locked in.
    {
        let mut ctx = ResolutionContext::new(player, card);
        ctx.targets = targets.iter().map(|t| Some(*t)).collect();
        ctx.x = x;
        crate::engine::costs::lock_amounts(s, &mut extra_costs, &ctx);
    }
    if optional_cost
        && !def
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::OptionalAdditionalCost(_)))
    {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-optional-cost",
                card = crate::i18n::Arg::name(&def.name)
            ),
        });
    }
    // Rules 118.8 / 118.9: a permanent named to return is for a cost that
    // asks for one: an alternative cost's (sneak, web-slinging:
    // `mechanics::declared_costs`) or another cost's ("Kicker—Return a
    // land you control", 702.33a).
    let names_return = payment
        .additional
        .iter()
        .any(|c| matches!(c, AdditionalCost::Return(_)));
    let alternative_returns = matches!(
        payment.alternative,
        Some(AlternativeCost::Sneak | AlternativeCost::WebSlinging | AlternativeCost::BeamMeUp)
    );
    if names_return
        && !alternative_returns
        && !extra_costs
            .iter()
            .any(|c| matches!(c, Cost::ReturnMatching { .. } | Cost::ReturnX(_)))
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-cost-no-return"),
        });
    }
    // Rule 118.3: a card named to put into a graveyard is for a cost that
    // asks for one.
    if payment
        .additional
        .iter()
        .any(|c| matches!(c, AdditionalCost::PutIntoGraveyard(_)))
        && !extra_costs
            .iter()
            .any(|c| matches!(c, Cost::PutIntoGraveyard { .. }))
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-cost-no-put-into-graveyard"),
        });
    }
    // Rule 118.3: only a cost that says so unattaches a permanent.
    if payment
        .additional
        .iter()
        .any(|c| matches!(c, AdditionalCost::Unattach(_)))
        && !extra_costs.iter().any(|c| matches!(c, Cost::Unattach(_)))
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-ability-cost-extras"),
        });
    }
    // Rules 118.9 / 119.4: life paid rather than the mana cost, equal to
    // the mana value (with the X chosen, 202.3e).
    let alternative_life = if payment.alternative == Some(AlternativeCost::LifeEqualToManaValue) {
        let x_count = def.mana_cost.as_ref().map_or(0, |c| c.x_count());
        let life = (def.mana_value() + x * x_count) as i32;
        if life > 0 && cant_pay_life(s, player, CostFor::SpellOrAbility) {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-need-life", life = life),
            });
        }
        life
    } else {
        0
    };
    let payer = CostPayer {
        player,
        source: card,
        payment,
        x,
        kind: AbilityPayKind::default(),
        paying: CostFor::SpellOrAbility,
        life_beside: phyrexian_life + alternative_life,
        targets: &targets,
    };
    payer.check(s, &extra_costs)?;
    // Rule 121.8: costs naming cards (a card to discard) were checked above,
    // before mana abilities run, so a card drawn while paying can't pay
    // them. Rules 601.2g-h: activate mana abilities, pay the total cost. Paying
    // the mana is the last step that can fail.
    // Rules 118.9 / 601.2h: "spend only mana produced by [sources] to cast
    // it this way".
    // Rules 106.6 / 601.2h: "spend only mana produced by [sources] to cast
    // this spell", however it's cast.
    let only_from = crate::ability::spend_only_mana_from(
        &as_cast,
        payment.alternative == Some(AlternativeCost::Printed),
    );
    // Rule 702.132a: before the caster activates mana abilities, another
    // player may pay for some of the generic mana; the caster then says how
    // they pay the rest.
    let assisted = crate::mechanics::assist::assisted(
        s,
        &crate::mechanics::assist::Casting {
            caster: player,
            spell: card,
            abilities: &as_cast,
            payment,
            cost: &cost,
            contains_x: cost_contains_x,
            only_from: only_from.as_ref(),
        },
    )?;
    let (helper, helped, cost, own_payment) = match assisted {
        Assisted::NotAsked => (player, vec![], cost, None),
        Assisted::Stopped => return Ok(()),
        Assisted::Paid {
            by,
            units,
            rest,
            payment,
        } => (by, units, rest, Some(payment)),
    };
    let payment = own_payment.as_deref().unwrap_or(payment);
    // Rule 601.2a: the spell is on the stack as its costs are paid; rule
    // 601.2g: mana abilities are activated before the costs are paid.
    zones::begin_to_pay_for(s, card);
    // Rule 700.17: choosing one or more modes for it (601.2b) is facing a
    // dilemma, before its costs are paid — by its caster, or under 700.2e by the opponent who chose.
    let dilemma = (mode.is_some() || !modes.is_empty())
        .then(|| def.spell_ability().map(|sp| sp.modes_chosen_by_opponent))
        .flatten()
        .map(|by_opponent| {
            if by_opponent {
                s.apnap_order()
                    .into_iter()
                    .find(|p| *p != player && s.player(*p).in_game())
                    .unwrap_or(player)
            } else {
                player
            }
        });
    if let Some(chooser) = dilemma {
        crate::mechanics::dilemma::face(s, chooser, card);
    }
    activate_mana_sources_on_stack(s, player, payment)?;
    tap_to_pay::check_named_objects(s, player, payment)?;
    crate::mechanics::declared_costs(s, player, card, &as_cast, payment, x)?;
    let pay = |s: &mut GameState, cost: &ManaCost| {
        pay_from_pool_from(
            s,
            player,
            cost,
            cost_contains_x,
            x,
            PaymentPurpose::Spell(card),
            payment.pool.as_deref(),
            only_from.as_ref(),
        )
    };
    let spent = match pay(s, &cost) {
        Ok(spent) => spent,
        // Rule 609.4b: "for one spell, you may spend mana as though it were
        // mana of any type to pay that spell's mana cost": used when the
        // mana couldn't pay otherwise.
        Err(e) => {
            let mana_cost = def.mana_cost.as_ref();
            let (Some(holder), Some(mana_cost), None) =
                (any_type_for_one(s, player), mana_cost, payment.alternative)
            else {
                return Err(e);
            };
            let spent = pay(s, &cost.any_type_for(mana_cost))?;
            zones::end_granted_player_abilities(s, holder);
            spent
        }
    };
    let crate::mana::ManaPaid {
        units: mut spent,
        on_x,
    } = spent;
    let own = spent.len();
    spent.extend(helped);
    // Rules 601.2h / 603.2c: paying each cost is its own event.
    history::new_group(s);
    let before_costs = s.history.this_turn.len();
    let since = before_costs;
    let sacrifice_bans = sacrifice_bans(s, CostFor::SpellOrAbility);
    // Rules 601.2h / 118.3: what the mana abilities used can't pay these (a
    // Treasure sacrificed for mana is gone).
    let mut sacrificed_for_cost = payer.pay(s, &extra_costs)?;
    // Rule 702.138a: the cards exiled for the escape cost.
    let exiled_to_escape = if payment.alternative == Some(AlternativeCost::Escape) {
        exiled_from_graveyards_since(s, since)
    } else {
        vec![]
    };
    history::new_group(s);
    sacrificed_for_cost.extend(crate::mechanics::pay_declared_costs(s, &declared));
    let discarded: Vec<ObjectId> = sacrificed_for_cost
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).is_some_and(|o| {
                payment
                    .additional
                    .iter()
                    .any(|c| matches!(c, AdditionalCost::Discard(card) if o.came_from(*card)))
            })
        })
        .collect();
    check_sacrifice_ban(s, player, since, &sacrifice_bans)?;
    // Rules 601.2h / 400.7d: the permanents sacrificed for them.
    let sacrificed: Vec<ObjectId> = s
        .history
        .this_turn
        .since(since)
        .iter()
        .filter_map(|e| match e {
            crate::event::GameEvent::Sacrificed { object, .. }
                if sacrificed_for_cost.contains(object) =>
            {
                s.object(*object).and_then(|o| o.former_id())
            }
            _ => None,
        })
        .collect();
    // Rules 702.51c / 702.126a / 701.67a / 702.66a: the convoking,
    // improvising and waterbending permanents tap, the delved cards are
    // exiled.
    let delved = tap_to_pay::tap_and_exile(s, payment);
    // Rule 701.67c: paying a waterbend cost is waterbending.
    if !waterbend.is_empty() {
        crate::mechanics::waterbend::waterbent(s, player);
    }
    crate::engine::damage::pay_life(s, player, phyrexian_life + alternative_life);
    // Rules 614.1a / 400.7h: "if that spell would be put into a graveyard,
    // exile it instead", from the effect that let it be cast.
    let exiled_instead = from.exiled_by_static
        || s.permissions_to_play(player, card)
            .any(|p| p.exiled_instead_of_graveyard);
    // "... put it on the bottom of its owner's library instead".
    let library_bottom_instead = s
        .permissions_to_play(player, card)
        .any(|p| p.library_bottom_instead_of_graveyard);
    // Rules 614.1c / 400.7h-i: "if you do, it enters tapped", for the
    // permanent the spell becomes.
    let enters_tapped = s
        .permissions_to_play(player, card)
        .any(|p| p.permanents_enter_tapped);
    let mut played = use_play_permission(
        s,
        player,
        card,
        from.by_static.as_ref(),
        from.permission_group,
        from.permanent_type,
    );
    // Rule 601.2i: the spell as it is cast, for looking back at the turn's
    // spells ("spells you've cast this turn").
    let mut cast_as = crate::event::LastKnown::new(def.clone(), player, def.is_token);
    if let Some(o) = s.object(card) {
        cast_as = cast_as.owned_by(o.owner).being_copy(o.is_copy);
    }
    let cast_as = std::sync::Arc::new(cast_as);

    // Rules 601.2h / 106.3: where the mana that paid it came from, judged
    // now (a Treasure sacrificed for it by its last known information).
    let spent_from = mana_spent_from(s, &spent);
    // Rule 307.5a: whether a sorcery couldn't have been cast now.
    let sorcery_couldnt = !sorcery_timing_ok(s, player);
    // Rule 601.2i: "if [condition] as you cast this spell", judged now;
    // "[amount] as you cast this spell", determined now and kept as the
    // condition "that amount is this number".
    let held_as_cast: Vec<crate::effect::Condition> =
        crate::effect::when_cast_parts(&def.abilities)
            .into_iter()
            .filter_map(|part| {
                let mut ctx = ResolutionContext::new(player, card);
                ctx.x = x;
                ctx.kicked = kicked;
                match part {
                    crate::effect::WhenCast::Condition(c) => {
                        condition_holds_with(s, &c, &ctx).then_some(c)
                    }
                    crate::effect::WhenCast::Amount(a) => {
                        let n = crate::engine::resolve::amount(s, &ctx, &a);
                        Some(crate::effect::Condition::AmountEquals { amount: a, n })
                    }
                }
            })
            .collect();
    // Rules 601.2a / 112.1: the card moves to the stack and becomes a spell.
    let from_zone = s.object(card).map(|o| o.zone).expect("card exists");
    let from_graveyard = matches!(from_zone, Zone::Graveyard(_));
    // Rules 601.2a / 603.2c: moving to the stack is its own event.
    history::new_group(s);
    let spell = zones::paid_for(s, card).expect("card exists");
    crate::visibility::became_spell(s, card, spell);
    // Rules 716.3b / 721.3b: an Adventure or Omen spell has only the inset
    // spell's characteristics.
    if let Some(faces) = &adventure {
        crate::mechanics::inset_spell::on_stack(s, faces);
    }
    // Rule 601.2i: what happens as it becomes cast (723.3c: casting the
    // copy of a prepare spell unprepares its permanent).
    crate::mechanics::became_cast(s, card);
    // Rule 611.2a: effects lasting "until this card is cast" end.
    zones::end_effects_where(s, |e| e.duration == crate::state::Duration::UntilCast(card));
    // Rules 611.3d / 400.7b: carried over to the permanent it becomes.
    grant_for_the_game(s, spell, std::mem::take(&mut played.grants));
    // Rules 611.2e / 400.7a: and is what the permission says, from now on.
    for changes in std::mem::take(&mut played.is) {
        for_the_game(
            s,
            spell,
            crate::state::ContinuousEffectKind::Characteristics(changes),
        );
    }
    if enters_tapped && let Some(o) = s.object_mut(spell) {
        o.played_enters_tapped = true;
    }
    // Rule 702.66a: the spell remembers the cards its delve exiled.
    if let Some(o) = s.object_mut(spell) {
        o.delved = delved;
        o.exiled_to_escape = exiled_to_escape;
    }
    // Rule 614.1a: "if that spell would be put into a graveyard, [exile it /
    // put it on the bottom of its owner's library] instead".
    for (rider, instead) in [
        (exiled_instead, Instead::Exile),
        (library_bottom_instead, Instead::PutOnBottomOfLibrary),
    ] {
        if rider {
            let rule = StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard {
                    what: ObjectFilter::them(),
                },
                instead,
            };
            zones::rule_about(s, player, rule, spell, crate::state::Duration::Permanent);
        }
    }
    if let Some(obj) = s.object_mut(spell) {
        obj.controller = player;
        obj.cast = true;
        obj.cast_when_sorcery_couldnt = sorcery_couldnt;
        obj.held_as_cast = held_as_cast;
        obj.cast_from_hand = from.from_hand;
        obj.cast_from_graveyard = from_graveyard;
        obj.cast_from_zone = Some(from_zone);
        obj.cast_by_its_permission = from.by_its_permission;
        // Rule 601.2a: who cast it.
        obj.cast_by = Some(player);
        // Rule 118.9: the alternative cost paid, if any.
        obj.alternative_cost_paid = payment.alternative;
        obj.x = x;
        // Rule 118.8b: whether its optional additional cost was paid.
        obj.costs_paid.optional_additional = optional_cost;
        // Rules 118.8 / 601.2b: and which option of a cost with several.
        obj.costs_paid.option = one_of_named(payment).first().copied();
        // Rules 107.4f / 702.150a: the Phyrexian symbols paid with life (a
        // {B} paid with life isn't one).
        obj.costs_paid.phyrexian_life = phyrexian_symbols;
        // Rules 702.33c-d: how many times it was kicked.
        obj.costs_paid.times_kicked = crate::mechanics::kicker::times_kicked(payment);
        obj.costs_paid.repeatable = crate::mechanics::repeatable_cost::declared(payment);
        // Rule 702.27a: its buyback cost was paid.
        obj.costs_paid.buyback = crate::mechanics::buyback::declared(payment);
        // Rules 118.8 / 601.2b: the mana paid for counters, by whom offered.
        obj.costs_paid.mana_for_counters = payment
            .additional
            .iter()
            .filter_map(|c| match c {
                AdditionalCost::ManaForCounters { source, amount } => Some((*source, *amount)),
                _ => None,
            })
            .collect();
        // Rules 601.2b / 118.8: the object chosen for its cost (or beheld
        // for it, 701.4a: "the creature you chose or the card you
        // revealed"), and the creature type chosen with it.
        obj.costs_paid.chosen = payment.additional.iter().find_map(|c| match c {
            AdditionalCost::Choose(id) | AdditionalCost::Behold(id) => Some(*id),
            _ => None,
        });
        // Rule 702.51c: the creatures tapped for convoke "convoked" it.
        obj.costs_paid.convoked = tap_to_pay::Named::of(payment).convoke;
        if chosen_type.is_some() {
            obj.chosen_creature_type = chosen_type;
        }
        // Rule 601.2h: the mana that paid its total cost.
        obj.mana_spent_to_cast = spent.iter().map(|u| u.kind).collect();
        // Rule 107.4h: the {S} among it.
        obj.mana_spent_snow = spent.iter().filter(|u| u.snow).map(|u| u.kind).collect();
        obj.mana_spent_sources = spent_from;
        obj.helped_by = (own < spent.len()).then_some(helper);
        // Rule 601.2h: "the amount of {B} spent on X".
        obj.mana_spent_on_x = on_x;
        // Rules 601.2b / 400.7j: the cards discarded to pay for it.
        obj.costs_paid.discarded = discarded;
        obj.costs_paid.sacrificed = sacrificed;
    }
    // Rule 603.7g: "if you cast it any time a sorcery couldn't have been
    // cast, ..." creates a delayed triggered ability now, if it's by the
    // ability that says so that it was cast then.
    if by_own_flash {
        let delayed: Vec<(crate::state::DelayedAt, Effect)> = def
            .abilities
            .iter()
            .filter_map(|a| match a {
                Ability::Static(StaticAbility::DelayedIfCastWithoutSorceryTiming {
                    at,
                    effect,
                }) => Some((at.clone(), (**effect).clone())),
                _ => None,
            })
            .collect();
        for (at, effect) in delayed {
            let source_name = s.name_of(spell);
            s.delayed_triggers.push(crate::state::DelayedTrigger {
                outer_roles: crate::state::Roles::about(Target::Object(spell)),
                source_found: None,
                key: None,
                origin: s.resolving_origin(),
                source_transformations: None,
                controller: player,
                source: spell,
                source_name,
                at,
                targets: vec![Target::Object(spell)],
                effect,
                this_turn: false,
                x: 0,
                target_specs: vec![],
                created_turn: s.turn.number,
            });
        }
    }
    // Rule 106.6: what the mana spent on this spell does to it.
    apply_mana_riders(s, player, &spent[..own], spell);
    apply_mana_riders(s, helper, &spent[own..], spell);
    // Rule 610.5: statics that give spells their controller casts an
    // ability, as each is cast; 611.2f: "the next spell you cast this turn"
    // effects begin to apply to it now (601.2a).
    // Judged by the spell on the stack, which knows how it was cast ("spells
    // you cast from your hand", rule 601.2a).
    for ability in granted_to_cast_spell(s, spell, player) {
        let with = crate::mechanics::offspring::granted_with(s, spell, &ability);
        crate::engine::resolve::grant_until_end_of_turn(s, spell, ability);
        if let Some(with) = with {
            crate::engine::resolve::grant_until_end_of_turn(s, spell, with);
        }
    }
    let as_spell = s.characteristics_arc(spell).unwrap_or_else(|| def.clone());
    let next: Vec<usize> = s
        .next_spell_effects
        .iter()
        .enumerate()
        .filter(|(_, (p, f, _))| {
            *p == player
                && targets::matches_as_cast(
                    s,
                    f,
                    &as_spell,
                    player,
                    card,
                    from_zone,
                    Asker::new(player, None),
                )
        })
        .map(|(i, _)| i)
        .collect();
    // Rule 611.2f: every matching effect applies to this spell and is used
    // up.
    for &i in next.iter().rev() {
        let (_, _, ability) = s.next_spell_effects.remove(i);
        // Rule 118.9: "can be cast without paying its mana cost" applied as
        // it was cast (`may_cast_without_paying`), and rule 601.3 "as though
        // it had flash" as casting began; they're used up either way and
        // give the spell nothing to keep.
        if !next_spell_permission(&ability) {
            crate::engine::resolve::grant_until_end_of_turn(s, spell, ability);
        }
    }
    // Rule 601.2i: what paying the declared optional costs does.
    crate::mechanics::declared_costs_cast(s, spell, &declared);
    // Rule 702.33f: the spell (and the permanent it becomes) remembers
    // which kicker costs were paid.
    if let Some(obj) = s.object_mut(spell) {
        obj.kicked = kicked > 0;
        obj.kicked_with = kicked;
    }
    s.stack.push(StackEntry {
        source_transformations: None,
        source_found: None,
        granted_by: None,
        text: None,
        created_by: None,
        trigger_batch: None,
        controller: player,
        source: StackSource::Spell(spell),
        target_specs: specs,
        targets: targets.clone(),
        extra_targets: vec![],
        roles: Default::default(),
        x,
        kicked,
        mode,
        modes,
        event_amount: 0,
        event_excess: 0,
        event_mana: vec![],
        votes: vec![],
        event_counters: vec![],
        // Rule 702.133a: jump-start's exile, like flashback's.
        flashback: flashback || from.exiled_leaving_stack,
        sacrificed_for_cost,
        ability_index: None,
        ability_identity: None,
        ability_id: None,
        triggered: false,
        loyalty: false,
        mana_spent: vec![],
        mana_spent_snow: vec![],
        mana_spent_sources: vec![],
        cant_be_copied: false,
        backup: false,
        triggering_targets: None,
        durations_begun: Vec::new(),
    });
    // Rule 601.2i: abilities that trigger on a spell being cast trigger now,
    // including "becomes the target of" triggers such as ward (702.21a).
    // Rules 601.2c / 601.2h: its targets were chosen before its costs were
    // paid.
    let left = history::departed_since(s, before_costs);
    triggers::fire_became_targets(s, &targets, spell, player, false, &left);
    triggers::fire_targets_chosen(s, &targets, spell, player, None, &left);
    triggers::fire_put_on_stack(s, spell);
    triggers::fire(
        s,
        crate::event::GameEvent::SpellCast {
            spell,
            caster: player,
            cast: cast_as,
            from: from_zone,
            alternative: payment.alternative,
            allowed_by,
            permitted_by: from.by_static.as_ref().and_then(|p| p.source),
            // Rules 601.2h / 700.14: the mana spent to pay its total cost.
            mana_spent: spent.len() as u32,
        },
    );
    // Rule 611.2a: effects lasting "until a player casts [such a spell]" end.
    let ended: Vec<bool> = s
        .continuous_effects
        .iter()
        .map(|e| match &e.duration {
            crate::state::Duration::UntilASpellIsCast {
                spells,
                controller,
                source,
            } => crate::engine::targets::object_matches(
                s,
                spells,
                spell,
                Asker::new(*controller, Some(*source)),
            ),
            _ => false,
        })
        .collect();
    let ended: Vec<u64> = s
        .continuous_effects
        .iter()
        .zip(ended)
        .filter_map(|(e, ends)| ends.then_some(e.timestamp))
        .collect();
    zones::end_effects_where(s, |e| ended.contains(&e.timestamp));
    // Rule 700.13: casting a spell that targets an opponent or what they
    // control is a crime.
    crate::mechanics::crime::commit(s, player, spell, &targets);
    s.log(if kicked > 0 {
        msg!(
            "log-casts-kicked",
            player = s.player_arg(player),
            card = s.name_arg(spell),
            id = spell.to_string()
        )
    } else {
        msg!(
            "log-casts",
            player = s.player_arg(player),
            card = s.name_arg(spell),
            id = spell.to_string()
        )
    });
    // Rule 601.2i: the spell becomes cast; the caster receives priority
    // (117.3c, in `engine::after_action`). Rule 117.7: it will resolve
    // before what was below it.
    Ok(())
}

/// Rules 702.62a / 702.62c: whether `player` could begin to cast `card`
/// by putting it onto the stack from their hand now: its type and flash
/// decide when, effects that stop it being cast count, and whether the
/// casting could be completed (its costs, 118.6; its targets) doesn't.
pub(crate) fn could_begin_to_cast_from_hand(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> Result<(), InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    if obj.zone != Zone::Hand(player) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    let def = obj.copiable_values();
    // Rule 305.9: a land isn't cast.
    if def.is_land() {
        return Err(InvalidAction::CannotCastLand { object: card });
    }
    if cant_play_from_hand(s, player) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-cant-be-cast",
                card = crate::i18n::Arg::name(&def.name)
            ),
        });
    }
    check_may_begin_casting(s, player, card, &def, 0, &Payment::default(), &[], false)
}

/// "You may cast this spell as though it had flash."
fn is_own_flash(ability: &Ability) -> bool {
    matches!(ability, Ability::Static(StaticAbility::CastAsThoughFlash { spells })
        if spells.is_itself())
}

/// Rules 601.3 / 603.7g: whether `card`, which `player` may begin to cast
/// (`check_may_begin_casting`), is cast by its own "you may cast this spell
/// as though it had flash": the player says so (`AdditionalCost::OwnFlash`),
/// or nothing else lets it be cast now.
#[allow(clippy::too_many_arguments)]
fn cast_by_own_flash(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    x: u32,
    payment: &Payment,
    targets: &[Target],
    during_resolution: bool,
) -> bool {
    if during_resolution || !def.abilities.iter().any(is_own_flash) {
        return false;
    }
    crate::lookups::step_now(s, |now| now.is_main());
    if sorcery_timing_ok(s, player) {
        return false;
    }
    payment.additional.contains(&AdditionalCost::OwnFlash) || {
        let mut without = def.clone();
        without.abilities.retain(|a| !is_own_flash(a));
        check_may_begin_casting(s, player, card, &without, x, payment, targets, false).is_err()
    }
}

/// Rules 601.3 / 603.7g: whether `player`, casting `card` now, chooses
/// between its own "you may cast this spell as though it had flash" and
/// another effect that allows it, and it matters which
/// (`AdditionalCost::OwnFlash`).
pub(crate) fn may_choose_own_flash(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
) -> bool {
    let payment = Payment::default();
    def.abilities.iter().any(|a| {
        matches!(
            a,
            Ability::Static(StaticAbility::DelayedIfCastWithoutSorceryTiming { .. })
        )
    }) && def.abilities.iter().any(is_own_flash)
        && !sorcery_timing_ok(s, player)
        && check_may_begin_casting(s, player, card, def, 0, &payment, &[], false).is_ok()
        && !cast_by_own_flash(s, player, card, def, 0, &payment, &[], false)
}

/// Rule 601.3d: "you may cast this spell as though it had flash if it
/// targets [a permanent you control]": whether `player`, casting `card`
/// now (`def` as proposed, with X = `x` and what `payment` declares), may
/// only with targets that meet such a condition, and `targets` don't.
pub(crate) fn needs_targets_for_flash(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    x: u32,
    payment: &Payment,
    targets: &[Target],
) -> bool {
    def.abilities
        .iter()
        .any(|a| matches!(a, Ability::FlashIf(condition) if targets::refers_to_targets(condition)))
        && check_may_begin_casting(s, player, card, def, x, payment, targets, false)
            == Err(InvalidAction::SorceryTiming)
}

/// Rules 601.2a-b / 601.3: whether `player` may begin to cast `card` now
/// (`def` as proposed, with X = `x`, the `targets` proposed and the choices
/// `payment` declares):
/// split second (702.61a), effects forbidding it (101.2, 601.3), the
/// legendary sorcery rule (205.4e) and timing (117.1a, 307.1), unless it's
/// cast while an effect resolves (608.2g). Nothing about its costs.
#[allow(clippy::too_many_arguments)]
fn check_may_begin_casting(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    def: &CardDefinition,
    x: u32,
    payment: &Payment,
    targets: &[Target],
    during_resolution: bool,
) -> Result<(), InvalidAction> {
    // Rules 601.3a-b: the spell as proposed, with the choices made for it
    // (its mana value counts the X chosen, 202.3e).
    let as_proposed = |filter: &ObjectFilter, chooser: PlayerId, source: Option<ObjectId>| {
        let from = s.object(card).map_or(Zone::Stack, |o| o.zone);
        let by = Asker::new(chooser, source).proposing(card, x);
        targets::matches_as_cast(s, filter, def, player, card, from, by)
    };
    // Rule 702.61a: no other spell while a spell with split second is on
    // the stack.
    split_second_check(s)?;
    // Rule 601.3: an effect may forbid casting it.
    if s.cant_be_cast(card) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-cant-be-cast",
                card = crate::i18n::Arg::name(&def.name)
            ),
        });
    }
    // Rule 205.4e: a legendary instant or sorcery can be cast only by a
    // player who controls a legendary creature or planeswalker.
    if def.is_legendary()
        && (def.has_type(CardType::Instant) || def.has_type(CardType::Sorcery))
        && !s.permanents().any(|o| {
            o.controller == player
                && s.characteristics_arc(o.id).is_some_and(|c| {
                    c.is_legendary() && (c.is_creature() || c.has_type(CardType::Planeswalker))
                })
        })
    {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-legendary-sorcery"),
        });
    }
    // Rules 601.3 / 117.1a: instants (304.1) and flash (702.8a) may be cast
    // any time you have priority, everything else at sorcery speed
    // (302.1, 307.1, 505.6a). 601.3c: paying a flash surcharge lets it
    // begin as though it had flash; 601.6a: whether it may is decided as
    // casting begins, whatever paying its costs changes.
    // Rule 113.6e: the card's own abilities that modify how it can be cast
    // (flash, "as though it had flash if you pay ...") work from where it's
    // cast.
    let instant_speed = def.has_type(CardType::Instant)
        || def.has_printed_keyword(Keyword::Flash)
        // Rule 113.6e: "you may cast this spell as though it had flash"
        // works from the zone it's cast from.
        || def.abilities.iter().any(is_own_flash)
        // Rules 601.3d-e: flash that an effect gives it, as the spell it
        // would be ("creature cards you own that aren't on the battlefield
        // have flash").
        || crate::layers::as_spell(s, def, player, card).has_printed_keyword(Keyword::Flash)
        || s.static_sources().any(|src| {
            s.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::CastAsThoughFlash { spells }
                    if (src.controller == player || spells.is_for_any_player())
                        // Rule 601.3b: judged as the spell it would be, a
                        // card with bestow as the Aura it's cast as.
                        && as_proposed(spells, player, Some(src.id)))
            })
        })
        || (payment.additional.contains(&AdditionalCost::FlashSurcharge)
            && def
                .abilities
                .iter()
                .any(|a| matches!(a, Ability::FlashIfPaying(_))))
        // Rules 611.2f / 601.3: "the next [filter] spell you cast this turn
        // can be cast as though it had flash", judged as it's proposed.
        || s.next_spell_effects.iter().any(|(p, f, a)| {
            *p == player
                && as_proposed(f, player, None)
                && matches!(a, Ability::Static(StaticAbility::CastAsThoughFlash { spells })
                    if as_proposed(spells, player, None))
        })
        // Rule 601.3: "if you cast a spell this way, you may cast it as
        // though it had flash": by that permission, on its terms.
        || {
            let paying = |a| payment.alternative == Some(a);
            let life = paying(AlternativeCost::LifeEqualToManaValue);
            let needs_free = paying(AlternativeCost::WithoutPayingManaCost)
                && s.object(card)
                    .is_some_and(|o| !may_cast_without_paying(s, player, card, &o.card, o.zone))
                && !play_permissions(s, player, card).any(|p| p.free);
            s.static_play_permissions_as_proposed(player, card, Some(x))
                .iter()
                .any(|p| {
                    p.as_though_flash && p.life_for_mana_value == life && (p.free || !needs_free)
                })
        }
        // Rule 702.48a: a permanent sacrificed for its offering.
        || crate::mechanics::offering::gives_flash(&def.abilities, payment)
        // Rule 601.3: an alternative cost that allows casting it now
        // (sneak, 702.190a).
        || crate::mechanics::alternative_cost_timing(s, player, payment)
        // Rule 601.3c: "without paying their mana costs and as though they
        // had flash": only when cast without paying its mana cost, by the
        // permission's own alternative cost (118.9), judged as proposed
        // (601.3b).
        || (payment.alternative == Some(AlternativeCost::WithoutPayingManaCost)
            && s.static_sources().any(|src| {
                s.active_statics(src).iter().any(|st| {
                    matches!(st, StaticAbility::CastWithoutPayingManaCost {
                        spells,
                        casters,
                        as_though_flash: true,
                    } if GameState::who_ok(*casters, player, src.controller)
                        && being_cast(s, spells, def, player, card, src.controller, Some(src.id)))
                })
            }))
        // Rule 601.3c: an alternative cost a static ability allows, "if you
        // cast a spell this way, you may cast it as though it had flash".
        || (payment.alternative == Some(AlternativeCost::Allowed)
            && allowed_alternative_cost(s, player, card, payment)
                .is_ok_and(|allowed| allowed.as_though_flash))
        // Rule 601.3d: "as though it had flash if [condition]", and "this
        // spell has flash as long as [condition]", judged with the value
        // chosen for X and the targets proposed ("if it targets ..."). Rule 601.3c: "if you [pay an additional cost]":
        // judged with the optional costs the payment declares (118.8b;
        // teamwork, 702.194b) as paid. Rules 601.3d / 118.9: "without paying its mana
        // cost and as though it had flash" (`FlashIf(AlternativeCostPaid)`)
        // is judged with the alternative cost the payment declares (601.2b)
        // as the one paid.
        || def.abilities.iter().any(|a| match a {
            Ability::FlashIf(condition) => Some(condition),
            a => a.flash_on_the_stack_if(),
        }.is_some_and(|condition| {
            {
                let mut ctx = ResolutionContext::new(player, card);
                ctx.x = x;
                ctx.targets = targets.iter().map(|t| Some(*t)).collect();
                with_declared_costs(s, card, payment, |s| condition_holds_with(s, condition, &ctx))
            }
        }));
    if !instant_speed && !during_resolution && !sorcery_timing_ok(s, player) {
        return Err(InvalidAction::SorceryTiming);
    }
    // Rules 307.1 / 101.2: "can cast spells only any time they could cast a
    // sorcery" wins over flash.
    if !during_resolution
        && !sorcery_timing_ok(s, player)
        && s.player_has(player, |st| matches!(st, StaticAbility::CastOnlyAsSorcery))
    {
        return Err(InvalidAction::SorceryTiming);
    }
    // Rules 101.2 / 601.3 / 601.3a: a spell a player can't cast, judged as
    // it would be on the stack with the choices made while proposing it.
    for src in s.static_sources() {
        for st in s.active_statics(src).iter() {
            // Rule 613.10: "enchanted creature's controller can't cast
            // [spells]" gives that player the ability, being its "you".
            let (st, you) = match st {
                StaticAbility::ForPlayers { players, ability } => {
                    let by = Asker::new(src.controller, Some(src.id));
                    if !targets::player_is(s, *players, player, by) {
                        continue;
                    }
                    (&**ability, player)
                }
                st => (st, src.controller),
            };
            if let StaticAbility::CantCast { spells, casters } = st
                && GameState::who_ok(*casters, player, you)
                && as_proposed(spells, src.controller, Some(src.id))
            {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!(
                        "errors-cant-be-cast-because",
                        card = crate::i18n::Arg::name(&def.name),
                        source = crate::error::object_name(s, src.id)
                    ),
                });
            }
        }
    }
    Ok(())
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
enum ActivationThrough {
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
fn activate_ability_through(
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

/// Rules 601.2c / 602.2b: the targets picked at random, if they were, for the
/// spell or ability `player` is putting on the stack, recorded as chosen that
/// way (`GameEvent::ChoseAtRandom`).
fn targets_picked(
    s: &mut GameState,
    player: PlayerId,
    picked: Option<Vec<Target>>,
) -> Option<Vec<Target>> {
    if picked.as_ref().is_some_and(|p| !p.is_empty()) {
        let what = crate::event::RandomChoice::Targets;
        crate::engine::resolve::chose_at_random(s, player, what);
    }
    picked
}
