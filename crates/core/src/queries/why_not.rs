//! Why a player can't use a card or permanent now, in words, for a client to
//! say when they try: not enough mana, no legal targets, not at this time, a
//! cost there's nothing to pay with.
//!
//! What's wanting is found by trying: with mana for anything first, since
//! what could then be done lacks only mana; then every way of casting or
//! activating it, by what `apply` says of the first that has everything
//! chosen, or by what couldn't be chosen.

use super::abilities::{AbilityKind, try_to_activate};
use super::casting::{Tried, Way, could_be_offered, permanent_type_choices, try_to_cast};
use super::elsewhere::plottable;
use super::playable::{castable, playable_land};
use crate::ability::Cost;
use crate::action::{AlternativeCost, ApplyFlags, GameAction, Payment};
use crate::card::SplitHalf;
use crate::engine::casting::{CastingStage, activated_ability, how_far};
use crate::error::InvalidAction;
use crate::i18n::{Message, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaType, ManaUnit};
use crate::state::GameState;
use crate::zone::Zone;

/// How much mana of each type is enough for anything.
const PLENTY: usize = 30;

/// Why `player` can't use `object` now, as a short sentence without its full
/// stop ("Not enough mana"): play, cast or plot it, from wherever it is, or
/// activate one of its abilities. `None` when they can, when there's nothing
/// they could ever do with it there, when they don't know what it is (rule
/// 401.2), and when they don't have priority.
pub fn why_not(state: &GameState, player: PlayerId, object: ObjectId) -> Option<String> {
    if state.pending.is_some() || state.priority != Some(player) || !state.knows(object, player) {
        return None;
    }
    let zone = state.object(object)?.zone;
    let rich = with_plenty_of_mana(state, player);
    let on_battlefield = zone == Zone::Battlefield;
    let playing = !on_battlefield && zone != Zone::Stack;
    // What can be done needs no reason.
    if (playing
        && !(playable_land(state, player, object, zone).is_empty()
            && castable(state, player, object, zone).is_empty()))
        || abilities_here(state, player, object)
            .iter()
            .any(|a| super::can_activate(state, player, object, *a))
        || set_aside(state, player, object)
    {
        return None;
    }
    let lacks_mana = (playing && !castable(&rich, player, object, zone).is_empty())
        || abilities_here(&rich, player, object)
            .iter()
            .any(|a| super::can_activate(&rich, player, object, *a))
        || set_aside(&rich, player, object)
        || (on_battlefield && special_with(&rich, player, object));
    if lacks_mana {
        return (!special_with(state, player, object)).then(|| tr!("why-not-mana"));
    }
    let played = playing
        .then(|| {
            why_not_played(state, player, object)
                .or_else(|| why_not_cast(&rich, player, object, zone))
        })
        .flatten();
    played
        .or_else(|| {
            abilities_here(&rich, player, object)
                .into_iter()
                .find_map(|a| why_not_activated(&rich, player, object, a))
        })
        // Rules 702.170a, 702.170f: with the mana there, only the time is
        // wrong.
        .or_else(|| {
            let costs = crate::mechanics::plot::plot_costs(state, player, object);
            costs
                .iter()
                .any(Option::is_some)
                .then(|| tr!("why-not-sorcery-timing"))
        })
}

/// The state, but for `player` having mana enough for anything.
fn with_plenty_of_mana(state: &GameState, player: PlayerId) -> GameState {
    let mut rich = state.clone();
    let pool = &mut rich.player_mut(player).mana_pool;
    for kind in ManaType::ALL {
        for _ in 0..PLENTY {
            let mut unit = ManaUnit::plain(kind);
            unit.snow = true;
            pool.add_unit(unit);
        }
    }
    rich
}

/// The activated abilities `object` has that `player` may activate from the
/// zone it's in (rules 113.6, 602.2), whether or not they can now.
pub(super) fn abilities_here(state: &GameState, player: PlayerId, object: ObjectId) -> Vec<usize> {
    super::abilities_for(state, object, player, None)
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated | AbilityKind::Mana))
        .map(|a| a.index)
        .filter(|a| activated_ability(state, player, object, *a).is_ok())
        .collect()
}

/// Whether the card can be plotted (rule 702.170a), foretold (702.143a) or
/// suspended (702.62a) now.
fn set_aside(state: &GameState, player: PlayerId, object: ObjectId) -> bool {
    let done = |action: GameAction| {
        super::auto_payment(state, &action)
            .is_ok_and(|paid| crate::apply(state, paid, &ApplyFlags::NONE).is_ok())
    };
    plottable(state, player, object)
        || state.object(object).map(|o| o.zone) == Some(Zone::Hand(player))
            && (done(GameAction::Foretell {
                player,
                card: object,
                payment: Payment::default(),
            }) || done(GameAction::suspend(player, object).x(1).build())
                || done(GameAction::suspend(player, object).build()))
}

/// Whether a special action about the permanent (rule 116.2) can be taken
/// and paid for: turning it face up, unlocking a door, one it offers.
fn special_with(state: &GameState, player: PlayerId, object: ObjectId) -> bool {
    super::face_up_options(state, player)
        .iter()
        .any(|o| o.permanent == object && o.payable)
        || super::unlock_options(state, player)
            .iter()
            .any(|o| o.permanent == object && o.payable)
        || super::special_actions(state, player)
            .iter()
            .any(|o| o.source == object && o.payable)
}

/// Why a land something lets `player` play from where it is can't be played
/// (rules 305.1-305.3).
fn why_not_played(state: &GameState, player: PlayerId, object: ObjectId) -> Option<String> {
    land_refusals(state, player, object)
        .first()
        .map(|refused| in_words(state, refused))
}

/// For each face of the card that's a land `player` may play from where it
/// is, but not now: why not.
fn land_refusals(state: &GameState, player: PlayerId, object: ObjectId) -> Vec<InvalidAction> {
    [false, true]
        .into_iter()
        .filter_map(|back_face| {
            let play = GameAction::play_land(player, object)
                .back_face(back_face)
                .build();
            crate::apply(state, play, &ApplyFlags::NONE).err()
        })
        .filter(|refused| {
            matches!(
                refused,
                InvalidAction::SorceryTiming | InvalidAction::LandLimitReached
            ) || matches!(refused, InvalidAction::InvalidChoice { reason }
                if reason.key == "errors-cant-play-lands")
        })
        .collect()
}

/// Whether something lets `player` play the land from where it is, now or at
/// another time (rule 305.1).
pub(super) fn land_let_from_here(state: &GameState, player: PlayerId, object: ObjectId) -> bool {
    !land_refusals(state, player, object).is_empty()
}

/// A way of casting a card, and a cost it may be cast for so.
pub(super) struct Let {
    pub way: Way,
    pub cost: Option<AlternativeCost>,
    /// Whether it may begin now (rule 601.3).
    begins: bool,
    /// Why it's refused, with nothing chosen but that.
    refused: Option<InvalidAction>,
}

/// Every way something lets `player` cast the card from where it is, whether
/// or not they can now: by each of its faces, halves and forms, for its mana
/// cost and each alternative one that applies there. From the hand, for its
/// mana cost alone.
pub(super) fn ways_let(state: &GameState, player: PlayerId, object: ObjectId) -> Vec<Let> {
    let Some(card) = state.object(object).map(|o| (o.zone, o.card.clone())) else {
        return vec![];
    };
    let (zone, card) = card;
    let mut ways = vec![];
    if card.split.is_some() {
        ways.extend(SplitHalf::BOTH.map(Way::Half));
    } else {
        ways.push(Way::Normal);
    }
    if card.is_modal_double_faced() && !card.is_back_face() {
        ways.push(Way::BackFace);
    }
    if card.inset_spell.is_some() {
        ways.push(Way::Adventure);
    }
    let costs: Vec<Option<AlternativeCost>> = match zone {
        Zone::Hand(p) if p == player => vec![None],
        _ => std::iter::once(None)
            .chain(
                super::ALTERNATIVE_COSTS
                    .into_iter()
                    .filter(|a| could_be_offered(state, object, *a))
                    .map(Some),
            )
            .collect(),
    };
    let mut found = vec![];
    for cost in costs {
        let ways = match cost {
            // Rules 702.146a, 702.162a: cast with its back face up.
            Some(a @ (AlternativeCost::Disturb | AlternativeCost::MoreThanMeetsTheEye)) => {
                vec![Way::Transformed(a)]
            }
            // Rules 702.148a, 702.96a: with its text changed.
            Some(a @ (AlternativeCost::Cleave | AlternativeCost::Overload)) => {
                vec![Way::TextChanged(a)]
            }
            Some(AlternativeCost::Bestow) => vec![Way::Bestow],
            Some(AlternativeCost::Mutate) => vec![Way::Mutate],
            _ => ways.clone(),
        };
        for way in ways {
            let bare = bare_cast(state, player, object, way, cost);
            let (tried, stage) = how_far(|| crate::apply(state, bare, &ApplyFlags::NONE).err());
            if stage == CastingStage::NotLet {
                continue;
            }
            found.push(Let {
                way,
                cost,
                begins: stage == CastingStage::Begun,
                refused: tried,
            });
        }
    }
    found
}

/// Casting `object` that `way` for `cost`, with nothing else chosen.
fn bare_cast(
    state: &GameState,
    player: PlayerId,
    object: ObjectId,
    way: Way,
    cost: Option<AlternativeCost>,
) -> GameAction {
    // Rule 107.3a: "X can't be 0" is no reason, as X is yet to be chosen.
    let has_x = state
        .object(object)
        .and_then(|o| o.card.mana_cost.as_ref())
        .is_some_and(|c| c.x_count() > 0);
    let cast = GameAction::cast(player, object)
        .x(u32::from(has_x && cost.is_none()))
        .back_face(way == Way::BackFace)
        .adventure(way == Way::Adventure)
        .permanent_type(permanent_type_choices(state, object).first().copied())
        .payment(Payment {
            alternative: cost,
            ..Payment::default()
        });
    match way {
        Way::Half(half) => cast.half(half),
        _ => cast,
    }
    .build()
}

/// Why the card can't be cast from where it is, by the first of the ways it
/// could be that may begin now, or else the first of all; `state` has the
/// mana for anything.
fn why_not_cast(
    state: &GameState,
    player: PlayerId,
    object: ObjectId,
    zone: Zone,
) -> Option<String> {
    let ways = ways_let(state, player, object);
    let mut begun = ways.iter().filter(|w| w.begins);
    if let Some(first) = begun.next() {
        // Every cost it may be cast for that way.
        let costs = std::iter::once(first)
            .chain(begun.filter(|w| w.way == first.way))
            .map(|w| w.cost)
            .collect();
        let tried = try_to_cast(state, object, first.way, costs)?;
        let why =
            wanting(state, &tried).or_else(|| first.refused.as_ref().map(|r| in_words(state, r)));
        return Some(why.unwrap_or_else(|| tr!("why-not-now")));
    }
    if let Some(refused) = ways.iter().find_map(|w| w.refused.as_ref()) {
        return Some(in_words(state, refused));
    }
    // Rules 101.2, 601.2c: a card in hand that an effect keeps from being
    // cast, or with nothing an opponent could choose as its target.
    let spell = state.object(object).is_some_and(|o| !o.card.is_land());
    if zone != Zone::Hand(player) || !spell {
        return None;
    }
    let bare = bare_cast(state, player, object, Way::Normal, None);
    let refused = crate::apply(state, bare, &ApplyFlags::NONE).err();
    Some(refused.map_or_else(|| tr!("why-not-now"), |r| in_words(state, &r)))
}

/// Why ability `ability` of `object` can't be activated; `state` has the mana
/// for anything.
fn why_not_activated(
    state: &GameState,
    player: PlayerId,
    object: ObjectId,
    ability: usize,
) -> Option<String> {
    let form = activated_ability(state, player, object, ability).ok()?;
    // What stops it before anything is chosen for it (rules 602.5, 606.3).
    let has_x = form.x_is.is_none() && form.costs.iter().any(Cost::has_x);
    let mut bare = GameAction::activate(player, object, ability).x(u32::from(has_x));
    if !form.modes.is_empty() {
        bare = bare.mode(0);
    }
    let refused = crate::apply(state, bare.build(), &ApplyFlags::NONE).err();
    if let Some(refused) = refused
        && matches!(
            refused,
            InvalidAction::SorceryTiming | InvalidAction::InvalidChoice { .. }
        )
        // Another of its modes may do, and the mana it adds is yet to be
        // chosen.
        && !matches!(&refused, InvalidAction::InvalidChoice { reason }
            if matches!(reason.key.as_str(), "errors-mana-choice" | "errors-mana-combination")
                || (form.modes.len() > 1 && reason.key == "errors-mode-already-chosen"))
    {
        return Some(in_words(state, &refused));
    }
    let tried = try_to_activate(state, player, object, ability)?;
    Some(wanting(state, &tried).unwrap_or_else(|| tr!("why-not-now")))
}

/// What a spell or ability that may begin lacks: a cost with nothing to pay
/// it, a target, or what `apply` says of it with all of it chosen.
fn wanting(state: &GameState, tried: &Tried) -> Option<String> {
    if let Some(refused) = tried.refused.borrow().as_ref() {
        let refused = crate::apply(state, refused.clone(), &ApplyFlags::NONE).err()?;
        return Some(in_words(state, &refused));
    }
    if let Some(short) = tried.short.borrow().as_ref() {
        return Some(tr!("why-not-cost", cost = short.description.clone()));
    }
    (!tried.targets.get()).then(|| tr!("why-not-targets"))
}

/// A refusal as a sentence for the player who tried it.
fn in_words(state: &GameState, refused: &InvalidAction) -> String {
    use InvalidAction as E;
    let whole;
    let reason = match refused {
        E::SorceryTiming => return tr!("why-not-sorcery-timing"),
        E::LandLimitReached => return tr!("why-not-land-played"),
        // What would let it be cast from there, were its condition met.
        E::WrongZone { .. } => return tr!("why-not-condition"),
        E::WrongTargetCount { .. } | E::IllegalTarget { .. } => return tr!("why-not-targets"),
        E::AlreadyTapped { .. } => return tr!("why-not-tapped"),
        E::SummoningSick { .. } => return tr!("why-not-summoning-sick"),
        E::NotEnoughLoyalty { .. } => return tr!("why-not-loyalty"),
        E::LoyaltyAlreadyActivated { .. } => return tr!("why-not-loyalty-again"),
        // Mana that only some sources may make.
        E::CannotPayCost { reason } if is_mana_short(reason) => return tr!("why-not-mana"),
        E::CannotPayCost { reason } | E::InvalidChoice { reason } => reason,
        other => {
            whole = other.message();
            &whole
        }
    };
    super::describe::capitalized(&crate::error::in_words(state, reason))
}

fn is_mana_short(reason: &Message) -> bool {
    reason.key.starts_with("errors-mana-short")
}
