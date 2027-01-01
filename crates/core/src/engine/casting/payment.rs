//! Paying mana from a pool, and mana with restrictions or riders (rules 106.4, 106.6, 601.2h).

use super::{
    granted_to_spell, permission_sources, reduce_activation_cost, tapped_mana_is_for_spells,
};
use crate::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use crate::action::{AlternativeCost, Payment};
use crate::effect::{Effect, Objects};
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaRider, ManaSymbol, ManaType, ManaUnit};
use crate::object::GameObject;
use crate::state::{GameState, PendingTrigger, ResolutionContext};
use crate::target::{ObjectFilter, Target};
use crate::zone::Zone;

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
    pub(super) fn of(keyword: Option<&Ability>, ability: &ActivatedAbility) -> AbilityPayKind {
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
pub(super) fn note_unpaid(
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
    pub(super) static COST: std::cell::Cell<Option<Option<CastingCost>>> = const { std::cell::Cell::new(None) };
    /// Whether what the targets of the spell being cast are was asked since
    /// its total cost began to be determined.
    pub(super) static TARGETS_ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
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
    pub(super) static LIFE_PAYABLE: std::cell::RefCell<Option<Option<Vec<ManaSymbol>>>> =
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
    pub(super) static ASKS_TOTAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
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
    pub(super) static STAGE: std::cell::Cell<Option<CastingStage>> = const { std::cell::Cell::new(None) };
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
pub(super) fn note_stage(stage: CastingStage) {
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
pub(super) struct Announced<'a>(pub(super) &'a [Target]);

impl<'a> Announced<'a> {
    pub(super) fn look(self) -> &'a [Target] {
        note_targets_asked();
        self.0
    }
    /// For what only ever adds to the cost, and nothing with no targets.
    pub(super) fn look_to_add(self) -> &'a [Target] {
        self.0
    }
    pub(super) fn for_context(self) -> Vec<Option<Target>> {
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
pub(super) fn any_type_for_one(s: &GameState, player: PlayerId) -> Option<ObjectId> {
    let any = |st: &StaticAbility| matches!(st, StaticAbility::AnyTypeForOneManaCost);
    s.player_statics_with_sources(player, any)
        .into_iter()
        .find_map(|(_, _, src)| src)
}

/// Rules 106.6 / 603.7a: the delayed trigger of mana just spent on `about`,
/// a spell or an ability on the stack.
pub(super) fn mana_rider_triggers(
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
pub(super) fn apply_mana_riders(
    s: &mut GameState,
    player: PlayerId,
    spent: &[ManaUnit],
    spell: ObjectId,
) {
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
