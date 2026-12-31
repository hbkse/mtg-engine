//! Target legality (rule 115) and object filtering.

use crate::ability::Ability;
use crate::ability::Keyword;
use crate::card::{CardDefinition, CardType};
use crate::effect::Amount;
use crate::engine::asker::{Asker, ChosenTargets};
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::lookups::Kinds;
use crate::object::GameObject;
use crate::stack::{StackSource, TargetedBy};
use crate::state::GameState;
use crate::state::ResolutionContext;
use crate::target::{
    ControllerFilter, EventRole, FilterZone, ObjectFilter, Predicate, SharedQuality,
    SourceRelation, Target, TargetFilter, TargetSpec, Together,
};
use crate::walk::{Visitor, Walk};
use crate::zone::Zone;

use super::history;
use super::resolve::ThisWay;
use crate::event::{EventKind, GameEvent, Window};

/// Rule 508.1: whether `id` was declared as an attacker this turn.
pub(crate) fn attacked_this_turn(s: &GameState, id: ObjectId) -> bool {
    s.history.this_turn.any(
        EventKind::Attacked,
        |e| matches!(e, GameEvent::Attacked { attackers, .. } if attackers.contains(&id)),
    )
}

/// Rules 508.1 / 508.1b: whether `id` was declared as an attacker since the
/// turn's first `since` events, attacking a player (`None`: something else)
/// that fits `whom`.
pub(crate) fn attacked_since(
    s: &GameState,
    id: ObjectId,
    since: u32,
    whom: impl Fn(Option<crate::ids::PlayerId>) -> bool,
) -> bool {
    s.history
        .this_turn
        .since(since as usize)
        .iter()
        .any(|e| match e {
            GameEvent::Attacked {
                attackers, targets, ..
            } => attackers.iter().zip(targets).any(|(a, t)| {
                *a == id
                    && whom(match t {
                        crate::object::AttackTarget::Player(p) => Some(*p),
                        _ => None,
                    })
            }),
            _ => false,
        })
}

/// Rules 508.1b / 310.5: whether `id` was declared as an attacker attacking
/// a battle this turn.
pub(crate) fn attacked_battle_this_turn(s: &GameState, id: ObjectId) -> bool {
    s.history.this_turn.any(EventKind::Attacked, |e| match e {
        GameEvent::Attacked {
            attackers, targets, ..
        } => attackers
            .iter()
            .zip(targets)
            .any(|(a, t)| *a == id && matches!(t, crate::object::AttackTarget::Battle(_))),
        _ => false,
    })
}

/// Rule 509.1: the events of creatures blocking this turn, or only this
/// combat phase (506.1).
fn blocks(s: &GameState, this_combat: bool) -> Vec<&GameEvent> {
    let kind = EventKind::Blocks;
    if !this_combat {
        return s.history.this_turn.of(kind).map(|(_, e)| e).collect();
    }
    let kinds = Kinds::of(kind).with(Kinds::of(EventKind::StepBegan));
    let mut out = vec![];
    for (_, e) in s.history.this_turn.any_of(kinds) {
        match e {
            GameEvent::StepBegan { step, .. } => {
                if *step == crate::turn::Step::BeginningOfCombat {
                    out.clear();
                }
            }
            _ => out.push(e),
        }
    }
    out
}

/// Rule 120.1: whether `source` dealt damage to the permanent `id` this turn.
pub(crate) fn damaged_by_this_turn(s: &GameState, id: ObjectId, source: ObjectId) -> bool {
    s.history.this_turn.any(
        EventKind::DamageDealt,
        |e| matches!(e, GameEvent::DamageDealt { source: src, object: Some(o), .. } if *src == source && *o == id),
    )
}

/// Rule 120.10: whether the permanent `id` was dealt excess damage this turn.
pub(crate) fn dealt_excess_damage_this_turn(s: &GameState, id: ObjectId) -> bool {
    s.history.this_turn.any(
        EventKind::DamageDealt,
        |e| matches!(e, GameEvent::DamageDealt { object: Some(o), excess: true, .. } if *o == id),
    )
}

fn controller_ok(filter: ControllerFilter, controller: PlayerId, chooser: PlayerId) -> bool {
    match filter {
        ControllerFilter::Any => true,
        ControllerFilter::You => controller == chooser,
        ControllerFilter::Opponent => controller != chooser,
        ControllerFilter::Specific(p) => controller == p,
        // Unresolved "target player": resolved by the effect before matching.
        ControllerFilter::TargetPlayer(_) | ControllerFilter::TargetPlayerOrController(_) => false,
        // Resolved as a triggered ability is put on the stack.
        ControllerFilter::TriggeringPlayer | ControllerFilter::ControllerOf(_) => false,
        // Checked against the source object in `eval`.
        ControllerFilter::DealtCombatDamageBySource => false,
        // Resolved by the effect before matching.
        ControllerFilter::ThatPlayer => false,
        // Checked against the source object in `eval`.
        ControllerFilter::EnchantedPlayer
        | ControllerFilter::OtherThanEnchantedPlayer
        | ControllerFilter::DefendingPlayer => false,
        // Checked against the turn in `player_matches`.
        ControllerFilter::ActivePlayer | ControllerFilter::Monarch | ControllerFilter::MostLife => {
            false
        }
        // Checked against the source object in `player_matches`.
        ControllerFilter::ChosenPlayer
        | ControllerFilter::ChoseWord(_)
        | ControllerFilter::ControllerOfAttached => false,
        // Resolved with the object an amount is computed about.
        ControllerFilter::ItsController => false,
    }
}

/// Whether `player` is one of the players `wanted` describes, relative to
/// `controller` (as "you") and `source`.
pub(crate) fn player_is(
    s: &GameState,
    wanted: ControllerFilter,
    player: PlayerId,
    by: Asker,
) -> bool {
    player_matches(s, wanted, player, by)
}

/// Whether `who` (an object's controller or owner) is a player matching
/// `wanted`, including the players only the source can tell.
pub(crate) fn player_matches(
    s: &GameState,
    wanted: ControllerFilter,
    who: PlayerId,
    by: Asker,
) -> bool {
    let source = by.source;
    match wanted {
        ControllerFilter::DealtCombatDamageBySource => source.is_some_and(|src| {
            s.history.this_turn.any(EventKind::DamageDealt, |e| {
                matches!(e, GameEvent::DamageDealt { source, player: Some(p), combat: true, .. }
                    if *source == src && *p == who)
            })
        }),
        // Rule 702.5d: the player the source Aura enchants.
        ControllerFilter::EnchantedPlayer => {
            source
                .and_then(|src| s.object(src))
                .and_then(|o| o.attached_to_player)
                == Some(who)
        }
        // Rules 115.1 / 702.5d: any player but the one it enchants.
        ControllerFilter::OtherThanEnchantedPlayer => source
            .and_then(|src| s.last_known_object(src))
            .and_then(|o| o.attached_to_player)
            .is_some_and(|p| p != who),
        // Rule 508.5: the player the source is attacking, or, for an Aura
        // or Equipment, the one the creature it's attached to is attacking
        // (the ability refers to that attacking creature).
        ControllerFilter::DefendingPlayer => source.is_some_and(|src| {
            crate::engine::resolve::defending_player_of_source(s, src) == Some(who)
        }),
        // Rule 726.1.
        ControllerFilter::Monarch => s.monarch == Some(who),
        // Rule 702.105a: no player has more life.
        ControllerFilter::MostLife => {
            let life = s.player(who).life;
            s.players.iter().all(|p| p.life <= life)
        }
        // Rule 102.1: the player whose turn it is.
        ControllerFilter::ActivePlayer => who == s.turn.active_player,
        // Rules 303.4 / 301.5: the controller of what the source is
        // attached to (608.2h: as either last existed if it has left).
        ControllerFilter::ControllerOfAttached => {
            source
                .and_then(|src| s.last_known_object(src))
                .and_then(|o| o.attached_to)
                .and_then(|id| s.last_known_object(id))
                .map(|o| o.controller)
                == Some(who)
        }
        // Rule 607.2d: the player chosen as the source entered.
        ControllerFilter::ChosenPlayer => {
            by.source_object(s).and_then(|o| o.chosen_player) == Some(who)
        }
        // Rule 607.2d: the players who chose the word as the source entered.
        ControllerFilter::ChoseWord(word) => source
            .and_then(|src| s.last_known_object(src))
            .is_some_and(|o| o.words_chosen.contains(&(who, word))),
        // Rules 608.2c / 608.2h: a player the spell or ability being
        // followed knows.
        ControllerFilter::TargetPlayer(_)
        | ControllerFilter::TargetPlayerOrController(_)
        | ControllerFilter::ThatPlayer
        | ControllerFilter::TriggeringPlayer
        | ControllerFilter::ControllerOf(_) => by.is_player_named(s, wanted, who),
        // "Its controller": of the object the question is about.
        ControllerFilter::ItsController => {
            by.affected
                .and_then(|id| s.last_known_object(id))
                .map(|o| o.controller)
                == Some(who)
        }
        _ => controller_ok(wanted, who, by.controller),
    }
}

/// Rule 205.2a / 205.3m / 105.1: whether two objects share a card type,
/// creature type or color (an object that is every creature type shares
/// each creature type the other has, and with another such object, all).
pub(crate) fn shares_quality(
    quality: SharedQuality,
    a: &CardDefinition,
    b: &CardDefinition,
) -> bool {
    match quality {
        SharedQuality::CardType => a.types.iter().any(|t| b.types.contains(t)),
        // Rule 110.4.
        SharedQuality::PermanentType => a
            .types
            .iter()
            .any(|t| t.is_permanent_type() && b.types.contains(t)),
        SharedQuality::Color => a.colors.iter().any(|c| b.colors.contains(c)),
        // Rule 201.2: the same name (a nameless object has none).
        SharedQuality::Name => a.shares_name_with(b),
        // Rule 205.3i.
        SharedQuality::LandType => a
            .subtypes
            .iter()
            .any(|t| crate::subtypes::is_land_type(t) && b.subtypes.contains(t)),
        SharedQuality::CreatureType => {
            let creature_types = |c: &CardDefinition| -> Vec<String> {
                c.subtypes
                    .iter()
                    .filter(|t| crate::subtypes::creature_type_named(t).is_some())
                    .cloned()
                    .collect()
            };
            match (a.all_creature_types, b.all_creature_types) {
                (true, true) => true,
                (true, false) => !creature_types(b).is_empty(),
                (false, true) => !creature_types(a).is_empty(),
                (false, false) => creature_types(a)
                    .iter()
                    .any(|t| creature_types(b).contains(t)),
            }
        }
    }
}

/// Rule 601.2c / 608.2d: whether objects chosen together meet a
/// requirement on them as a whole, amounts computed for `ctx`.
/// Rule 205.2a: `Together::OnePerCardTypeAmongEvents`'s card types as
/// descriptions ("a card of that type"), one per type; none for any other
/// requirement.
pub(crate) fn card_type_filters(
    s: &GameState,
    requirement: &Together,
    ctx: &ResolutionContext,
) -> Vec<ObjectFilter> {
    let Together::OnePerCardTypeAmongEvents { event, window } = requirement else {
        return vec![];
    };
    crate::engine::history::card_types_among(
        s,
        event,
        *window,
        crate::engine::asker::Asker::of(ctx),
    )
    .into_iter()
    .map(|t| ObjectFilter::in_zone(crate::target::FilterZone::Any).with_type(t))
    .collect()
}

pub(crate) fn together_holds(
    s: &GameState,
    requirement: &Together,
    ids: &[ObjectId],
    ctx: &ResolutionContext,
) -> bool {
    let _layers = s.layer_session();
    let cards: Vec<std::sync::Arc<CardDefinition>> = ids
        .iter()
        .filter_map(|id| s.characteristics_arc(*id))
        .collect();
    let amount = |a: &Amount| crate::engine::resolve::amount(s, ctx, a);
    let total_mana_value = || ids.iter().filter_map(|id| s.mana_value(*id)).sum::<u32>() as i32;
    match requirement {
        // Rule 202.3: mana values add up.
        Together::TotalManaValueAtMost(max) => total_mana_value() <= amount(max),
        Together::TotalManaValueAtLeast(min) => total_mana_value() >= amount(min),
        // Rule 208.1: their powers, as they are now.
        Together::TotalPowerAtMost(max) => {
            ids.iter().filter_map(|id| s.power(*id)).sum::<i32>() <= amount(max)
        }
        Together::TotalPowerAtLeast(min) => {
            ids.iter().filter_map(|id| s.power(*id)).sum::<i32>() >= amount(min)
        }
        // Rules 205.2a / 205.3m / 105.1: no pair of them shares one.
        Together::ShareNo(quality) => cards.iter().enumerate().all(|(i, a)| {
            cards[i + 1..]
                .iter()
                .all(|b| !shares_quality(*quality, a, b))
        }),
        // One quality all of them have: with every pair sharing one it's
        // not enough for three or more, so the first object's qualities are
        // tried in turn.
        Together::Share(quality) => match cards.split_first() {
            None => true,
            Some((_, [])) => true,
            Some((first, rest)) => match quality {
                SharedQuality::CardType => first
                    .types
                    .iter()
                    .any(|t| rest.iter().all(|c| c.types.contains(t))),
                // Rule 110.4.
                SharedQuality::PermanentType => first
                    .types
                    .iter()
                    .any(|t| t.is_permanent_type() && rest.iter().all(|c| c.types.contains(t))),
                SharedQuality::Color => first
                    .colors
                    .iter()
                    .any(|col| rest.iter().all(|c| c.colors.contains(col))),
                // Rule 201.2: all have the same name.
                SharedQuality::Name => rest.iter().all(|c| first.shares_name_with(c)),
                SharedQuality::LandType => first.subtypes.iter().any(|t| {
                    crate::subtypes::is_land_type(t) && rest.iter().all(|c| c.subtypes.contains(t))
                }),
                SharedQuality::CreatureType => {
                    let explicit: Vec<&std::sync::Arc<CardDefinition>> =
                        cards.iter().filter(|c| !c.all_creature_types).collect();
                    match explicit.split_first() {
                        // Every one is every creature type.
                        None => true,
                        Some((lead, others)) => lead.subtypes.iter().any(|t| {
                            crate::subtypes::creature_type_named(t).is_some()
                                && others.iter().all(|c| c.subtypes.contains(t))
                        }),
                    }
                }
            },
        },
        // Rules 107.4 / 107.4e-f: the symbols of that color in their mana
        // costs, hybrid and Phyrexian ones included.
        Together::ManaSymbolsAtLeast { color, n } => {
            cards
                .iter()
                .filter_map(|c| c.mana_cost.as_ref())
                .flat_map(|m| m.symbols.iter())
                .filter(|sym| sym.is_of_color(*color))
                .count()
                >= *n as usize
        }
        // Rule 205.2a: the card types any of them has.
        Together::CardTypesAtLeast(n) => {
            let types: std::collections::BTreeSet<&CardType> =
                cards.iter().flat_map(|c| &c.types).collect();
            types.len() >= *n as usize
        }
        // Rule 201.2c: each has a name none of the others shares (a
        // nameless object has no different name).
        Together::DifferentNames => cards
            .iter()
            .enumerate()
            .all(|(i, a)| a.has_name(&a.name) && cards[..i].iter().all(|b| !a.shares_name_with(b))),
        // Rule 701.23h: each found card is one of the cards searched for,
        // a different one each (a matching of cards to descriptions).
        // Rule 205.2a: each of a different one of the card types.
        Together::OnePerCardTypeAmongEvents { .. } => together_holds(
            s,
            &Together::EachMatchesADifferent(card_type_filters(s, requirement, ctx)),
            ids,
            ctx,
        ),
        Together::EachMatchesADifferent(filters) => {
            let fits: Vec<Vec<usize>> = ids
                .iter()
                .map(|id| {
                    (0..filters.len())
                        .filter(|f| object_matches(s, &filters[*f], *id, Asker::of(ctx)))
                        .collect()
                })
                .collect();
            assign_distinct(&fits, &mut vec![])
        }
        // Rules 107.3 / 608.2h: the number, computed now.
        Together::AtMost(max) => ids.len() as i32 <= amount(max),
        Together::AtLeast(min) => ids.len() as i32 >= amount(min),
        // Rule 208.1: their powers, as they are now, all different.
        Together::DifferentPowers => {
            let powers: Vec<Option<i32>> = ids.iter().map(|id| s.power(*id)).collect();
            powers
                .iter()
                .enumerate()
                .all(|(i, p)| p.is_none() || !powers[..i].contains(p))
        }
        // Rule 208.1: their toughnesses, as they are now, all one number.
        Together::EqualToughness => {
            let toughness: Vec<Option<i32>> = ids.iter().map(|id| s.toughness(*id)).collect();
            toughness
                .windows(2)
                .all(|pair| pair[0].is_some() && pair[0] == pair[1])
        }
        // Rule 202.3: their mana values, as they are now, all different.
        Together::DifferentManaValues => {
            let values: Vec<Option<u32>> = ids.iter().map(|id| s.mana_value(*id)).collect();
            values
                .iter()
                .enumerate()
                .all(|(i, v)| v.is_none() || !values[..i].contains(v))
        }
        // Rules 108.3 / 404.1: one owner (a single graveyard).
        Together::SameOwner => {
            let owners: Vec<Option<PlayerId>> = ids
                .iter()
                .map(|id| s.object(*id).map(|o| o.owner))
                .collect();
            owners.windows(2).all(|w| w[0] == w[1])
        }
        // Rule 201.2: each chosen card is named like a different one of
        // those objects (a nameless object shares no name).
        Together::EachSharesANameWithADifferent(filter) => {
            let named: Vec<std::sync::Arc<CardDefinition>> =
                matching_objects(s, filter, Asker::of(ctx))
                    .into_iter()
                    .filter_map(|id| s.characteristics_arc(id))
                    .collect();
            if cards.len() != ids.len() {
                return false;
            }
            let fits: Vec<Vec<usize>> = cards
                .iter()
                .map(|c| {
                    (0..named.len())
                        .filter(|i| c.shares_name_with(&named[*i]))
                        .collect()
                })
                .collect();
            assign_distinct(&fits, &mut vec![])
        }
    }
}

/// Whether each item can be given a different one of the options it fits
/// (`fits[i]`: the options item `i` fits), a matching found by trying each.
/// Rules 608.2d / 701.23h: the most of `ids` that can be chosen together
/// with each matching a different one of `filters` ("a nonland card with
/// mana value 3 or less and a card with mana value 4 or greater": as many
/// of them as there are): the size of a largest matching of cards to
/// descriptions.
pub(crate) fn most_matching_different(
    s: &GameState,
    filters: &[ObjectFilter],
    ids: &[ObjectId],
    ctx: &ResolutionContext,
) -> usize {
    let fits: Vec<Vec<usize>> = ids
        .iter()
        .map(|id| {
            (0..filters.len())
                .filter(|f| object_matches(s, &filters[*f], *id, Asker::of(ctx)))
                .collect()
        })
        .collect();
    // Augmenting paths (Kuhn): `owner[f]` is the card given description f.
    fn augment(
        card: usize,
        fits: &[Vec<usize>],
        seen: &mut [bool],
        owner: &mut [Option<usize>],
    ) -> bool {
        for &f in &fits[card] {
            if seen[f] {
                continue;
            }
            seen[f] = true;
            if owner[f].is_none_or(|other| augment(other, fits, seen, owner)) {
                owner[f] = Some(card);
                return true;
            }
        }
        false
    }
    let mut owner = vec![None; filters.len()];
    (0..ids.len())
        .filter(|card| augment(*card, &fits, &mut vec![false; filters.len()], &mut owner))
        .count()
}

/// Rules 608.2d / 609.3 / 101.4: the most of `ids` a choice with these
/// requirements on the chosen objects as a whole can take: for "a [card]
/// and a [card]" (`Together::EachMatchesADifferent`), a largest matching of
/// objects to descriptions; every one of them otherwise. A choice's bounds
/// are capped at it, so the choice offered always has an answer.
pub(crate) fn most_chosen_together(
    s: &GameState,
    together: &[Together],
    ids: &[ObjectId],
    ctx: &ResolutionContext,
) -> usize {
    together
        .iter()
        .filter_map(|t| match t {
            Together::EachMatchesADifferent(filters) => {
                Some(most_matching_different(s, filters, ids, ctx))
            }
            _ => None,
        })
        .fold(ids.len(), usize::min)
}

/// Whether each can be given a different one of the places it fits.
pub(crate) fn assign_distinct(fits: &[Vec<usize>], used: &mut Vec<usize>) -> bool {
    match fits.split_first() {
        None => true,
        Some((options, rest)) => options.iter().any(|f| {
            if used.contains(f) {
                return false;
            }
            used.push(*f);
            let ok = assign_distinct(rest, used);
            used.pop();
            ok
        }),
    }
}

pub(crate) fn zone_ok(zone: FilterZone, actual: Zone) -> bool {
    match zone {
        FilterZone::Battlefield => actual == Zone::Battlefield,
        FilterZone::Stack => actual == Zone::Stack,
        FilterZone::Graveyard => matches!(actual, Zone::Graveyard(_)),
        FilterZone::Library => matches!(actual, Zone::Library(_)),
        FilterZone::Hand => matches!(actual, Zone::Hand(_)),
        FilterZone::Exile => actual == Zone::Exile,
        FilterZone::Command => actual == Zone::Command,
        // Rule 702.26b: a phased-out permanent is treated as though it
        // doesn't exist.
        // Rule 400.11: outside the game isn't a zone.
        FilterZone::Any => !matches!(actual, Zone::PhasedOut | Zone::Outside(_)),
        // Rule 400.11b: a card being played from outside the game.
        FilterZone::Outside => matches!(actual, Zone::Outside(_)),
    }
}

/// What a filter is matched against.
#[derive(Clone, Copy)]
enum Subject<'a> {
    /// An object in the game as it is now.
    Now(&'a GameObject),
    /// A card that isn't an object in the game (rule 400.11): only its
    /// characteristics are checked.
    Card,
    /// Rule 603.10a: a permanent that left the battlefield, judged by how
    /// it last existed there (its card, controller and token-ness), `id`
    /// being the card in its new zone. With `status` (the object as it
    /// last existed, rule 608.2h), also whether it was tapped or attacking,
    /// its counters and what happened to it this turn; without it those
    /// aren't checked.
    LastKnown {
        controller: PlayerId,
        token: bool,
        /// A copy of a card or a spell, as recorded.
        copy: bool,
        status: Option<&'a GameObject>,
        /// Rule 108.3: its owner as recorded, when the record has it.
        owner: Option<PlayerId>,
        /// It was a permanent then (not a spell, or a card elsewhere).
        permanent: bool,
    },
}

/// One object being matched: its characteristics (`card`, rule 613: the
/// current ones for an object in the game), who asks
/// ("you", "this", "that creature").
#[derive(Clone, Copy)]
struct Probe<'a> {
    s: &'a GameState,
    card: &'a CardDefinition,
    id: ObjectId,
    /// The zone of the filter being matched (for "owner" in graveyards).
    zone: FilterZone,
    by: Asker<'a>,
    subject: Subject<'a>,
    /// Rules 601.2a / 601.2f: a card being cast, while its total cost is
    /// determined: the zone it's being cast from.
    casting_from: Option<Zone>,
    /// Rule 601.2: the card is being cast now (not a spell recorded as
    /// cast earlier), so what its characteristic-defining abilities define
    /// is judged now (604.3).
    being_cast: bool,
}

impl Probe<'_> {
    /// Every predicate of `filter` holds (or can't be judged for this kind
    /// of subject).
    fn matches(&self, filter: &ObjectFilter) -> bool {
        let x = Probe {
            zone: filter.zone,
            ..*self
        };
        filter.all.iter().all(|p| eval(p, &x) != Some(false))
    }

    /// For `Predicate::AnyOf`: one alternative, with its own zone.
    fn matches_alternative(&self, filter: &ObjectFilter) -> bool {
        match self.subject {
            Subject::Now(_) => object_matches(self.s, filter, self.id, self.by),
            _ => self.matches(filter),
        }
    }

    fn now(&self) -> Option<&GameObject> {
        match self.subject {
            Subject::Now(o) => Some(o),
            _ => None,
        }
    }

    /// Rules 601.2c / 601.2f: whether the object's chosen targets are
    /// known: an object now (on the stack), or the card being cast once its
    /// targets are chosen (`GameState::casting_targets`, as its total cost
    /// is determined).
    fn with_targets(&self) -> Option<()> {
        match self.subject {
            Subject::Now(_) => Some(()),
            _ if self.casting_from.is_some()
                && self
                    .s
                    .casting_targets
                    .as_ref()
                    .is_some_and(|(card, _)| *card == self.id) =>
            {
                Some(())
            }
            _ => None,
        }
    }

    /// The object as it is, or as it last existed on the battlefield.
    fn status(&self) -> Option<&GameObject> {
        match self.subject {
            Subject::Now(o) => Some(o),
            Subject::LastKnown { status, .. } => status,
            Subject::Card => None,
        }
    }

    /// The source as it is, or as it last existed.
    fn source_object(&self) -> Option<&GameObject> {
        self.by.source_object(self.s)
    }

    /// Rule 607.2a: what "exiled with this" looks at: the source, or for an
    /// ability a player has ("until end of turn, you may play cards exiled
    /// with this artifact") what gave it, as it is or last existed.
    fn exiling_object(&self) -> Option<&GameObject> {
        let source = self.source_object()?;
        match &source.origin {
            Some(from) if source.gives_player_abilities => self.s.last_known_object(from.source),
            _ => Some(source),
        }
    }

    /// Power, if it's a creature: as it is now (rule 613), else that of
    /// its characteristics (a permanent as it last existed, counters and
    /// continuous effects included, rules 603.10a / 608.2h; a card's own).
    fn power(&self) -> Option<i32> {
        match self.subject {
            Subject::Now(_) => self.s.power(self.id),
            _ if self.card.is_creature() => Some(
                self.defined_as_cast(true)
                    .unwrap_or_else(|| self.card.power.unwrap_or(0)),
            ),
            // Rule 208.3: printed on a noncreature that isn't a permanent.
            _ => self.card.power.filter(|_| !self.was_permanent()),
        }
    }

    /// Judged as it last existed on the battlefield.
    fn was_permanent(&self) -> bool {
        matches!(
            self.subject,
            Subject::LastKnown {
                permanent: true,
                ..
            }
        )
    }

    /// Rules 604.3 / 601.2f: a card being cast, its power (`power`) or
    /// toughness as its own characteristic-defining ability defines it
    /// (it works in every zone), for its caster with it as "this"; `None`
    /// for anything else, or a card with no such ability.
    fn defined_as_cast(&self, power: bool) -> Option<i32> {
        let Subject::LastKnown { controller, .. } = self.subject else {
            return None;
        };
        if !self.being_cast {
            return None;
        }
        self.card.abilities.iter().find_map(|a| match a {
            crate::ability::Ability::Static(
                crate::ability::StaticAbility::CharacteristicPowerToughness {
                    power: p,
                    toughness: t,
                },
            ) => Some(self.s.evaluate_amount_affecting(
                if power { p } else { t },
                controller,
                Some(self.id),
                Some(self.id),
            )),
            _ => None,
        })
    }

    /// Rules 202.3 / 202.3e: its mana value, X counting as the number
    /// chosen while it's a spell on the stack (now, or as it was cast), 0
    /// anywhere else.
    fn mana_value(&self) -> u32 {
        let mv = self.card.mana_value();
        let x_count = self.card.mana_cost.as_ref().map_or(0, |c| c.x_count());
        if x_count == 0 {
            return mv;
        }
        if let Some((card, x)) = self.by.proposed
            && card == self.id
        {
            return mv + x * x_count;
        }
        // Rules 601.2a / 601.2c: a card whose targets are being chosen, or
        // whose total cost is being determined, is on the stack by then.
        let being_cast =
            |o: &GameObject| matches!(&self.s.casting_targets, Some((card, _)) if *card == o.id);
        let on_stack = |o: &GameObject| (o.zone == Zone::Stack || being_cast(o)).then_some(o.x);
        let x = match self.subject {
            Subject::Now(o) => on_stack(o),
            // Rules 202.3e / 601.2f: the card whose total cost is being
            // determined, the X announced for it (601.2b).
            _ if self.casting_from.is_some() && self.with_targets().is_some() => {
                self.s.object(self.id).map(|o| o.x)
            }
            _ if self.casting_from.is_some() => self
                .s
                .object(self.id)
                .and_then(on_stack)
                .or_else(|| self.s.last_known.get(&self.id).and_then(|o| on_stack(o))),
            // Rule 608.2h: a spell that has left the stack, as it was there.
            Subject::LastKnown {
                status: Some(o), ..
            } => on_stack(o),
            _ => None,
        };
        mv + x.unwrap_or(0) * x_count
    }

    /// Toughness, like [`Probe::power`].
    fn toughness(&self) -> Option<i32> {
        match self.subject {
            Subject::Now(_) => self.s.toughness(self.id),
            _ if self.card.is_creature() => Some(
                self.defined_as_cast(false)
                    .unwrap_or_else(|| self.card.toughness.unwrap_or(0)),
            ),
            // Rule 208.3: printed on a noncreature that isn't a permanent.
            _ => self.card.toughness.filter(|_| !self.was_permanent()),
        }
    }

    /// Rules 205.3m / 702.73a: whether it's every creature type. The layers
    /// work that out for an object in the game (a changeling's
    /// characteristic-defining ability, "is all creature types" effects);
    /// for a card outside the game (400.11) and one judged as the spell it
    /// would be, its changeling ability does (702.73a: it works even there).
    fn all_creature_types(&self) -> bool {
        self.card.all_creature_types
            || ((self.being_cast || matches!(self.subject, Subject::Card))
                && self.card.is_changeling())
    }
}

/// "If this card is in a graveyard, effects from spells named [name] count
/// it as a card named [name]" (`StaticAbility::CountedAsNamed`): whether a
/// spell with that name is asking, about a card in a graveyard that says so.
fn counted_as_named(x: &Probe, name: &str) -> bool {
    x.now()
        .is_some_and(|o| matches!(o.zone, Zone::Graveyard(_)))
        && x.card.abilities.iter().any(|a| {
            matches!(a, crate::ability::Ability::Static(
                crate::ability::StaticAbility::CountedAsNamed { name: n }) if n == name)
        })
        && x.by.source.is_some_and(|src| {
            // (An object on the stack is a spell, 112.1; an ability there
            // isn't its source.)
            x.s.object(src).is_some_and(|o| o.zone == Zone::Stack)
                && x.s
                    .characteristics_arc(src)
                    .is_some_and(|spell| spell.has_name(name))
        })
}

/// Whether predicate `p` holds for the probed object; `None` when it can't
/// be judged for that kind of subject (a card outside the game has no
/// controller; a last-known object no current combat status), in which
/// case the filter doesn't restrict by it.
fn eval(p: &Predicate, x: &Probe) -> Option<bool> {
    use Predicate as P;
    let (s, card, id, by) = (x.s, x.card, x.id, x.by);
    let (chooser, source) = (by.controller, by.source);
    Some(match p {
        P::Not(inner) => !eval(inner, x)?,
        P::AnyOf(filters) => filters.iter().any(|f| x.matches_alternative(f)),

        // Characteristics (rule 109.3). Rule 608.2j: a filter checks only
        // the characteristics it names.
        P::Type(types) => types.iter().any(|t| card.has_type(*t)),
        // Rules 707.2 / 702.44a: by its copiable values, whatever
        // type-changing effects do.
        P::CopiableType(types) => match x.now() {
            Some(o) => {
                let values = o.values_after_layer_1();
                types.iter().any(|t| values.has_type(*t))
            }
            None => types.iter().any(|t| card.has_type(*t)),
        },
        // Rules 400.7 / 712.8a: a card outside the game is only that.
        P::CardItIs(filter) => match x.subject {
            Subject::Card => x.matches(filter),
            _ => s
                .card_it_is(id)
                .is_some_and(|card| card_matches(s, filter, &card, by)),
        },
        P::Color(colors) => colors.iter().any(|c| card.colors.contains(c)),
        // Rule 105.2b: multicolored is two or more colors.
        P::Multicolored => card.colors.len() >= 2,
        // Rules 105.2 / 105.5: how many colors it is.
        P::ColorCount { min, max } => {
            let n = card.colors.len() as u32;
            min.is_none_or(|m| n >= m) && max.is_none_or(|m| n <= m)
        }
        // Rules 105.2 / 608.2h: bounds computed as the check is made.
        P::ColorCountAmount { min, max } => {
            let n = card.colors.len() as i32;
            by.bound(s, min.as_deref(), id).is_none_or(|m| n >= m)
                && by.bound(s, max.as_deref(), id).is_none_or(|m| n <= m)
        }
        // Rule 712.1: the card (or token, 111.10i) representing it is
        // double-faced.
        P::DoubleFaced => match x.subject {
            Subject::Now(o) => o
                .original_card
                .as_ref()
                .unwrap_or(&o.card)
                .is_double_faced(),
            _ => card.is_double_faced(),
        },
        // Rule 700.2: a spell whose text lists modes to choose from.
        P::Modal => card.spell_ability().is_some_and(|a| !a.modes.is_empty()),
        // Rules 205.3m / 702.73a: an object that is every creature type has
        // each creature type (so it's never "non-[creature type]" either),
        // but no other subtype.
        P::Subtype(subtypes) => subtypes.iter().any(|st| {
            card.subtypes.contains(st)
                || (x.all_creature_types() && crate::subtypes::creature_type_named(st).is_some())
        }),
        P::Supertype(supertypes) => supertypes.iter().any(|st| card.supertypes.contains(st)),
        P::Keyword(k) => match x.subject {
            Subject::Now(_) => s
                .characteristics_arc(id)
                .is_some_and(|c| c.found_with_keyword(*k)),
            _ => card.found_with_keyword(*k),
        },
        // Rule 702.164b: a total toxic value of 1 or more.
        P::Toxic => card.total_toxic_value() > 0,
        // Rules 201.2a / 201.5: "named [name]" matches objects with that
        // name now (a changed name counts), never a nameless object.
        P::Name(name) => card.has_name(name) || counted_as_named(x, name),
        P::NonlegendaryCreatureName => {
            card.all_nonlegendary_creature_names
                || card
                    .names()
                    .any(crate::registry::is_nonlegendary_creature_name)
        }
        P::ManaValue { min, max } => {
            let mv = x.mana_value();
            min.is_none_or(|m| mv >= m) && max.is_none_or(|m| mv <= m)
        }
        // "With mana value X or less", X computed for the chooser and
        // source (rule 608.2h: determined as the check is made).
        // Rules 115.1 / 707.10e: "[an object] that spell could target": legal
        // for one of its target requirements, for its controller.
        P::LegalTargetOf(spell) => s.stack.iter().chain(&s.left_stack).any(|e| {
            let crate::stack::StackSource::Spell(sp) = e.source else {
                return false;
            };
            (object_matches(s, spell, sp, by) || spell_that_left_matches(s, spell, sp, by))
                && e.target_specs.iter().any(|spec| {
                    is_legal_target(
                        s,
                        spec,
                        Target::Object(id),
                        Asker::new(e.controller, Some(sp))
                            .choosing(ChosenTargets::These(&e.targets)),
                        TargetedBy::Spell,
                    )
                })
        }),
        // Rule 608.2h: computed for the object judged, as the check is made.
        P::AmountForItAtLeast { amount, min } => by.amount_for(s, amount, id) >= *min,
        P::ManaValueAmount { min, max } => {
            let mv = x.mana_value() as i32;
            // Rule 608.2h: computed for the object judged ("its
            // controller's graveyard": `ControllerFilter::ItsController`).
            by.bound(s, min.as_deref(), id).is_none_or(|m| mv >= m)
                && by.bound(s, max.as_deref(), id).is_none_or(|m| mv <= m)
        }
        // Rules 113.1 / 113.12: its abilities, as its characteristics are.
        P::NoAbilities => card.abilities.is_empty(),
        // Rule 716.2a: the card has an Adventure, used now or not.
        P::HasAdventure => card.has_adventure() || card.is_adventure(),
        P::WithEnchant(what) => card
            .abilities
            .iter()
            .any(|a| matches!(a, crate::ability::Ability::Enchant(f) if f == &**what)),
        P::ManaCostPayableByManaSpentOnX => {
            by.ctx.zip(card.mana_cost.as_ref()).is_some_and(|(ctx, c)| {
                let (mana, snow) = (&ctx.mana_spent, &ctx.mana_spent_snow);
                crate::mana::ManaPool::could_pay(c, mana, snow, ctx.x)
            })
        }
        // Rule 107.3: an X symbol in its mana cost.
        P::XInManaCost => card
            .mana_cost
            .as_ref()
            .is_some_and(|c| c.symbols.contains(&crate::mana::ManaSymbol::X)),
        // Rule 202.1: the mana cost itself, not the mana value.
        P::ManaCost(costs) => card.mana_cost.as_ref().is_some_and(|c| costs.contains(c)),
        // Rule 106.7: whichever of its mana abilities would produce it.
        P::CouldProduce(mana) => s.could_produce(id).contains(mana),
        // Rule 107.4f: a Phyrexian symbol, hybrid Phyrexian included.
        P::PhyrexianManaInCost => card.mana_cost.as_ref().is_some_and(|c| {
            c.symbols.iter().any(|m| {
                matches!(
                    m,
                    crate::mana::ManaSymbol::Phyrexian(_)
                        | crate::mana::ManaSymbol::HybridPhyrexian(..)
                )
            })
        }),
        // Rules 107.4 / 202.1: a symbol of that color in its mana cost.
        P::ManaSymbolOf(color) => card
            .mana_cost
            .as_ref()
            .is_some_and(|c| c.symbols.iter().any(|m| m.is_of_color(*color))),
        // Rule 601.2i: its place among the spells its controller cast this
        // turn; one being cast (not yet recorded) comes after them all.
        // Rule 121.1: the last card its owner drew this turn, still that
        // object (a card that changed zones is a new object, 400.7).
        // Rule 609.7a.
        P::ChoosableDamageSource => {
            let Subject::Now(o) = x.subject else {
                return Some(false);
            };
            let object = crate::target::Target::Object(id);
            matches!(o.zone, Zone::Battlefield | Zone::Stack)
                || (o.zone == Zone::Command && !o.face_down)
                || s.stack.iter().any(|e| {
                    matches!(
                        e.source,
                        crate::stack::StackSource::Ability { source, .. } if source == id
                    ) || e.source_found == Some(id)
                        || e.targets.contains(&object)
                        || e.extra_targets.contains(&object)
                        || e.roles.names(&object)
                })
                || s.delayed_triggers.iter().any(|d| {
                    d.source == id || d.targets.contains(&object) || d.outer_roles.names(&object)
                })
                || s.continuous_effects.iter().any(|e| {
                    matches!(
                        &e.kind,
                        crate::state::ContinuousEffectKind::PreventionShield(sh)
                            if sh.source == Some(id)
                    )
                })
        }
        // Rules 109.4 / 113.7a.
        P::LastControlledBy(wanted) => {
            let who = match x.subject {
                Subject::Card => return None,
                Subject::LastKnown { controller, .. } => controller,
                Subject::Now(o) if matches!(o.zone, Zone::Battlefield | Zone::Stack) => {
                    o.controller
                }
                Subject::Now(o) => s.last_known.get(&id).map_or(o.owner, |was| was.controller),
            };
            player_matches(s, *wanted, who, by)
        }
        // Rules 303.4g / 400.4a: under any of the players it denotes.
        P::CouldEnterBattlefield(under) => {
            let Subject::Now(_) = x.subject else {
                return Some(false);
            };
            s.players_in_game().any(|p| {
                player_matches(s, *under, p, by)
                    && crate::engine::zones::could_enter_battlefield(s, id, p)
            })
        }
        P::LastDrawnThisTurn => {
            let Subject::Now(o) = x.subject else {
                return Some(false);
            };
            let drew = EventKind::Drew;
            s.history.this_turn.find_last(drew, |e| match e {
                crate::event::GameEvent::Drew { player, card } if *player == o.owner => Some(*card),
                _ => None,
            }) == Some(Some(o.id))
        }
        P::NthSpellThisTurn {
            min,
            max,
            among,
            by_anyone,
        } => {
            // Rule 400.7d: a permanent is judged as the spell it was (one
            // that wasn't a spell cast this turn is no such spell).
            crate::lookups::note_spell_it_was();
            let mut was_spell = false;
            let (controller, ident) = match x.subject {
                Subject::Card => return None,
                Subject::Now(o) => match o.spell_it_was {
                    Some(spell) if o.zone == Zone::Battlefield => {
                        was_spell = true;
                        (o.controller, spell)
                    }
                    _ if o.zone == Zone::Battlefield => return Some(false),
                    _ => (o.controller, o.id),
                },
                Subject::LastKnown {
                    controller, status, ..
                } => (controller, status.map_or(id, |o| o.id)),
            };
            // Only spells of that kind count, and this one must be one.
            if let Some(among) = among
                && !x.matches_alternative(among)
            {
                return Some(false);
            }
            // Whether that spell counts.
            let counts = |e: &GameEvent| {
                matches!(e, crate::event::GameEvent::SpellCast {
                    spell,
                    caster,
                    cast,
                    from,
                    ..
                }
                    // Rule 601.2i: its controller's spells, or everyone's.
                    if (*by_anyone || *caster == controller)
                    && among.as_deref().is_none_or(|f| {
                        // Rule 601.2i: each spell as it was cast.
                        *spell == ident
                            || matches_cast_snapshot(
                                s,
                                f,
                                &cast.card,
                                cast.controller,
                                cast.token,
                                *spell,
                                by,
                                *from,
                            )
                    }))
            };
            let casts = EventKind::SpellCast;
            let this_one = |e: &GameEvent| {
                counts(e) && matches!(e, GameEvent::SpellCast { spell, .. } if *spell == ident)
            };
            let nth = if s.history.this_turn.any(casts, this_one) {
                let mut counted = s.history.this_turn.of(casts).filter(|(_, e)| counts(e));
                counted.position(|(_, e)| this_one(e)).unwrap_or(0) as u32 + 1
            } else if was_spell {
                return Some(false);
            } else {
                s.history.this_turn.count(casts, counts) as u32 + 1
            };
            nth >= *min && max.is_none_or(|m| nth <= m)
        }
        // Rule 608.2h: bounds computed now, for the filter's "you".
        P::NthSpellThisTurnAmount { min, max, among } => {
            let value = |a: &Amount| by.amount(s, a).max(0) as u32;
            return eval(
                &P::NthSpellThisTurn {
                    min: value(min),
                    max: max.as_deref().map(value),
                    among: among.clone(),
                    by_anyone: false,
                },
                x,
            );
        }
        // Rule 903.3: no card is a commander outside a Commander game.
        P::Commander => false,
        // Rule 202.3: the parity of the mana value.
        P::ManaValueParity(parity) => x.mana_value() % 2 == *parity,
        // Rule 201.2c: a different name than each of those objects: this
        // one has a name, and none of them shares it (nameless ones share
        // nothing); a nameless object has no different name. The object
        // judged is the first object, never one of the others it's
        // compared with ("another permanent you control").
        P::DifferentNameFrom(others) => {
            // Rule 608.2h: a named object that has left its zone ("a
            // different name than that spell", once it's countered) is
            // compared as it last existed.
            let mut gone: Vec<std::sync::Arc<crate::card::CardDefinition>> = others
                .all
                .iter()
                .filter_map(|p| by.named_objects(s, p))
                .flatten()
                .filter(|o| s.object(*o).is_none())
                .filter_map(|o| s.last_known.get(&o).map(|lk| lk.card.clone()))
                .collect();
            // Rules 608.2h / 113.7a: so is "this [permanent]" once it has
            // left the battlefield ("each creature with the same name as
            // it", Cylian Sunsinger's ruling).
            if let Some(src) = source
                && src != id
                && !s.object(src).is_some_and(|o| o.is_on_battlefield())
                && let Some(o) = s.last_known.get(&src)
                && matches_now_or_last_known(s, others, src, by)
            {
                gone.push(o.card.clone());
            }
            card.has_name(&card.name)
                && !matching_objects(s, others, by)
                    .into_iter()
                    .filter(|o| *o != id)
                    .filter_map(|o| s.characteristics_arc(o))
                    .chain(gone)
                    .any(|other| card.shares_name_with(&other))
        }

        // Controller and status.
        P::Controller(wanted) => match x.subject {
            Subject::Now(obj) => {
                let who = if x.zone == FilterZone::Graveyard {
                    obj.owner
                } else {
                    obj.controller
                };
                player_matches(s, *wanted, who, by)
            }
            Subject::LastKnown { controller, .. } => player_matches(s, *wanted, controller, by),
            Subject::Card => return None,
        },
        // Rule 108.3: the owner never changes, whatever zone it's in.
        P::Owner(wanted) => {
            let owner = match x.subject {
                Subject::Now(obj) => obj.owner,
                Subject::LastKnown { status, owner, .. } => owner
                    .or(status.map(|o| o.owner))
                    .or_else(|| s.object(id).map(|o| o.owner))?,
                Subject::Card => return None,
            };
            player_matches(s, *wanted, owner, by)
        }
        // Rule 108.2: a card or an object represented by one; tokens
        // (111.1) and copies of spells (707.10) aren't.
        P::Card => match x.subject {
            Subject::Now(o) => !card.is_token && !o.is_copy,
            Subject::LastKnown {
                token,
                copy,
                status,
                ..
            } => !token && !copy && !status.is_some_and(|o| o.is_copy),
            Subject::Card => true,
        },
        P::Token => match x.subject {
            Subject::Now(_) => card.is_token,
            Subject::LastKnown { token, .. } => token,
            Subject::Card => return None,
        },
        // Rule 114.1: emblems live in the command zone; so do the holders
        // of abilities effects gave players and dungeons (309.2c), which
        // aren't emblems.
        P::Emblem => {
            x.now().is_some_and(|o| {
                o.zone == Zone::Command
                    && !o.gives_player_abilities
                    && !o.card.has_type(CardType::Dungeon)
            }) && !s.card_in_command_zone(id)
        }
        P::Tapped => x.status()?.tapped,
        // Rule 701.27h: on the battlefield with the back face of a
        // transforming double-faced card (or token) up.
        P::Transformed => {
            let o = x.status()?;
            let physical = o.original_card.as_ref().unwrap_or(&o.card);
            o.is_on_battlefield() && physical.is_back_face() && !physical.is_modal_double_faced()
        }
        P::Counter(kind) => x.status()?.counter(kind) > 0,
        // Rule 122.1: "with N or more [kind] counters on it".
        P::CountersAtLeast { kind, min } => x.status()?.counter(kind) >= *min,
        P::AnyCounter => x.status()?.counters.values().any(|n| *n > 0),
        P::Power { min, max } => {
            let power = x.power();
            min.is_none_or(|m| power.unwrap_or(i32::MIN) >= m)
                && max.is_none_or(|m| power.unwrap_or(i32::MAX) <= m)
        }
        P::Toughness { min, max } => {
            let toughness = x.toughness();
            min.is_none_or(|m| toughness.unwrap_or(i32::MIN) >= m)
                && max.is_none_or(|m| toughness.unwrap_or(i32::MAX) <= m)
        }
        // Rule 208.4b.
        P::BasePowerToughness { power, toughness } => {
            x.now()?;
            s.base_power(id) == Some(*power) && s.base_toughness(id) == Some(*toughness)
        }
        P::PowerAmount { min, max } => {
            let power = x.power();
            by.bound(s, min.as_deref(), id)
                .is_none_or(|m| power.unwrap_or(i32::MIN) >= m)
                && by
                    .bound(s, max.as_deref(), id)
                    .is_none_or(|m| power.unwrap_or(i32::MAX) <= m)
        }
        P::ToughnessAmount { min, max } => {
            let toughness = x.toughness();
            by.bound(s, min.as_deref(), id)
                .is_none_or(|m| toughness.unwrap_or(i32::MIN) >= m)
                && by
                    .bound(s, max.as_deref(), id)
                    .is_none_or(|m| toughness.unwrap_or(i32::MAX) <= m)
        }
        // Rule 208.1: a creature's power and toughness are numbers; one
        // without them has no total.
        // Rules 208.1 / 608.2h: the bounds computed now.
        P::PowerPlusToughness { min, max } => match (x.power(), x.toughness()) {
            (Some(p), Some(t)) => {
                by.bound(s, min.as_deref(), id).is_none_or(|m| p + t >= m)
                    && by.bound(s, max.as_deref(), id).is_none_or(|m| p + t <= m)
            }
            _ => false,
        },
        // Rule 208.1: no creature its controller controls has greater
        // power (a creature that left the battlefield, as it last existed,
        // against those still there).
        P::GreatestPowerAmongItsControllers => {
            let Some(power) = x.power() else {
                return Some(false);
            };
            let (controller, itself) = match x.subject {
                Subject::Now(o) => (o.controller, o.id),
                Subject::LastKnown {
                    controller, status, ..
                } => (controller, status.map_or(id, |o| o.id)),
                Subject::Card => return None,
            };
            s.permanents()
                .filter(|o| o.id != itself && o.id != id && o.controller == controller)
                .filter(|o| s.characteristics_arc(o.id).is_some_and(|c| c.is_creature()))
                .all(|o| s.power(o.id).is_none_or(|p| p <= power))
        }
        // Rules 205.2a / 205.3m / 105.1: shares the quality with one of
        // them.
        P::Shares {
            quality,
            with,
            same_controller,
            with_each,
        } => {
            let controller = match x.subject {
                _ if !same_controller => None,
                Subject::Now(o) => Some(o.controller),
                Subject::LastKnown { controller, .. } => Some(controller),
                Subject::Card => return None,
            };
            let mut others: Vec<std::sync::Arc<CardDefinition>> = matching_objects(s, with, by)
                .into_iter()
                .filter(|o| {
                    controller.is_none_or(|c| s.object(*o).is_some_and(|o| o.controller == c))
                })
                .filter_map(|o| s.characteristics_arc(o))
                .collect();
            // Rules 608.2h / 113.7a: "this [permanent]" once it has left
            // the battlefield (a planeswalker whose loyalty cost took its
            // last counters) is as it last existed there.
            if let Some(src) = source
                && !s.object(src).is_some_and(|o| o.is_on_battlefield())
                && let Some(o) = s.last_known.get(&src)
                && controller.is_none_or(|c| o.controller == c)
                && matches_now_or_last_known(s, with, src, by)
            {
                others.push(o.card.clone());
            }
            // Rules 608.2h / 113.7a: so is an object the resolution named
            // ("shares a card type with it": the spell it exiled, or one
            // another ability already moved) once it has left its zone. If
            // it's called a permanent ("the sacrificed permanent"), that's
            // so even where it can be found as the card it became.
            // Creatures that convoked the source spell are such objects too
            // (702.51c).
            let as_a_permanent = with.zone == FilterZone::Battlefield;
            for gone in with
                .all
                .iter()
                .filter_map(|p| match p {
                    P::Source(SourceRelation::ConvokedIt) => {
                        Some(x.source_object()?.costs_paid.convoked.clone())
                    }
                    p => by.named_objects(s, p),
                })
                .flatten()
                .filter(|o| {
                    Some(*o) != source
                        && s.object(*o)
                            .is_none_or(|o| as_a_permanent && !o.is_on_battlefield())
                })
            {
                if let Some(o) = s.last_known.get(&gone)
                    && controller.is_none_or(|c| o.controller == c)
                    && matches_now_or_last_known(s, with, gone, by)
                {
                    others.push(o.card.clone());
                }
            }
            let mut shares = others
                .iter()
                .map(|other| shares_quality(*quality, card, other));
            if *with_each {
                shares.len() > 0 && shares.all(|shared| shared)
            } else {
                shares.any(|shared| shared)
            }
        }
        // Rules 702.5a / 303.4a / 702.16c: its enchant ability allows one of
        // them, with no protection from it, as it is now or last existed on
        // the battlefield (608.2h).
        P::CouldEnchant(what) => {
            let Some(enchant) = enchant_filter_of(s, id).or_else(|| card.enchant_filter().cloned())
            else {
                return Some(false);
            };
            let mut hosts = matching_objects(s, what, by);
            if let Some(src) = source
                && !s.object(src).is_some_and(|o| o.is_on_battlefield())
                && s.last_known.contains_key(&src)
                && matches_now_or_last_known(s, what, src, by)
            {
                hosts.push(src);
            }
            hosts.iter().any(|host| {
                *host != id
                    && matches_now_or_last_known(s, &enchant, *host, Asker::new(chooser, Some(id)))
                    && !(s.object(*host).is_some()
                        && (cant_be_enchanted_by(s, *host, id)
                            || protected_from(s, *host, Some(id))))
            })
        }
        // Rules 201.2 / 205.2a / 205.3m / 105.1: shares the quality with an
        // object of one of the events, as the event recorded it.
        P::SharesWithEvents {
            quality,
            event,
            window,
        } => history::matched_characteristics(s, event, *window, by)
            .iter()
            .any(|other| shares_quality(*quality, card, other)),
        // Rule 208.4b: power greater than base power, as it is now or last
        // existed on the battlefield (603.10a).
        P::PowerAboveBase => {
            let base = match x.subject {
                Subject::Now(_) => s.base_power(id),
                Subject::LastKnown { status, .. } => s.last_known_base_power(status?.id),
                Subject::Card => return None,
            };
            matches!((x.power(), base), (Some(p), Some(b)) if p > b)
        }
        P::ToughnessAbovePower => {
            matches!((x.power(), x.toughness()), (Some(p), Some(t)) if t > p)
        }
        // Rule 208.1: both numbers, the same.
        P::PowerEqualsToughness => {
            matches!((x.power(), x.toughness()), (Some(p), Some(t)) if t == p)
        }
        // Rule 302.6: cleared as its controller's turn begins, set when it
        // comes under a player's control.
        P::ControlledSinceTurnBegan => !x.status()?.summoning_sick,
        // Rules 301.5 / 303.4: what it's attached to, as it is (or last was).
        // Rule 702.5d.
        P::AttachedToPlayer(who) => x
            .status()?
            .attached_to_player
            .is_some_and(|p| player_matches(s, *who, p, by)),
        P::AttachedTo(host) => match x.status()?.attached_to {
            Some(h) => matches_now_or_last_known(s, host, h, by),
            None => false,
        },
        // Rule 603.10a: attached to a host as that host last existed on
        // the battlefield.
        P::WasAttachedTo(host) => {
            let id = x.now()?.id;
            s.last_known.iter().any(|(host_id, lk)| {
                was_attached_as_it_left(s, lk, id)
                    && !s.object(*host_id).is_some_and(|o| o.is_on_battlefield())
                    && matches_now_or_last_known(s, host, *host_id, by)
            })
        }
        // Rules 301.5 / 303.4: what's attached to it (as it last existed,
        // 603.10a, once it has left the battlefield).
        P::HasAttached(what) => match x.subject {
            Subject::Now(o) => s
                .permanents()
                .any(|a| a.attached_to == Some(o.id) && object_matches(s, what, a.id, by)),
            Subject::LastKnown {
                status: Some(o), ..
            } => attached_as_it_left(s, o, what, by).next().is_some(),
            _ => return None,
        },
        // Rule 702.95b: paired with a creature matching `with` (as it is
        // now, or as it last existed once it has left, 608.2h).
        P::PairedWith(with) => match x.status()?.paired {
            Some(p) => matches_now_or_last_known(s, with, p.with, by),
            None => false,
        },
        // Rules 601.2a / 708.4: a card being cast is a face-down spell only
        // if it's being cast face down (turned face down as casting began),
        // never unknown: "spend this mana only to cast face-down spells",
        // "face-down spells cost {1} less" (106.6, 601.2f).
        // A spell cast earlier this turn that has left the stack is judged
        // by how it last existed there (608.2h: "the first face-down
        // creature spell you cast each turn"), a card being cast by the
        // spell it became (400.7).
        P::FaceDown if x.casting_from.is_some() => s
            .object(x.id)
            .or_else(|| {
                s.last_known
                    .get(&x.id)
                    .map(|o| &**o)
                    .filter(|o| o.zone == Zone::Stack)
            })
            .or_else(|| s.object(s.current_id(x.id)?))
            .is_some_and(|o| o.face_down),
        // Rule 406.3: face down.
        P::FaceDown => x.status()?.face_down,
        // Rule 406.3a: a card exiled face down, judged by its face.
        // Rule 708.12: a face-down permanent's card, ignoring continuous
        // effects ("reveal target face-down permanent. If it's a creature
        // card").
        P::TypeFaceUp(types) => match x.subject {
            Subject::Now(o) if o.face_down && matches!(o.zone, Zone::Exile | Zone::Battlefield) => {
                types.iter().any(|t| o.card.has_type(*t))
            }
            _ => types.iter().any(|t| card.has_type(*t)),
        },
        // Rule 605.1a: among its abilities now (rule 613).
        // 605.1b: triggered ones too.
        P::HasManaAbility => card.abilities.iter().any(|a| match a {
            crate::ability::Ability::Activated(ab) => ab.mana_ability,
            crate::ability::Ability::Triggered(t) => crate::engine::triggers::is_mana_ability(t),
            _ => false,
        }),
        // Rules 602.1 / 605.1a: its activated abilities, a keyword that is
        // one (equip, cycling, ...) included.
        P::ActivatedAbilities {
            at_least,
            mana_abilities,
            tap_cost,
        } => {
            // Rule 107.5: the {T} symbol in its cost.
            let counts = |ab: &crate::ability::ActivatedAbility| {
                (*mana_abilities || !ab.mana_ability)
                    && (!*tap_cost || ab.costs.contains(&crate::ability::Cost::Tap))
            };
            let count =
                card.abilities
                    .iter()
                    .filter(|a| match a {
                        crate::ability::Ability::Activated(ab) => counts(ab),
                        other => crate::mechanics::activated_form(other, card)
                            .is_some_and(|f| counts(&f)),
                    })
                    .count();
            count >= *at_least as usize
        }
        // Rule 202.3: none of those its controller controls has a greater
        // mana value.
        P::GreatestManaValueAmong(among) => {
            let (controller, itself) = match x.subject {
                Subject::Now(o) => (o.controller, o.id),
                Subject::LastKnown {
                    controller, status, ..
                } => (controller, status.map_or(id, |o| o.id)),
                Subject::Card => return None,
            };
            let mv = x.mana_value();
            matching_objects(s, among, by)
                .into_iter()
                .filter(|o| *o != itself && *o != id)
                .filter(|o| s.object(*o).is_some_and(|o| o.controller == controller))
                .all(|o| s.mana_value(o).is_none_or(|n| n <= mv))
        }
        // Rule 202.3 (202.3e: a spell's X is the number chosen).
        P::SameManaValueAs(other) => {
            let mv = x.mana_value();
            matching_objects(s, other, by)
                .into_iter()
                .filter_map(|o| s.characteristics_arc(o))
                .any(|c| c.mana_value() == mv)
        }
        // Rule 110.2: "whose controller controls a [filter] permanent".
        P::ControllerControls(filter) => {
            let controller = match x.subject {
                Subject::Now(o) => o.controller,
                Subject::LastKnown { controller, .. } => controller,
                Subject::Card => return None,
            };
            matching_objects(s, filter, by)
                .into_iter()
                .any(|o| s.object(o).is_some_and(|o| o.controller == controller))
        }
        // Rule 723.3a: the prepared designation of a permanent (as it last
        // existed, 603.10a); rule 723.3d: elsewhere (a spell), whether it's
        // a prepare spell.
        P::Prepared => {
            let obj = x.status()?;
            if obj.is_on_battlefield() {
                obj.prepared.is_some()
            } else {
                card.is_prepare_spell
            }
        }
        // Rules 701.60b / 701.64b / 702.112b: designations of a permanent
        // (as it last existed, 603.10a).
        P::Suspected => x.status()?.suspected,
        P::InSector(sector) => x.status()?.sector == Some(*sector),
        // Rule 701.15b (as it last existed, 603.10a).
        P::Goaded(who) => {
            let by = match x.subject {
                Subject::LastKnown { status, .. } => status?.goaded_as_it_left.clone(),
                _ => x.s.goaders(x.id),
            };
            by.into_iter()
                .any(|p| GameState::who_ok(*who, p, x.by.controller))
        }
        P::Harnessed => x.status()?.harnessed,
        P::Renowned => x.status()?.renowned,
        // Rule 701.37b.
        P::Monstrous => x.status()?.monstrous,
        // Rule 701.54b.
        P::RingBearer => x.status()?.ring_bearer_of.is_some(),
        // Rule 702.104b.
        P::TributePaid => x.status()?.tribute_paid,
        P::Solved => x.status()?.solved,
        // Rule 702.171b: saddled (as it last existed, 603.10a).
        P::Saddled => x.status()?.saddled,
        // Rule 301.5a: an Equipment is attached to it (rule 603.10a: of a
        // permanent that left the battlefield, as it last existed).
        P::Equipped => attachments(x)
            .iter()
            .any(|(c, _)| c.subtypes.iter().any(|t| t == "Equipment")),
        // Rule 701.3a: attached to a permanent (not to a player).
        P::AttachedToPermanent => x.status()?.attached_to.is_some(),
        // Rule 700.9: a counter on it, equipped (301.5), or enchanted by an
        // Aura its controller controls (303.4); rule 603.10a: of a
        // permanent that left the battlefield, as it last existed.
        P::Modified => {
            let obj = x.status()?;
            obj.counters.values().any(|n| *n > 0)
                || attachments(x).iter().any(|(c, controller)| {
                    c.subtypes.iter().any(|t| t == "Equipment")
                        || (c.subtypes.iter().any(|t| t == "Aura") && *controller == obj.controller)
                })
        }
        // Rule 601.2i: remembered by the permanent, as it last existed too.
        P::WasCast if x.casting_from.is_some() => true,
        P::WasCast => x.status()?.cast,
        // Rule 702.33d: a card being cast remembers the kicker costs
        // announced for it (601.2b) once its total cost is determined.
        // Rules 702.33d / 608.2h: the spell being cast, or a spell cast
        // earlier ("the first kicked spell you cast each turn") as it last
        // existed once it has left the stack.
        P::Kicked if x.casting_from.is_some() => {
            x.s.object(x.id)
                .or_else(|| x.s.last_known.get(&x.id).map(|o| &**o))
                .is_some_and(|o| o.kickers_paid() != 0)
        }
        P::Kicked => x.status()?.kickers_paid() != 0,
        // Rule 702.194b, in the same way.
        P::CastUsingTeamwork if x.casting_from.is_some() => {
            x.s.object(x.id)
                .or_else(|| x.s.last_known.get(&x.id).map(|o| &**o))
                .is_some_and(|o| o.costs_paid.teamwork)
        }
        P::CastUsingTeamwork => x.status()?.costs_paid.teamwork,
        P::AnotherPlayerSpentMana => x.status()?.helped_by.is_some(),
        // Rules 601.2a / 601.2f: a card being cast, by the zone it's being
        // cast from: its caster's own hand.
        P::CastFromHand if x.casting_from.is_some() => matches!(
            (x.casting_from, x.subject),
            (Some(Zone::Hand(p)), Subject::LastKnown { controller, .. }) if p == controller
        ),
        P::CastFromHand => x.status()?.cast_from_hand,
        P::CastFrom(zone) if x.casting_from.is_some() => {
            x.casting_from.is_some_and(|from| zone_ok(*zone, from))
        }
        P::CastFrom(zone) => {
            let obj = x.status()?;
            if matches!(obj.zone, Zone::Stack | Zone::Battlefield) {
                obj.cast_from_zone.is_some_and(|z| zone_ok(*zone, z))
            } else {
                // A card being cast is still where it's cast from.
                zone_ok(*zone, obj.zone)
            }
        }
        P::EnteredFrom(zone) => {
            let obj = x.status()?;
            obj.is_on_battlefield() && obj.entered_from.is_some_and(|z| zone_ok(*zone, z))
        }
        // Rule 601.2a: the player who cast it, for the spell or the
        // permanent it became (400.7d).
        P::PlayedBy(who) => {
            let o = x.status()?;
            o.cast_by
                .or(o.land_played_by)
                .is_some_and(|p| player_matches(s, *who, p, by))
        }
        P::CastBy(who) => x
            .status()?
            .cast_by
            .is_some_and(|p| player_matches(s, *who, p, by)),
        // Rules 106.6 / 601.2h: the spell being cast, by the alternative
        // cost chosen for it.
        P::AlternativeCostPaid(cost) if x.casting_from.is_some() => {
            x.s.object(x.id)
                .is_some_and(|o| o.alternative_cost_paid.as_ref() == Some(cost))
        }
        P::AlternativeCostPaid(cost) => x.status()?.alternative_cost_paid.as_ref() == Some(cost),
        P::Warped => {
            let obj = x.status()?;
            obj.zone == Zone::Exile && obj.warped_turn.is_some()
        }
        // Rule 702.1: among its abilities (current ones, rule 613.1f).
        P::WithKeywordAbility(k) => card.abilities.iter().any(|a| k.is(a)),
        P::HasWhatCounterGives(counter) => {
            crate::mechanics::hexproof::has_what_counter_gives(&card.abilities, counter)
        }
        // Rule 702.16a: a protection ability whose quality is this color (or
        // any of several, this one among them), the chosen one included.
        P::ProtectionFromColor(c) => card.abilities.iter().any(|a| {
            use crate::ability::Ability;
            let (Ability::ProtectionFrom(from)
            | Ability::ProtectionKeepingAuras { from, .. }
            | Ability::ProtectionKeepingAttached { from, .. }) = a
            else {
                return false;
            };
            let from = resolve_source_choices(s, from, Some(id));
            matches!(from.all.as_slice(), [P::Color(colors)] if colors.contains(c))
        }),
        // Rules 201.2a / 708.2a: it has no name now.
        P::Nameless => !card.is_named(),
        P::Foretold => {
            let obj = x.status()?;
            obj.zone == Zone::Exile && obj.foretold_turn.is_some()
        }
        P::WasForetold => x.status()?.was_foretold,
        // A permanent as it last existed: whether it entered the battlefield
        // this turn.
        P::ExiledByYourAbility => {
            x.now()?;
            s.object(x.id)?.exiled_by_ability_of == Some(by.controller)
        }
        P::EnteredZoneThisTurn => x.status()?.zone_entered_turn == s.turn.number,
        P::TopOfLibrary => {
            let obj = x.now()?;
            match s.paid_for {
                // Rule 601.2a: being cast from there.
                Some(paid) if paid.card == id && x.casting_from.is_some() => paid.top_of_library,
                _ => matches!(obj.zone, Zone::Library(p)
                    if s.player(p).library.first() == Some(&id)),
            }
        }
        // Rule 401.1: the last card of the library.
        P::BottomOfLibrary => {
            let obj = x.now()?;
            matches!(obj.zone, Zone::Library(p) if s.player(p).library.last() == Some(&id))
        }
        // Rules 500.1 / 502.3: recorded as the turn began, for this object
        // (400.7: not one it became since).
        P::UntappedAtTurnStart => {
            let id = x.status()?.id;
            s.history.this_turn.any(
                EventKind::UntappedAsTurnBegan,
                |e| matches!(e, GameEvent::UntappedAsTurnBegan { object, .. } if *object == id),
            )
        }
        P::ExcessDamageThisTurn => dealt_excess_damage_this_turn(s, x.status()?.id),
        // Rules 700.1 / 603.10: this turn's events about it, as the object
        // it is (400.7) or was on the battlefield.
        // Rule 608.2c: what the resolution did "this way" (nothing, outside
        // one).
        P::EventsThisTurn {
            window: Window::ThisResolution,
            min,
            ..
        } => match by.ctx {
            None => *min == 0,
            Some(ctx) => match ctx.done_this_way(s, p) {
                ThisWay::To(ids) => return is_one_of(&ids, x),
                ThisWay::NotTo(ids) => return is_one_of(&ids, x).map(|is| !is),
            },
        },
        P::EventsThisTurn {
            event,
            role,
            min,
            max,
            window,
        } => {
            let ident = match x.subject {
                Subject::Card => return None,
                Subject::Now(o) => o.id,
                Subject::LastKnown { status, .. } => status.map_or(id, |o| o.id),
            };
            // "During its controller's last turn": that player's own.
            let asker = match window {
                Window::ItsControllersLastTurn => match x.subject {
                    Subject::Card => return None,
                    Subject::Now(o) => o.controller,
                    Subject::LastKnown { controller, .. } => controller,
                },
                _ => chooser,
            };
            let n = history::count_with(
                s,
                event,
                *window,
                ident,
                *role == EventRole::Source,
                by.as_player(asker),
            ) as u32;
            n >= *min && max.is_none_or(|m| n <= m)
        }

        // Combat.
        P::Attacking => x.status()?.is_attacking(),
        // Rule 506.5: attacking, and no other creature is.
        P::AttackingAlone => {
            x.status()?.is_attacking() && alone_in_combat(x, GameObject::is_attacking)
        }
        // Rule 506.5: blocking, and no other creature is.
        P::BlockingAlone => {
            x.status()?.is_blocking() && alone_in_combat(x, GameObject::is_blocking)
        }
        // Rules 603.10a / 608.2h: a permanent that left the battlefield,
        // as it last existed there.
        P::InCombat => x.status()?.in_combat(),
        P::Blocked => x.status()?.blocked,
        // Rule 509.1g: "a blocking creature" stays one until it leaves
        // combat, whatever became of the attackers it blocks (`is_blocking`;
        // saved games may say it as "blocking a creature").
        P::Blocking(attacker)
            if **attacker == ObjectFilter::in_zone(FilterZone::Any)
                || **attacker == ObjectFilter::creature() =>
        {
            x.status()?.is_blocking()
        }
        // Rules 509.1g / 506.4: blocking a creature matching, which hasn't
        // been removed from combat.
        P::Blocking(attacker) => x.status()?.blocking.iter().any(|a| {
            attacking_now_or_last_known(s, *a) && matches_now_or_last_known(s, attacker, *a, by)
        }),
        P::BandedWith(other) => {
            let o = x.status()?;
            crate::mechanics::banding::banded_with_matching(s, o.id, &o.banded_with, other, by)
        }
        // Rules 509.1g / 506.4: attacking, with a creature matching that is
        // blocking it now, or was as it left the battlefield (608.2h). One
        // that left is among those this combat's blocks name.
        P::BeingBlockedBy(blocker) => {
            let o = x.status()?;
            if !o.is_attacking() {
                return Some(false);
            }
            let id = o.id;
            let gone = blocks(s, true)
                .into_iter()
                .filter_map(|e| match e {
                    GameEvent::Blocks { blocks, .. } => Some(blocks),
                    _ => None,
                })
                .flatten()
                .filter(|(b, _)| s.object(*b).is_none_or(|o| !o.is_on_battlefield()))
                .filter_map(|(b, _)| s.last_known_object(*b));
            s.permanents()
                .chain(gone)
                .filter(|b| b.blocking.contains(&id))
                .any(|b| matches_now_or_last_known(s, blocker, b.id, by))
        }
        // Rules 509.1h / 506.4: blocked this combat by such a creature (as
        // it was then), even one that has left combat or the battlefield
        // since; or in any combat this turn.
        P::BlockedBy(blocker) | P::BlockedByThisTurn(blocker) => {
            let id = x.status()?.id;
            let this_combat = matches!(p, P::BlockedBy(_));
            blocks(s, this_combat).into_iter().any(|e| match e {
                GameEvent::Blocks { blocks, .. } => blocks
                    .iter()
                    .any(|(b, a)| *a == id && matched_as_it_blocked(s, e, blocker, *b, by)),
                _ => false,
            })
        }
        // Rule 509.4: one put onto the battlefield blocking never "blocked".
        P::BlockedThisTurn(attacker) => {
            let id = x.status()?.id;
            blocks(s, false).into_iter().any(|e| match e {
                GameEvent::Blocks {
                    blocks,
                    declared: true,
                    ..
                } => blocks
                    .iter()
                    .any(|(b, a)| *b == id && matched_as_it_blocked(s, e, attacker, *a, by)),
                _ => false,
            })
        }
        // Rules 509.1g / 509.1h: any block this turn, or this combat, with it
        // on either side and a partner matching (as it was then).
        P::BlockedOrBlockedByThisTurn(other) | P::BlockedOrBlockedByThisCombat(other) => {
            let id = x.status()?.id;
            let this_combat = matches!(p, P::BlockedOrBlockedByThisCombat(_));
            blocks(s, this_combat).into_iter().any(|e| match e {
                GameEvent::Blocks {
                    blocks, declared, ..
                } => blocks.iter().any(|(b, a)| {
                    // Rule 509.4.
                    let partner = if *b == id && *declared {
                        *a
                    } else if *a == id {
                        *b
                    } else {
                        return false;
                    };
                    matched_as_it_blocked(s, e, other, partner, by)
                }),
                _ => false,
            })
        }
        // Rule 702.29a: being discarded to pay a cycling cost.
        P::BeingCycled => x.status()?.being_cycled,
        P::Unblocked => {
            let o = x.status()?;
            s.turn.blockers_declared && o.is_attacking() && !o.blocked
        }
        // Rule 508.1: "a creature that attacked this turn": declared as an
        // attacker this turn (as this object, rule 400.7: as the permanent
        // it was, if it left the battlefield).
        P::DeclaredThisCombat(now) => {
            let id = x.status()?.id;
            now.contains(&id)
                || s.history
                    .window(crate::event::Window::ThisCombat, chooser)
                    .iter()
                    .any(|e| match e {
                        GameEvent::Attacked { attackers, .. } => attackers.contains(&id),
                        GameEvent::Blocks {
                            blocks,
                            declared: true,
                            ..
                        } => blocks.iter().any(|(b, _)| *b == id),
                        _ => false,
                    })
        }
        P::PutOntoBattlefieldBy(who) => x
            .status()?
            .put_by
            .is_some_and(|p| player_is(s, *who, p, by)),
        P::AttackedThisTurn => attacked_this_turn(s, x.status()?.id),
        P::DealtCombatDamage => x.status()?.dealt_combat_damage,
        // Rule 120.1: any damage since it entered the battlefield.
        P::DealtDamage => x.status()?.dealt_damage,
        // Rule 508.1b: the player it's attacking (not a planeswalker,
        // unless `or_planeswalker`).
        // Rules 508.1b / 303.4: players only the source can tell ("enchanted
        // player") are resolved against it.
        P::AttackingPlayer {
            player,
            or_planeswalker,
        } => match x.status()?.attacking {
            Some(crate::object::AttackTarget::Player(p)) => player_matches(s, *player, p, by),
            Some(crate::object::AttackTarget::Planeswalker(pw)) => {
                *or_planeswalker
                    && s.object(pw)
                        .is_some_and(|o| player_matches(s, *player, o.controller, by))
            }
            // Rule 310.5: a battle isn't a player.
            Some(
                crate::object::AttackTarget::Battle(_)
                | crate::object::AttackTarget::Nothing { .. },
            )
            | None => false,
        },
        // Rules 310.5 / 508.1b: attacking a battle.
        P::AttackingBattle => matches!(
            x.status()?.attacking,
            Some(crate::object::AttackTarget::Battle(_))
        ),
        // Rules 508.1b / 310.5: declared attacking a battle this turn (as
        // this object, rule 400.7).
        P::AttackedBattleThisTurn => attacked_battle_this_turn(s, x.status()?.id),
        // Rules 310.9 / 310.9e: the battle's protector.
        P::ProtectedBy(wanted) => x
            .status()?
            .protector
            .is_some_and(|p| player_matches(s, *wanted, p, by)),

        // Spells and their targets.
        // Rule 115.9b: "a spell that targets [something]": its targets as
        // they are now; one that left the zone it was expected in is
        // ignored.
        P::TargetOfAbilityFrom(source) => {
            x.with_targets()?;
            s.stack.iter().any(|e| {
                !e.is_spell()
                    && e.targets.contains(&Target::Object(id))
                    && matches_now_or_last_known(s, source, e.source_object(), by)
            })
        }
        P::Targeting(wanted) => {
            x.with_targets()?;
            s.chosen_targets_of(id, false).is_some_and(|targets| {
                targets.iter().any(|t| match t {
                    Target::Object(t) => object_matches(s, wanted, *t, by),
                    Target::Player(_) | Target::Unchosen => false,
                })
            })
        }
        // Rule 115.1: "a spell that targets [a player]": one of its targets
        // is a player matching this (relative to the filter's "you").
        P::TargetingPlayer(wanted) => {
            x.with_targets()?;
            s.chosen_targets_of(id, false).is_some_and(|targets| {
                targets
                    .iter()
                    .any(|t| matches!(t, Target::Player(p) if player_matches(s, *wanted, *p, by)))
            })
        }
        // Rules 115.9 / 115.9c: "a spell that targets only [something]": the
        // number of different objects and players chosen as its targets is
        // one, and that one (115.9b: as it is now) matches.
        P::TargetsOnly(only) => {
            x.with_targets()?;
            let targets = s.chosen_targets_of(id, false).unwrap_or_default();
            matches!(only_target(targets), Some(Target::Object(t))
                if object_matches(s, only, t, by))
        }
        P::TargetsOnlyPlayer(wanted) => {
            x.with_targets()?;
            let targets = s.chosen_targets_of(id, false).unwrap_or_default();
            matches!(only_target(targets), Some(Target::Player(p))
                if s.player(p).in_game() && player_is(s, *wanted, p, by))
        }
        // Rule 115.9c: "that targets only a single permanent or player",
        // however many times.
        P::SingleTarget => {
            x.now()?;
            let targets = s.chosen_targets_of(id, true).unwrap_or_default();
            match only_target(targets) {
                Some(Target::Object(t)) => s.object(t).is_some_and(|o| o.is_on_battlefield()),
                only => only.is_some(),
            }
        }

        // Rule 115.9a: the targets chosen, whatever became of them.
        P::WithTargets => {
            x.now()?;
            has_targets(s.chosen_targets_of(id, true).unwrap_or_default())
        }

        // Rule 115.9a: "with a single target".
        P::WithSingleTarget => {
            x.now()?;
            let entry = s
                .stack
                .iter()
                .find(|e| e.is_spell() && e.source_object() == id);
            match entry {
                Some(e) => has_single_target(&e.target_specs, &e.targets),
                // One that's resolving.
                None => has_single_target(&[], s.chosen_targets_of(id, true).unwrap_or_default()),
            }
        }

        P::Source(relation) => return eval_source(*relation, x),

        // Rule 201.2: with the name of the object it refers to.
        P::SameNameAsTarget(i) => by.shares_name_with_target(s, *i, card)?,
        P::SameNameAs(what) => {
            let Some(ctx) = by.ctx else {
                by.expect_known(p);
                return None;
            };
            ctx.named(s, what)
                .is_some_and(|c| card.shares_name_with(&c))
        }
        // Rules 108.2 / 108.3: the card itself, not what it's a copy of.
        P::SameCardAs(what) => {
            let that = match (what, by.ctx) {
                (crate::effect::Objects::This, _) => by.source,
                (_, Some(ctx)) => ctx.first_of(what),
                (_, None) => {
                    by.expect_known(p);
                    return None;
                }
            };
            that.and_then(|id| s.last_known_object(id))
                .is_some_and(|o| {
                    let that = o.original_card.as_ref().unwrap_or(&o.card);
                    let (card, owner) = match x.subject {
                        Subject::Now(it) => (
                            &**it.original_card.as_ref().unwrap_or(&it.card),
                            Some(it.owner),
                        ),
                        Subject::LastKnown { owner, .. } => (card, owner),
                        Subject::Card => (card, None),
                    };
                    card.oracle_id.is_some()
                        && card.oracle_id == that.oracle_id
                        && owner.is_none_or(|owner| owner == o.owner)
                })
        }
        // Rule 702.47a: with the name of a card spliced onto that spell.
        P::SameNameAsSplicedOnto(i) => by
            .ctx?
            .names_spliced_onto_target(s, *i)
            .iter()
            .any(|n| card.has_name(n)),

        // Identity.
        P::ObjectIn(ids) => return is_one_of(ids, x),
        // What only the spell or ability being followed knows (rule
        // 608.2c); asked by anything else, they don't restrict.
        P::IsTarget(_)
        | P::AttachableBy(_)
        | P::AttachableByAll(_)
        | P::CouldProduceTypeOf(_)
        | P::AmongTargets
        | P::Affected
        | P::TargetedBy(_)
        | P::Is(_)
        | P::Became(_)
        | P::Last(_) => {
            let Some(named) = by.named_objects(s, p) else {
                by.expect_known(p);
                return None;
            };
            return is_one_of(&named, x);
        }
        // Not about the object.
        P::ForAnyPlayer => return None,
    })
}

/// Whether the probed object is one of `ids`.
fn is_one_of(ids: &[ObjectId], x: &Probe) -> Option<bool> {
    Some(match x.subject {
        Subject::Card => return None,
        // Rules 400.7g-h: an effect that let a card be cast finds the
        // spell it became as it was cast ("you may cast target creature
        // card ... When you cast it"): a spell on the stack cast
        // straight from being that object.
        Subject::Now(o) if o.zone == Zone::Stack && o.cast => {
            ids.contains(&x.id) || ids.iter().any(|id| o.came_from(*id))
        }
        // Rules 400.7 / 603.10a: "it", for an ability that looks back at a
        // permanent that left the battlefield, is that permanent: an event
        // of when it was there ("damage dealt to it this turn") is about
        // the object the card it became was.
        Subject::LastKnown { permanent, .. } => {
            ids.contains(&x.id)
                || ids
                    .iter()
                    .any(|id| x.s.last_known.get(id).is_some_and(|o| o.id == x.id))
                // "When that creature dies this turn": the event names the
                // card the creature became (603.6c).
                || (permanent
                    && (x.s.object(x.id))
                        .or_else(|| x.s.last_known.get(&x.id).map(|o| &**o))
                        .is_some_and(|o| ids.iter().any(|id| o.came_from(*id))))
        }
        Subject::Now(_) => ids.contains(&x.id),
    })
}

/// Rules 301.5 / 303.4 / 603.10a: what was attached to `host`, a permanent
/// as it last existed on the battlefield, and matched `what` then.
pub(crate) fn attached_as_it_left<'a>(
    s: &'a GameState,
    host: &'a GameObject,
    what: &'a ObjectFilter,
    by: Asker<'a>,
) -> impl Iterator<Item = &'a crate::event::LastKnown> {
    // Saves from before each one's id was kept may have fewer.
    let ids = (host.attachments_when_left.len() == host.attachment_ids_when_left.len())
        .then_some(&host.attachment_ids_when_left);
    host.attachments_when_left
        .iter()
        .enumerate()
        .filter(move |(i, a)| {
            let id = ids.map_or(ObjectId(u32::MAX), |ids| ids[*i]);
            matches_last_known(s, what, &a.card, a.controller, a.token, id, by)
        })
        .map(|(_, a)| a)
}

/// Rule 603.10a: whether `id` was attached to `host`, a permanent as it last
/// existed on the battlefield, as it left: it's still that object (an
/// Equipment that stayed there), or, rule 400.7f, the card an Aura became as
/// it was put into its owner's graveyard, at the same time or for not being
/// attached to anything any more (704.5m).
fn was_attached_as_it_left(s: &GameState, host: &GameObject, id: ObjectId) -> bool {
    let ids = &host.attachment_ids_when_left;
    if ids.contains(&id) {
        return true;
    }
    let Some(was) = s
        .object(id)
        .filter(|o| matches!(o.zone, Zone::Graveyard(_)))
        .and_then(|o| ids.iter().find(|was| o.came_from(**was)))
    else {
        return false;
    };
    s.last_known
        .get(was)
        .is_some_and(|o| o.card.has_subtype("Aura") && o.attached_to == Some(host.id))
}

/// Rules 301.5 / 303.4: the characteristics and controllers of the Auras
/// and Equipment attached to the probed permanent: now, or as it last
/// existed on the battlefield (603.10a); none for a card.
fn attachments(x: &Probe) -> Vec<(std::sync::Arc<CardDefinition>, PlayerId)> {
    match x.subject {
        Subject::Now(o) => {
            x.s.permanents()
                .filter(|a| a.attached_to == Some(o.id))
                .filter_map(|a| Some((x.s.characteristics_arc(a.id)?, a.controller)))
                .collect()
        }
        Subject::LastKnown {
            status: Some(o), ..
        } => o
            .attachments_when_left
            .iter()
            .map(|a| (a.card.clone(), a.controller))
            .collect(),
        _ => vec![],
    }
}

/// Rule 506.5: no other permanent is attacking (or blocking: `doing_it`)
/// than the probed one; for one that left the battlefield, none was as it
/// left (603.10a).
fn alone_in_combat(x: &Probe, doing_it: fn(&GameObject) -> bool) -> bool {
    match x.subject {
        Subject::LastKnown { status, .. } => status.is_some_and(|o| o.alone_in_combat_as_it_left),
        Subject::Now(_) => !x.s.permanents().any(|o| o.id != x.id && doing_it(o)),
        Subject::Card => false,
    }
}

/// `Predicate::Source`: how the object relates to the source.
fn eval_source(relation: SourceRelation, x: &Probe) -> Option<bool> {
    use SourceRelation as R;
    let (s, card, id, source) = (x.s, x.card, x.id, x.by.source);
    // Rule 400.7: a last-known object is a new object now; whether it's the
    // one that had the id `was` on the battlefield.
    let it_was = |was: Option<ObjectId>| {
        was.is_some_and(|was| s.object(id).is_some_and(|o| o.came_from(was)))
    };
    Some(match relation {
        R::Itself => match x.subject {
            Subject::Card => return None,
            // Rules 201.5 / 400.7: a spell as it was cast is "this" when
            // it's the spell the source permanent was ("the first Otter
            // spell other than [this] you've cast this turn").
            Subject::LastKnown { .. } if x.casting_from.is_some() => {
                source == Some(id)
                    || source
                        .and_then(|src| s.object(src))
                        .is_some_and(|o| o.came_from(id))
            }
            // Rules 400.7 / 603.10a: the ability of a permanent that left the
            // battlefield (a "when this dies" trigger, its source the card in
            // its new zone) refers to the permanent as it last existed there:
            // that object, under the id it had on the battlefield, is "this"
            // too ("the amount of damage dealt to it this turn").
            // Rules 603.7e / 603.10a: an ability whose source is still the
            // permanent's battlefield id (a delayed "when this creature
            // dies this turn" it created) refers to the card it became,
            // judged as it last existed.
            Subject::LastKnown { .. } => {
                source == Some(id)
                    || source
                        .and_then(|src| s.last_known.get(&src))
                        .is_some_and(|o| o.id == id)
                    || it_was(source)
            }
            _ => {
                source == Some(id)
                    || source
                        .and_then(|src| s.last_known.get(&src))
                        .is_some_and(|o| o.id == id)
            }
        },
        // Rule 201.5a: unbound (the ability wasn't granted), the source
        // itself.
        R::Granter if x.by.ctx.is_some_and(|c| c.granted_by.is_some()) => {
            let granter = x.by.ctx.and_then(|c| c.granted_by);
            return is_one_of(granter.as_slice(), x);
        }
        R::Granter => {
            x.now()?;
            source == Some(id)
        }
        // Rules 303.4m / 301.5f: "enchanted"/"equipped" means what the
        // source is attached to; rules 608.2h / 113.7a: as the source last
        // existed, once it has left the battlefield (sacrificed to pay for
        // its own ability).
        R::EnchantedOrEquipped => {
            let attached = source
                .and_then(|src| s.last_known_object(src))
                .and_then(|o| o.attached_to);
            match x.subject {
                Subject::Now(_) => attached == Some(id),
                Subject::LastKnown { .. } => attached == Some(id) || it_was(attached),
                Subject::Card => return None,
            }
        }
        R::EnchantedOrEquippedThen(then) => x.now().is_some_and(|o| o.id == then),
        // Rules 608.2h / 113.7a: as the source last existed, once it has
        // left the battlefield.
        R::AttachedToIt => {
            let gone = !x.source_object().is_some_and(|o| o.is_on_battlefield());
            source.is_some_and(|src| {
                x.status().is_some_and(|o| o.attached_to == Some(src))
                    || (gone
                        && s.last_known
                            .get(&src)
                            .is_some_and(|o| was_attached_as_it_left(s, o, id)))
            })
        }
        // Rule 603.10a: attached to the source as it last existed on the
        // battlefield.
        R::WasAttachedToIt => {
            let Some(src) = source else {
                return Some(false);
            };
            !s.object(src).is_some_and(|o| o.is_on_battlefield())
                && s.last_known
                    .get(&src)
                    .is_some_and(|o| was_attached_as_it_left(s, o, id))
        }
        // Rules 301.5 / 303.4: attached to the same object as the source.
        R::AttachedToSameObject => {
            let host = x.source_object().and_then(|o| o.attached_to);
            host.is_some() && x.status()?.attached_to == host
        }
        // "A spell that targets this": the stack entry's targets, as they
        // are now (rule 115.9b), include the source.
        R::TargetsIt => {
            x.now()?;
            source.is_some_and(|src| {
                s.stack
                    .iter()
                    .any(|e| e.source_object() == id && e.targets.contains(&Target::Object(src)))
            })
        }
        // As the object it was on the battlefield (rule 400.7); so is the
        // source, once it has left (603.10a: the two may have left at the
        // same time).
        R::DamagedByIt => {
            let as_permanent = |id| s.last_known.get(&id).map_or(id, |o| o.id);
            let damaged = match x.subject {
                Subject::Now(_) => id,
                Subject::LastKnown { .. } => as_permanent(id),
                Subject::Card => return None,
            };
            source.is_some_and(|src| {
                damaged_by_this_turn(s, damaged, src)
                    || damaged_by_this_turn(s, damaged, as_permanent(src))
            })
        }
        // Rules 509.1g-h / 506.4: blocking or blocked by the source, the
        // attacker of the two not having been removed from combat.
        R::AttackingWhatItAttacks => {
            use crate::object::AttackTarget as A;
            let its = source
                .and_then(|src| s.last_known_object(src))
                .and_then(|o| o.attacking);
            matches!(its, Some(A::Player(_) | A::Planeswalker(_))) && x.status()?.attacking == its
        }
        R::InCombatWithIt => {
            let obj = x.status()?;
            source.is_some_and(
                |src| match s.object(src).filter(|o| o.is_on_battlefield()) {
                    Some(src) => {
                        (obj.blocking.contains(&src.id) && attacking_now_or_last_known(s, src.id))
                            || (src.blocking.contains(&obj.id) && obj.is_attacking())
                    }
                    // Rule 608.2h: the source left the battlefield; "blocking
                    // it" is judged by it as it last existed (the creatures
                    // still blocking it, rules 506.4 / 510.1d), and "blocked by
                    // it" by the creatures it was blocking then.
                    None => s.last_known.get(&src).is_some_and(|lk| {
                        (obj.blocking.contains(&lk.id) && lk.is_attacking())
                            || (obj.is_attacking() && lk.blocking.contains(&obj.id))
                    }),
                },
            )
        }
        // Rule 702.122c: tapped to pay the source's crew cost this turn.
        R::CrewedIt => {
            x.now()?;
            x.source_object().is_some_and(|o| o.crewed_by.contains(&id))
        }
        // Rule 702.51c: tapped for convoke to pay for the source spell (the
        // source being that spell or the permanent it became, 400.7d); one
        // that left the battlefield since still convoked it (608.2h).
        R::ConvokedIt => {
            x.status()?;
            x.source_object()
                .is_some_and(|o| o.costs_paid.convoked.contains(&id))
        }
        // Rule 702.122c: the source was tapped to pay its crew cost this
        // turn.
        R::CrewedByIt => {
            source.is_some_and(|src| x.status().is_some_and(|o| o.crewed_by.contains(&src)))
        }
        // Rule 111.1: the object that created the source token, as it is
        // now (400.7).
        R::CreatedIt => {
            x.now()?;
            x.source_object().and_then(|o| o.created_by) == Some(id)
        }
        // Rule 611.2c: the objects affected by the effect it stands for.
        R::WhatItsAbout => {
            let about = x.source_object().and_then(|o| s.effect_giving(o));
            about.is_some_and(|e| {
                e.affected.contains(&id) || e.affected.iter().any(|was| it_was(Some(*was)))
            })
        }
        // Rule 201.5a.
        R::Named(object) => {
            x.now()?;
            object == id
        }
        // Rule 702.171c: tapped to pay the source's saddle cost this turn.
        R::SaddledIt => {
            x.now()?;
            x.source_object()
                .is_some_and(|o| o.saddled_by.contains(&id))
        }
        // Rule 607.2c: the dying object (a new object now, 400.7) was put
        // onto the battlefield with the source; compare its old id.
        R::LinkedToIt => match x.subject {
            Subject::Now(_) => linked(s, source).contains(&id),
            Subject::LastKnown { .. } => linked(s, source).iter().any(|was| it_was(Some(*was))),
            Subject::Card => return None,
        },
        // Rule 702.55b: the object the source card haunts; rules 603.10a /
        // 400.7: once it has left the battlefield, by the id it had there.
        R::HauntedByIt => {
            let haunted = x.source_object().and_then(|o| o.haunting);
            match x.subject {
                Subject::Now(_) => haunted == Some(id),
                Subject::LastKnown { .. } => it_was(haunted),
                Subject::Card => return None,
            }
        }
        // Rules 607.2a / 610.3: including cards it exiled "until it leaves
        // the battlefield".
        R::ExiledWithIt => {
            x.now()?;
            x.exiling_object()
                .is_some_and(|o| o.exiled_with.contains(&id) || o.exiled_until_leaves.contains(&id))
        }
        R::LastCreatureCardExiledWithIt => {
            x.now()?;
            x.exiling_object().is_some_and(|o| {
                o.exiled_with.iter().rev().find(|c| {
                    s.object(**c).is_some_and(|card| {
                        !card.card.is_token && card.card.has_type(CardType::Creature)
                    })
                }) == Some(&id)
            })
        }
        // Rule 702.167c: the cards exiled to pay the craft ability's cost
        // that put the source onto the battlefield, still in exile (each
        // the same object, 400.7).
        R::UsedToCraftIt => {
            x.now()?;
            x.source_object()
                .is_some_and(|o| o.crafted_with.contains(&id))
        }
        // Rules 702.66a / 400.7d: the cards its spell's delve exiled, still
        // in exile.
        R::ExiledWithDelve => {
            x.now()?;
            x.source_object().is_some_and(|o| o.delved.contains(&id))
        }
        // Rules 702.138d / 607.2: the cards its spell's escape cost exiled,
        // still in exile.
        R::ExiledWithEscape => {
            x.now()?;
            x.source_object()
                .is_some_and(|o| o.exiled_to_escape.contains(&id))
        }
        // "Of the chosen type / color / name / quality": the source's
        // as-enters choice (rule 614.12a); with no choice made, nothing
        // matches (so a search for such a card finds none, 701.23c).
        // Rule 702.73a: a changeling has every creature type (not a basic
        // land type someone chose).
        R::ChosenType => x.source_object().is_some_and(|src| {
            src.chosen_creature_type.as_ref().is_some_and(|t| {
                (x.all_creature_types() && crate::subtypes::creature_type_named(t).is_some())
                    || card.subtypes.contains(t)
            })
        }),
        // Rules 101.4 / 608.2d: known only to the resolution they were
        // chosen in (702.73a: a changeling is of each).
        R::TypeChosenThisWay => x.by.ctx.is_some_and(|ctx| {
            ctx.types_chosen
                .iter()
                .any(|t| x.all_creature_types() || card.subtypes.contains(t))
        }),
        // Rules 105.2 / 106.12a: known only to the ability that triggered.
        R::ColorOfEventMana => x.by.ctx.is_some_and(|ctx| {
            ctx.event_mana
                .iter()
                .filter_map(|m| m.color())
                .any(|c| card.colors.contains(&c))
        }),
        // Rule 607.2: the object the source's linked ability chose last;
        // rules 603.10a / 400.7: a permanent that just left the battlefield
        // is judged as it last existed there, by the id it had then ("when
        // the chosen creature leaves the battlefield").
        R::RememberedByIt => x.source_object().is_some_and(|o| {
            o.remembered.contains(&id)
                || x.status()
                    .is_some_and(|last| o.remembered.contains(&last.id))
        }),
        // Rule 205.2a: "of the chosen card type".
        R::ChosenCardType => x.source_object().is_some_and(|src| {
            src.chosen_card_type
                .is_some_and(|t| card.types.contains(&t))
        }),
        R::ChosenColor => x
            .source_object()
            .is_some_and(|src| src.chosen_color.is_some_and(|c| card.colors.contains(&c))),
        R::SecondChosenColor => x.source_object().is_some_and(|src| {
            src.second_chosen_color
                .is_some_and(|c| card.colors.contains(&c))
        }),
        R::ChosenName if x.by.ctx.is_some_and(|c| c.name_chosen().is_some()) => {
            x.by.ctx
                .and_then(|c| c.name_chosen())
                .is_some_and(|n| card.has_name(n))
        }
        R::ChosenName => x.source_object().is_some_and(|src| {
            [&src.chosen_name, &src.second_chosen_name]
                .into_iter()
                .flatten()
                .any(|n| card.has_name(n))
        }),
        R::AnyNameChosen => x
            .source_object()
            .is_some_and(|src| src.names_chosen().any(|n| card.has_name(n))),
        R::ChosenParity => x
            .source_object()
            .and_then(|o| o.chosen_parity)
            .is_some_and(|p| x.mana_value() % 2 == p),
    })
}

/// Does object `id` satisfy `filter`, evaluated for `chooser` (the "you")
/// and `source` (the object whose ability is asking, for "other")?
pub(crate) fn object_matches(
    s: &GameState,
    filter: &ObjectFilter,
    id: ObjectId,
    by: Asker,
) -> bool {
    object_matches_cast_from(s, filter, id, by, None)
}

/// `object_matches`, `casting_from` being the zone the object is being cast
/// from, if it is.
fn object_matches_cast_from(
    s: &GameState,
    filter: &ObjectFilter,
    id: ObjectId,
    by: Asker,
    casting_from: Option<Zone>,
) -> bool {
    let _layers = s.layer_session();
    let Some(obj) = s.object(id) else {
        return false;
    };
    if !zone_ok(filter.zone, obj.zone) {
        return false;
    }
    // Rule 613: current characteristics, not printed ones.
    let card = s.characteristics_arc(id);
    let Some(card) = card else {
        return false;
    };
    Probe {
        s,
        card: &card,
        id,
        zone: filter.zone,
        by,
        subject: Subject::Now(obj),
        casting_from,
        being_cast: false,
    }
    .matches(filter)
}

/// Rule 608.2h: is `spell`, which has left the stack, "that spell" to
/// `filter` (one the effect refers to: `Predicate::Is`), as it last existed
/// there?
fn spell_that_left_matches(
    s: &GameState,
    filter: &ObjectFilter,
    spell: ObjectId,
    by: Asker,
) -> bool {
    let referred_to = filter.all.iter().any(|p| matches!(p, Predicate::Is(_)));
    let was = s.last_known.get(&spell).filter(|_| referred_to);
    was.filter(|was| s.object(spell).is_none() && zone_ok(filter.zone, was.zone))
        .is_some_and(|was| {
            Probe {
                s,
                card: &was.card,
                id: spell,
                zone: filter.zone,
                by,
                subject: Subject::Now(was),
                casting_from: None,
                being_cast: false,
            }
            .matches(filter)
        })
}

/// Rule 601.3e: does object `id`, where it is now, match the filter when
/// judged by the characteristics `card` rather than its own: those a card
/// would have as the spell it's being cast as (face down, 708.4), which
/// decide whether it may be cast.
pub(crate) fn object_matches_as(
    s: &GameState,
    filter: &ObjectFilter,
    id: ObjectId,
    card: &CardDefinition,
    by: Asker,
) -> bool {
    let Some(obj) = s.object(id) else {
        return false;
    };
    if !zone_ok(filter.zone, obj.zone) {
        return false;
    }
    Probe {
        s,
        card,
        id,
        zone: filter.zone,
        by,
        subject: Subject::Now(obj),
        casting_from: None,
        being_cast: false,
    }
    .matches(filter)
}

/// Rule 607.2c: the objects the source put onto the battlefield (the source
/// as it is, or as it last existed).
fn linked(s: &GameState, source: Option<ObjectId>) -> &[ObjectId] {
    source
        .and_then(|src| s.last_known_object(src))
        .map_or(&[], |o| &o.linked_objects)
}

/// Whether a card that isn't an object in the game (one outside the game,
/// rule 400.11) has the characteristics `filter` asks for; zone, controller
/// and other game state aren't checked.
pub(crate) fn card_matches(
    s: &GameState,
    filter: &ObjectFilter,
    card: &CardDefinition,
    by: Asker,
) -> bool {
    // Rules 113.6b / 400.11c: what it says it is outside the battlefield, it
    // is outside the game too.
    let there = card
        .abilities
        .iter()
        .any(Ability::works_off_the_battlefield)
        .then(|| {
            let mut s = super::ask::trial(s);
            let id = s.new_object(card.clone(), by.controller, Zone::Outside(by.controller));
            s.characteristics_arc(id)
        })
        .flatten();
    let card = there.as_deref().unwrap_or(card);
    Probe {
        s,
        card,
        id: ObjectId(u32::MAX),
        zone: filter.zone,
        by,
        subject: Subject::Card,
        casting_from: None,
        being_cast: false,
    }
    .matches(filter)
}

/// Rule 603.10a: does a permanent that just left the battlefield match the
/// filter, judged by how it last existed there (its card, controller and
/// token-ness), with `id` being the card in its new zone? Rule 608.2h:
/// while this turn's last known information about it is kept, also by its
/// status then (tapped, attacking, counters and so on).
#[allow(clippy::too_many_arguments)]
pub(crate) fn matches_last_known(
    s: &GameState,
    filter: &ObjectFilter,
    card: &CardDefinition,
    controller: PlayerId,
    token: bool,
    id: ObjectId,
    by: Asker,
) -> bool {
    matches_snapshot(s, filter, card, controller, token, id, by, None)
}

/// Rule 111.4: does a token an effect would create match the filter, by the
/// characteristics the effect gives it? Rule 111.2: it's owned by the player
/// `creating` it, and would be under `controller`'s control.
pub(crate) fn matches_token_created(
    s: &GameState,
    filter: &ObjectFilter,
    token: &CardDefinition,
    creating: PlayerId,
    controller: PlayerId,
    by: Asker,
) -> bool {
    Probe {
        s,
        card: token,
        id: ObjectId(u32::MAX),
        zone: filter.zone,
        by,
        subject: Subject::LastKnown {
            owner: Some(creating),
            controller,
            token: true,
            copy: false,
            status: None,
            permanent: true,
        },
        casting_from: None,
        being_cast: false,
    }
    .matches(filter)
}

/// Rules 700.1 / 603.10: does object `id` match the filter by the
/// characteristics, controller and token-ness it had at a recorded event
/// (`card`, `controller`, `token`: "red sources you controlled dealt
/// damage this turn"), with its status (tapped, attacking, counters) as it
/// is now on the battlefield, or as it last existed there?
#[allow(clippy::too_many_arguments)]
pub(crate) fn matches_characteristics_then(
    s: &GameState,
    filter: &ObjectFilter,
    card: &CardDefinition,
    controller: PlayerId,
    token: bool,
    id: ObjectId,
    by: Asker,
) -> bool {
    let status = s
        .object(id)
        .filter(|o| o.zone == Zone::Battlefield)
        .or_else(|| {
            s.last_known
                .get(&id)
                .map(|o| &**o)
                .filter(|o| o.zone == Zone::Battlefield)
        });
    Probe {
        s,
        card,
        id,
        zone: filter.zone,
        by,
        subject: Subject::LastKnown {
            owner: None,
            controller,
            token,
            copy: false,
            status,
            permanent: true,
        },
        casting_from: None,
        being_cast: false,
    }
    .matches(filter)
}

/// Rules 509.1g-h / 603.10: does a creature of the block `event` match the
/// filter as it was then? (As it is now or last existed, in a save from
/// before that was recorded.)
fn matched_as_it_blocked(
    s: &GameState,
    event: &GameEvent,
    filter: &ObjectFilter,
    id: ObjectId,
    by: Asker,
) -> bool {
    match event.record_of(id) {
        Some(was) => {
            matches_characteristics_then(s, filter, &was.card, was.controller, was.token, id, by)
        }
        None => matches_now_or_last_known(s, filter, id, by),
    }
}

/// Rules 603.10 / 601.2a: a spell as it was cast (a recorded `SpellCast`
/// snapshot), which knows the zone it was cast from.
#[allow(clippy::too_many_arguments)]
pub(crate) fn matches_cast_snapshot(
    s: &GameState,
    filter: &ObjectFilter,
    card: &CardDefinition,
    controller: PlayerId,
    token: bool,
    id: ObjectId,
    by: Asker,
    from: Zone,
) -> bool {
    matches_snapshot(s, filter, card, controller, token, id, by, Some(from))
}

#[allow(clippy::too_many_arguments)]
fn matches_snapshot(
    s: &GameState,
    filter: &ObjectFilter,
    card: &CardDefinition,
    controller: PlayerId,
    token: bool,
    id: ObjectId,
    by: Asker,
    casting_from: Option<Zone>,
) -> bool {
    let status = s
        .last_known
        .get(&id)
        .map(|o| &**o)
        .filter(|o| o.zone == Zone::Battlefield);
    Probe {
        s,
        card,
        id,
        zone: filter.zone,
        by,
        subject: Subject::LastKnown {
            owner: None,
            controller,
            token,
            copy: false,
            status,
            permanent: casting_from.is_none(),
        },
        casting_from,
        being_cast: false,
    }
    .matches(filter)
}

/// Rules 603.10a / 608.2h / 700.1: does object `id`, which a recorded
/// event is about, match the filter as the event recorded it (`was`: its
/// characteristics, controller, token-ness and owner then; a spell cast
/// knows the zone it was cast from, `casting_from`)? Its status (tapped,
/// attacking, counters) is read only for a permanent that left the
/// battlefield (`left_battlefield`), as it last existed there.
#[allow(clippy::too_many_arguments)]
pub(crate) fn matches_recorded(
    s: &GameState,
    filter: &ObjectFilter,
    was: &crate::event::LastKnown,
    id: ObjectId,
    by: Asker,
    casting_from: Option<Zone>,
    left_battlefield: bool,
) -> bool {
    let status = s
        .last_known
        .get(&id)
        .map(|o| &**o)
        .filter(|o| left_battlefield && o.zone == Zone::Battlefield);
    Probe {
        s,
        card: &was.card,
        id,
        zone: filter.zone,
        by,
        subject: Subject::LastKnown {
            owner: was.owner,
            controller: was.controller,
            token: was.token,
            copy: was.copy,
            status,
            permanent: left_battlefield,
        },
        casting_from,
        being_cast: false,
    }
    .matches(filter)
}

/// Rules 601.2a / 601.2f: does a card `player` is casting match the
/// filter ("spells you cast from anywhere other than your hand cost {1}
/// less")? The card is a spell on the stack by the time its total cost is
/// determined, cast from `from`; it's judged by its characteristics as a
/// spell, with the continuous effects that apply to it as one (601.3e), and
/// with `player` as its controller.
pub(crate) fn matches_as_cast(
    s: &GameState,
    filter: &ObjectFilter,
    card: &CardDefinition,
    player: PlayerId,
    id: ObjectId,
    from: Zone,
    by: Asker,
) -> bool {
    let spell = crate::layers::as_spell(s, card, player, id);
    matches_with_characteristics(s, filter, &spell, player, id, from, by)
}

/// `matches_as_cast`, `card` being the characteristics to judge it by.
pub(crate) fn matches_with_characteristics(
    s: &GameState,
    filter: &ObjectFilter,
    card: &CardDefinition,
    player: PlayerId,
    id: ObjectId,
    from: Zone,
    by: Asker,
) -> bool {
    Probe {
        s,
        card,
        id,
        zone: filter.zone,
        by,
        subject: Subject::LastKnown {
            owner: None,
            controller: player,
            token: card.is_token,
            copy: s.object(id).is_some_and(|o| o.is_copy),
            status: None,
            permanent: false,
        },
        casting_from: Some(from),
        being_cast: true,
    }
    .matches(filter)
}

/// All objects matching `filter`, in timestamp order.
pub(crate) fn matching_objects(s: &GameState, filter: &ObjectFilter, by: Asker) -> Vec<ObjectId> {
    let matches = |id: &ObjectId| object_matches(s, filter, *id, by);
    // Rule 614.12: a permanent whose entering is still being worked out isn't
    // among those on the battlefield (`without_on_battlefield`).
    let mut ids: Vec<ObjectId> = match filter.zone {
        FilterZone::Battlefield => s.battlefield.iter().copied().filter(matches).collect(),
        FilterZone::Any => {
            let entering =
                |o: &GameObject| o.zone == Zone::Battlefield && !s.battlefield.contains(&o.id);
            let there = s.objects.values().filter(|o| !entering(o));
            there.map(|o| o.id).filter(matches).collect()
        }
        _ => s.objects.keys().copied().filter(matches).collect(),
    };
    ids.sort_by_key(|id| s.object(*id).map(|o| o.timestamp).unwrap_or(0));
    ids
}

/// Rules 115.9a / 601.2d: whether one target was chosen, once (a divided
/// effect lists it once for each unit).
pub(crate) fn has_single_target(specs: &[TargetSpec], targets: &[Target]) -> bool {
    chosen_places(specs, targets).len() == 1
}

/// Rule 115.9a: whether one or more targets were chosen.
pub(crate) fn has_targets(targets: &[Target]) -> bool {
    targets.iter().any(|t| *t != Target::Unchosen)
}

/// The spell (by its card) or ability (by its `ability_id`) `id` on the
/// stack.
pub(crate) fn stack_entry(s: &GameState, id: ObjectId) -> Option<&crate::stack::StackEntry> {
    s.stack
        .iter()
        .find(|e| e.ability_id == Some(id) || (e.is_spell() && e.source_object() == id))
}

/// The different targets among `targets` chosen for the spec at `i` (a
/// divided effect lists one once for each unit, rule 601.2d).
pub(crate) fn chosen_for(specs: &[TargetSpec], targets: &[Target], i: usize) -> Vec<Target> {
    let last = specs.len().saturating_sub(1);
    chosen_places(specs, targets)
        .iter()
        .filter(|place| place[0].min(last) == i)
        .map(|place| targets[place[0]])
        .collect()
}

/// Rules 601.2c / 115.7 / 707.10c: the `target_specs` of `entry`, as its
/// targets are changed or chosen anew: each asks for just as many as it has.
/// Their number was settled as it was cast, activated or put onto the stack
/// (for a copy, as the original was), whatever it would be now.
pub(crate) fn settled_specs(entry: &crate::stack::StackEntry) -> Vec<TargetSpec> {
    let specs = &entry.target_specs;
    let places = chosen_places(specs, &entry.targets);
    let last = specs.len().saturating_sub(1);
    specs
        .iter()
        .enumerate()
        .map(|(i, spec)| {
            let its = places.iter().filter(|place| place[0].min(last) == i);
            let units = its.clone().map(Vec::len).sum();
            spec.clone().settled(its.count(), units)
        })
        .collect()
}

/// Rules 115.7 / 707.10c: the question which new targets the spell or
/// ability at stack index `at` gets, `specs` being its `settled_specs`; none
/// when it has no targets, as it can't be given any.
pub(crate) fn new_targets(
    s: &GameState,
    at: usize,
    specs: Vec<TargetSpec>,
    must_change: bool,
    copy: bool,
) -> Option<crate::state::EffectChoice> {
    let current = s.stack.get(at)?.targets.clone();
    has_targets(&current).then_some(crate::state::EffectChoice::NewTargets {
        entry: at,
        specs,
        current,
        must_change,
        copy,
    })
}

/// Rule 115.7: every legal target the one target of `entry` at `place`
/// (one of its `chosen_places`) could be, the others staying as they are;
/// the one it has now included when it's legal still.
pub(crate) fn target_options(
    s: &GameState,
    entry: &crate::stack::StackEntry,
    place: &[usize],
) -> Vec<Target> {
    let _layers = s.layer_session();
    let specs = &settled_specs(entry);
    let Some(spec) = specs.get(place[0].min(specs.len().saturating_sub(1))) else {
        return vec![];
    };
    let source = Some(entry.source_object());
    let mut ctx = ResolutionContext::new(entry.controller, entry.source_object());
    ctx.x = entry.x;
    ctx.event_amount = entry.event_amount;
    let mut legal = s.legal_targets_for(spec, entry.controller, source, entry.targeted_by());
    legal.retain(|new| {
        let mut targets = entry.targets.clone();
        for &i in place {
            targets[i] = *new;
        }
        validate_new_targets(
            s,
            specs,
            &targets,
            &entry.targets,
            entry.controller,
            source,
            entry.targeted_by(),
        )
        .is_ok()
            && check_target_set(s, specs, &targets, &ctx).is_ok()
    });
    legal
}

/// The targets chosen for `specs`, each by the places it takes in `targets`:
/// one, or one for each unit of a divided effect (rule 601.2d).
pub(crate) fn chosen_places(specs: &[TargetSpec], targets: &[Target]) -> Vec<Vec<usize>> {
    let spec_of = |i: usize| i.min(specs.len().saturating_sub(1));
    let mut places: Vec<Vec<usize>> = vec![];
    for (i, target) in targets.iter().enumerate() {
        if *target == Target::Unchosen {
            continue;
        }
        let divided = specs.get(spec_of(i)).is_some_and(TargetSpec::is_divided);
        match places.iter_mut().find(|place| {
            divided && spec_of(place[0]) == spec_of(i) && targets[place[0]] == *target
        }) {
            Some(place) => place.push(i),
            None => places.push(vec![i]),
        }
    }
    places
}

/// Rule 115.7f: whether an effect divided among the targets keeps its
/// original division as `old` become `new`: the units one target had go
/// together to one target, and units different targets had still do.
pub(crate) fn division_kept(specs: &[TargetSpec], old: &[Target], new: &[Target]) -> bool {
    if !specs.last().is_some_and(TargetSpec::is_divided) {
        return true;
    }
    let units = specs.len() - 1..old.len();
    new.len() == old.len()
        && units.clone().all(|i| {
            units
                .clone()
                .all(|j| (old[i] == old[j]) == (new[i] == new[j]))
        })
}

/// Rules 115.7d / 115.7f: `new` targets for something that has the `old`
/// ones, as many, in the places of those they replace. The order in which a
/// last "any number" spec's are named says nothing: one that it has already
/// stays where it was, and what's divided among them stays divided as it was
/// (`None` if it can't).
pub(crate) fn in_their_places(
    specs: &[TargetSpec],
    old: &[Target],
    new: &[Target],
) -> Option<Vec<Target>> {
    let last = specs.len().saturating_sub(1);
    let places = |targets: &[Target]| -> Vec<Vec<usize>> {
        let all = chosen_places(specs, targets).into_iter();
        all.filter(|place| place[0] >= last).collect()
    };
    let mut named = places(new);
    let mut out = new.to_vec();
    let (stay, change): (Vec<_>, Vec<_>) = places(old).into_iter().partition(|place| {
        let same = |p: &Vec<usize>| new[p[0]] == old[place[0]] && p.len() == place.len();
        let found = named.iter().position(same);
        found.map(|i| named.remove(i)).is_some()
    });
    for i in stay.into_iter().flatten() {
        out[i] = old[i];
    }
    for place in change {
        let i = named.iter().position(|p| p.len() == place.len())?;
        let target = new[named.remove(i)[0]];
        for i in place {
            out[i] = target;
        }
    }
    named.is_empty().then_some(out)
}

/// The most sets of new targets `every_target_can_change` tries.
const NEW_TARGET_SETS: usize = 5_000;

/// Rules 115.7a / 115.7e: whether every target of `entry` can be changed to
/// another legal target, all at once (only the final set counts: two of
/// them may change places); false when it has none.
pub(crate) fn every_target_can_change(s: &GameState, entry: &crate::stack::StackEntry) -> bool {
    let _layers = s.layer_session();
    let specs = &settled_specs(entry);
    let places = chosen_places(specs, &entry.targets);
    if places.is_empty() || specs.is_empty() {
        return false;
    }
    let source = Some(entry.source_object());
    let mut ctx = ResolutionContext::new(entry.controller, entry.source_object());
    ctx.x = entry.x;
    ctx.event_amount = entry.event_amount;
    let spec_of = |place: usize| places[place][0].min(specs.len() - 1);
    let options: Vec<Vec<Target>> = places
        .iter()
        .enumerate()
        .map(|(place, at)| {
            let spec = &specs[spec_of(place)];
            let mut legal =
                s.legal_targets_for(spec, entry.controller, source, entry.targeted_by());
            legal.retain(|t| *t != entry.targets[at[0]]);
            legal
        })
        .collect();
    // Rule 115.3: one instance of the word "target" takes different ones.
    let word = |place: usize| {
        specs[..=spec_of(place)]
            .iter()
            .filter(|spec| spec.separate_word)
            .count()
    };
    let is_legal = |new: &[Target]| {
        validate_new_targets(
            s,
            specs,
            new,
            &entry.targets,
            entry.controller,
            source,
            entry.targeted_by(),
        )
        .is_ok()
            && division_kept(specs, &entry.targets, new)
            && check_target_set(s, specs, new, &ctx).is_ok()
    };
    // Every way to choose them, one place after another.
    let mut chosen: Vec<usize> = vec![0];
    let mut tried = 0;
    while let Some(&option) = chosen.last() {
        let place = chosen.len() - 1;
        let Some(target) = options[place].get(option) else {
            chosen.pop();
            if let Some(before) = chosen.last_mut() {
                *before += 1;
            }
            continue;
        };
        let taken = (0..place)
            .any(|other| word(other) == word(place) && options[other][chosen[other]] == *target);
        if !taken && place + 1 < places.len() {
            chosen.push(0);
            continue;
        }
        if !taken {
            let mut new = entry.targets.clone();
            for (place, at) in places.iter().enumerate() {
                for &i in at {
                    new[i] = options[place][chosen[place]];
                }
            }
            if is_legal(&new) {
                return true;
            }
            tried += 1;
            if tried == NEW_TARGET_SETS {
                return false;
            }
        }
        chosen[place] += 1;
    }
    false
}

/// Rule 115.1: whether `target` may be chosen for `spec` by `chooser`, for
/// a spell (`by_what`, 115.1a-b: the spell is `source`) or an ability of
/// `source` (115.1c-d).
pub(crate) fn is_legal_target(
    s: &GameState,
    spec: &TargetSpec,
    target: Target,
    by: Asker,
    by_what: TargetedBy,
) -> bool {
    let (chooser, source) = (by.controller, by.source);
    let _layers = s.layer_session();
    match (target, &spec.filter) {
        (Target::Unchosen, _) => false,
        (Target::Player(p), TargetFilter::Player(filter)) => {
            s.has_player(p)
                && s.player(p).in_game()
                && player_matches(s, *filter, p, by)
                && !player_untargetable(s, p, chooser, source, by_what)
        }
        (Target::Player(p), TargetFilter::AnyTarget | TargetFilter::PlayerOrPlaneswalker) => {
            s.has_player(p)
                && s.player(p).in_game()
                && !player_untargetable(s, p, chooser, source, by_what)
        }
        (Target::Object(id), TargetFilter::PlayerOrPlaneswalker) => {
            let filter = ObjectFilter::permanent().with_type(CardType::Planeswalker);
            object_matches(s, &filter, id, by)
                && !hexproof_blocks(s, id, chooser, source, by_what)
                && !protected_from_except(s, id, source, Protection::Targeting(by_what))
                && !cant_be_targeted(s, id, source, spec, by_what)
        }
        // Rule 115.1d: an activated or triggered ability on the stack, of a
        // controller and (as it is, or last existed) a source as stated.
        (Target::Object(id), TargetFilter::StackAbility { .. }) => {
            on_stack_as_described(s, &spec.filter, id, by)
        }
        (Target::Player(_), TargetFilter::StackAbility { .. }) => false,
        // Rules 115.1 / 601.2c: "target player who [condition]".
        (Target::Player(p), TargetFilter::PlayerWhere { who, condition, .. }) => {
            let plain = TargetSpec {
                filter: TargetFilter::Player(*who),
                ..spec.clone()
            };
            is_legal_target(s, &plain, target, by, by_what) && {
                let mut ctx = ResolutionContext::new(chooser, source.unwrap_or(ObjectId(u32::MAX)));
                ctx.that_player = Some(p);
                crate::engine::resolve::condition_holds_with(s, condition, &ctx)
            }
        }
        (Target::Object(_), TargetFilter::PlayerWhere { .. }) => false,
        // Rule 115.1: one "target" naming several kinds of things.
        (_, TargetFilter::AnyOf(filters)) => filters.iter().any(|f| {
            let one = TargetSpec {
                filter: f.clone(),
                ..spec.clone()
            };
            is_legal_target(s, &one, target, by, by_what)
        }),
        (_, TargetFilter::AllOf(filters)) => filters.iter().all(|f| {
            let one = TargetSpec {
                filter: f.clone(),
                ..spec.clone()
            };
            is_legal_target(s, &one, target, by, by_what)
        }),
        (Target::Player(_), TargetFilter::Object(_)) => false,
        (Target::Object(_), TargetFilter::Player(_)) => false,
        (Target::Object(id), TargetFilter::AnyTarget) => {
            let filter = ObjectFilter::permanent()
                .with_type(CardType::Creature)
                .with_type(CardType::Planeswalker)
                .with_type(CardType::Battle);
            object_matches(s, &filter, id, by)
                && !hexproof_blocks(s, id, chooser, source, by_what)
                && !protected_from_except(s, id, source, Protection::Targeting(by_what))
                && !cant_be_targeted(s, id, source, spec, by_what)
        }
        (Target::Object(id), TargetFilter::Object(filter)) => {
            // Rule 115.5: a spell or ability can't target itself.
            if source == Some(id) && s.object(id).is_some_and(|o| o.zone == Zone::Stack) {
                return false;
            }
            object_matches(s, filter, id, by)
                && !hexproof_blocks(s, id, chooser, source, by_what)
                && !protected_from_except(s, id, source, Protection::Targeting(by_what))
                && !cant_be_targeted(s, id, source, spec, by_what)
                // Rule 303.4a: an Aura spell's target is what it could
                // enchant, "can't be enchanted by" effects included.
                && !(by_what.is_spell()
                    && source.is_some_and(|aura| {
                        enchant_filter_of(s, aura).is_some()
                            && cant_be_enchanted_by(s, id, aura)
                    }))
        }
    }
}

/// Rule 303.4c: whether an effect says `id` can't be enchanted by the
/// Aura `aura` (`StaticAbility::CantBeEnchanted`, "can't be enchanted by
/// other Auras").
pub(crate) fn cant_be_enchanted_by(s: &GameState, id: ObjectId, aura: ObjectId) -> bool {
    use crate::ability::StaticAbility;
    let _layers = s.layer_session();
    let attached = s.object(aura).is_some_and(|a| a.attached_to == Some(id));
    s.static_sources().any(|o| {
        s.active_statics(o).iter().any(|st| {
            matches!(st, StaticAbility::CantBeEnchanted { filter, by, keeps_attached }
                if !(*keeps_attached && attached)
                    && object_matches(s, filter, id, Asker::new(o.controller, Some(o.id)))
                    && matches_ignoring_zone(s, by, aura, Asker::new(o.controller, Some(o.id))))
        })
    })
}

/// Rules 303.4c-d / 701.3a: whether the Aura `aura`, controlled by
/// `controller`, could legally enchant the permanent `id`: its enchant
/// ability allows it, it isn't the Aura itself, and no effect says it
/// can't be enchanted by it (protection is judged separately, 702.16c).
pub(crate) fn can_enchant(
    s: &GameState,
    aura: ObjectId,
    id: ObjectId,
    controller: PlayerId,
) -> bool {
    let Some(filter) = enchant_filter_of(s, aura) else {
        return false;
    };
    id != aura
        && object_matches(s, &filter, id, Asker::new(controller, Some(aura)))
        && !cant_be_enchanted_by(s, id, aura)
}

/// Rules 701.3a-b: whether the Aura, Equipment or Fortification `what`,
/// controlled by `controller`, could be attached to the permanent `to`: it
/// could enchant (303.4), equip (301.5) or fortify (301.6) it, and `to`
/// hasn't protection from it (702.16c-d; also when that protection
/// "doesn't remove" Auras already on it, 702.16n). `as_creature`: a
/// planeswalker is equipped as though it were a creature (702.6e). An
/// object that's none of the three can't be attached.
pub(crate) fn can_attach(
    s: &GameState,
    what: ObjectId,
    to: ObjectId,
    controller: PlayerId,
    as_creature: bool,
) -> bool {
    // Rules 303.4 / 613.1f: an Aura by its current characteristics (an
    // enchantment that "becomes an Aura with enchant creature").
    let fits = if enchant_filter_of(s, what).is_some() {
        can_enchant(s, what, to, controller)
    } else if crate::mechanics::fortify::is_fortification(s, what) {
        // Rule 301.6: a Fortification can be attached only to a land (and
        // one that's also a creature can't fortify).
        crate::mechanics::fortify::can_fortify(s, what, to)
    } else {
        // Rule 301.5c: an Equipment that's also a creature (unless it has
        // reconfigure, 702.151), or has lost the subtype, can't equip a
        // creature.
        let equipment = s
            .characteristics_arc(what)
            .is_some_and(|c| c.subtypes.iter().any(|t| t == "Equipment"))
            && (!s.is_creature(what) || crate::mechanics::reconfigure::has_reconfigure(s, what));
        // Rule 702.6e: equip planeswalker attaches it to a planeswalker as
        // though that planeswalker were a creature.
        let creature = s.is_creature(to)
            || (as_creature
                && s.characteristics_arc(to)
                    .is_some_and(|c| c.has_type(CardType::Planeswalker)));
        // Rule 701.3a: "can be attached only to [filter]".
        equipment && to != what && creature && s.attach_only_to_allows(what, to)
    };
    fits && !protected_from(s, to, Some(what))
}

/// Rules 303.4a / 702.5a: what this Aura's enchant ability allows it to
/// enchant: its own (printed) enchant ability; or, for an object an effect
/// makes an Aura, the one it's given: as it will be once it enters (rule
/// 611.2e: "it's an Aura enchantment with enchant creature you control",
/// `GameState::entering_with`, which may also take its own away), or as it
/// is with continuous effects applied (613.1f). `None` for an object that
/// isn't an Aura.
pub(crate) fn enchant_filter_of(s: &GameState, aura: ObjectId) -> Option<ObjectFilter> {
    let o = s.object(aura)?;
    let printed = o.card.enchant_filter().cloned();
    let pending: Vec<&crate::effect::CharacteristicChanges> = s
        .entering_with
        .iter()
        .filter(|(x, _)| *x == aura)
        .map(|(_, c)| c)
        .collect();
    if !pending.is_empty() {
        let given = pending.iter().rev().find_map(|c| {
            c.add_abilities.iter().find_map(|a| match a {
                crate::ability::Ability::Enchant(f) => Some(f.clone()),
                _ => None,
            })
        });
        let loses_own = pending.iter().any(|c| {
            c.lose_all_abilities
                || c.lose_abilities
                    .iter()
                    .any(|a| matches!(a, crate::ability::Ability::Enchant(_)))
        });
        return given.or(if loses_own { None } else { printed });
    }
    // Rule 205.3h: a permanent that has stopped being an Aura ("return it as
    // a non-Aura enchantment") enchants nothing.
    if printed.is_some()
        && o.is_on_battlefield()
        && s.characteristics_arc(aura)
            .is_some_and(|c| !c.subtypes.iter().any(|t| t == "Aura"))
    {
        return None;
    }
    if printed.is_some() {
        // Rule 613.1f: an effect may have given it another ("it loses
        // 'enchant creature card in a graveyard' and gains 'enchant
        // creature put onto the battlefield with this Aura'").
        let given = s
            .continuous_effects
            .iter()
            .rev()
            .find_map(|e| match &e.kind {
                crate::state::ContinuousEffectKind::Characteristics(c)
                    if e.affected.contains(&aura) =>
                {
                    c.add_abilities.iter().find_map(|a| match a {
                        crate::ability::Ability::Enchant(f) => Some(f.clone()),
                        _ => None,
                    })
                }
                _ => None,
            });
        return given.or(printed);
    }
    // Rule 702.103b: a bestowed Aura spell has enchant creature too.
    if !o.is_on_battlefield() && !o.bestowed {
        return None;
    }
    s.characteristics_arc(aura)
        .and_then(|c| c.enchant_filter().cloned())
}

/// Rule 702.16b: an object with protection from [quality] can't be
/// targeted, damaged, enchanted/equipped or blocked by sources matching
/// that quality ("everything" is a filter matching anything, 702.16j).
/// 702.16a: the quality is any characteristic (a filter); 702.16g: "from A
/// and from B" is two protection abilities; 702.16m: several instances
/// from one quality are redundant (any one suffices).
pub(crate) fn protected_from(s: &GameState, id: ObjectId, source: Option<ObjectId>) -> bool {
    protected_from_except(s, id, source, Protection::Any)
}

/// Rule 702.16b: whether protection prevents the damage `source` would deal
/// to `id`: as `protected_from`, but of a source of damage an effect makes
/// colorless (`StaticAbility::ColorlessDamageSources`) it isn't asked what
/// colors it is.
pub(crate) fn protected_from_damage_by(s: &GameState, id: ObjectId, source: ObjectId) -> bool {
    let from = if crate::engine::damage::colorless_source(s, source) {
        Protection::ColorlessDamage
    } else {
        Protection::Any
    };
    protected_from_except(s, id, Some(source), from)
}

/// Rules 702.16n / 702.16p: whether the Aura or Equipment `attached` can't
/// stay attached to `id` because of protection, not counting protection
/// whose effect "doesn't remove" it.
pub(crate) fn protection_removes(s: &GameState, id: ObjectId, attached: ObjectId) -> bool {
    protected_from_except(s, id, Some(attached), Protection::Staying)
}

/// Rule 702.16p: whether `what`, attached to `host`, is one of the
/// permanents matching `keeps` that already were when the protection the
/// Aura `granter` grants started to apply.
fn kept_attached(
    s: &GameState,
    granter: ObjectId,
    host: ObjectId,
    keeps: &ObjectFilter,
    what: ObjectId,
) -> bool {
    let Some(aura) = s.object(granter) else {
        return false;
    };
    let already = match &aura.already_attached {
        Some(already) if already.to == host => already.objects.contains(&what),
        // It has only just started to apply: whatever is attached was.
        _ => s.object(what).is_some_and(|o| o.attached_to == Some(host)),
    };
    already && matches_ignoring_zone(s, keeps, what, Asker::new(aura.controller, Some(granter)))
}

/// Rule 702.16p: records, for each Aura granting a protection that keeps
/// what's already attached, what was as its effect started to apply to the
/// permanent it's on, less what has left it since; forgets it once the
/// effect no longer applies.
pub(crate) fn record_already_attached(s: &mut GameState) {
    let mut changes = vec![];
    let layers = s.layer_session();
    for aura in s.permanents() {
        let applies_to = aura.attached_to.filter(|host| {
            s.ability_list(*host).iter().any(|a| {
                matches!(a, Ability::ProtectionKeepingAttached { granter, .. }
                    if *granter == Some(aura.id))
            })
        });
        let now = applies_to.map(|host| {
            let on_it = |id: &ObjectId| s.object(*id).is_some_and(|o| o.attached_to == Some(host));
            let objects = match &aura.already_attached {
                Some(already) if already.to == host => {
                    already.objects.iter().copied().filter(on_it).collect()
                }
                _ => s.permanents().map(|o| o.id).filter(on_it).collect(),
            };
            crate::object::AlreadyAttached { to: host, objects }
        });
        if now != aura.already_attached {
            changes.push((aura.id, now));
        }
    }
    drop(layers);
    for (aura, now) in changes {
        if let Some(o) = s.object_mut(aura) {
            o.already_attached = now;
        }
    }
}

/// What protection is asked about (rule 702.16b).
#[derive(Copy, Clone, PartialEq, Eq)]
enum Protection {
    /// Damage, blocking, attaching.
    Any,
    /// Being the target of a spell or ability.
    Targeting(TargetedBy),
    /// Damage from a source an effect makes colorless.
    ColorlessDamage,
    /// An Aura or Equipment already attached staying so (702.16n, 702.16p).
    Staying,
}

fn protected_from_except(
    s: &GameState,
    id: ObjectId,
    source: Option<ObjectId>,
    what: Protection,
) -> bool {
    let _layers = s.layer_session();
    use crate::ability::Ability;
    let Some(src) = source else { return false };
    // Rule 702.16b: protection works for permanents (and players); a spell
    // or a card in another zone with the ability isn't protected.
    if !s.object(id).is_some_and(|o| o.is_on_battlefield()) {
        return false;
    }
    let you = s.object(id).map(|o| o.controller).unwrap_or(PlayerId(0));
    let from_it = |filter: &ObjectFilter| {
        let by = Asker::new(you, Some(id));
        match what {
            Protection::ColorlessDamage => {
                let filter = crate::engine::damage::asked_of_colorless(filter);
                source_matches(s, &filter, src, by, None)
            }
            Protection::Targeting(by_what) => source_matches(s, filter, src, by, Some(by_what)),
            Protection::Any | Protection::Staying => source_matches(s, filter, src, by, None),
        }
    };
    s.ability_list(id).iter().any(|a| match a {
        Ability::ProtectionFrom(filter) => from_it(filter),
        Ability::ProtectionKeepingAuras { from, keeps } => {
            from_it(from)
                && !(what == Protection::Staying
                    && matches_ignoring_zone(s, keeps, src, Asker::new(you, Some(id))))
        }
        Ability::ProtectionKeepingAttached {
            from,
            keeps,
            granter,
        } => {
            from_it(from)
                && !(what == Protection::Staying
                    && granter.is_some_and(|g| kept_attached(s, g, id, keeps, src)))
        }
        _ => false,
    })
}

/// Rule 702.11b: hexproof permanents can't be targeted by opponents;
/// 702.11d: "hexproof from [color]" only against sources of that color, and
/// "hexproof from activated and triggered abilities" not by spells.
fn hexproof_blocks(
    s: &GameState,
    id: ObjectId,
    chooser: PlayerId,
    source: Option<ObjectId>,
    by_what: TargetedBy,
) -> bool {
    let _layers = s.layer_session();
    let Some(obj) = s.object(id) else {
        return false;
    };
    if obj.zone != Zone::Battlefield {
        return false;
    }
    // Rule 702.18a: shroud stops everyone, its controller included.
    if s.has_keyword(id, Keyword::Shroud) && !ignores_shroud(s, chooser, id) {
        return true;
    }
    if obj.controller == chooser {
        return false;
    }
    let has_hexproof = s.has_keyword(id, Keyword::Hexproof);
    let from = |a: &crate::ability::Ability| {
        use crate::ability::Ability;
        matches!(a, Ability::HexproofFrom(_) | Ability::HexproofFromAbilities)
    };
    let has_hexproof_from = || s.ability_list(id).iter().any(from);
    // Rule 702.11e: targeting "as though it didn't have hexproof" covers
    // "hexproof from" too.
    if (has_hexproof || has_hexproof_from()) && ignores_hexproof(s, chooser, Target::Object(id)) {
        return false;
    }
    if has_hexproof {
        return true;
    }
    // Rule 702.11e: losing hexproof loses "hexproof from" too: these are the
    // current abilities (layer 6). 702.11f: "from A and from B" is two such
    // abilities. The object with the ability is its "this" ("hexproof from
    // the chosen color", rule 607.2d).
    s.ability_list(id).iter().any(|a| match a {
        crate::ability::Ability::HexproofFrom(filter) => source.is_some_and(|src| {
            source_matches(s, filter, src, Asker::new(chooser, Some(id)), Some(by_what))
        }),
        crate::ability::Ability::HexproofFromAbilities => !by_what.is_spell(),
        _ => false,
    })
}

/// Whether each list can be given one of its own card types, no type
/// given twice (a matching, by augmenting paths).
fn distinct_representatives(types: &[Vec<CardType>]) -> bool {
    fn augment(
        i: usize,
        types: &[Vec<CardType>],
        seen: &mut Vec<CardType>,
        owner: &mut Vec<(CardType, usize)>,
    ) -> bool {
        for t in &types[i] {
            if seen.contains(t) {
                continue;
            }
            seen.push(*t);
            let holder = owner.iter().find(|(x, _)| x == t).map(|(_, j)| *j);
            if holder.is_none_or(|j| augment(j, types, seen, owner)) {
                owner.retain(|(x, _)| x != t);
                owner.push((*t, i));
                return true;
            }
        }
        false
    }
    let mut owner = vec![];
    (0..types.len()).all(|i| augment(i, types, &mut vec![], &mut owner))
}

/// Whether `it` says anything about a target chosen for the same spell or
/// ability.
pub(crate) fn refers_to_targets(it: &(impl Walk + Clone)) -> bool {
    struct AllTargets(bool);
    impl Visitor for AllTargets {
        fn objects(&mut self, o: &mut crate::effect::Objects) -> bool {
            self.0 |= *o == crate::effect::Objects::EachTarget;
            true
        }
    }
    let mut it = it.clone();
    let mut all = AllTargets(false);
    it.walk(&mut all);
    let mut found = all.0;
    crate::walk::each_target_index(&mut it, &mut |_| found = true);
    found
}

/// Whether `spec` describes its target by another one ("target opponent and
/// up to one target creature they control": rule 601.2c).
pub(crate) fn described_by_targets(spec: &TargetSpec) -> bool {
    refers_to_targets(&spec.filter)
}

/// Checks a full set of chosen targets against the specs of a spell or
/// ability being put on the stack (rule 601.2c). Targets fill the specs in
/// order; optional ("up to") specs may be left unfilled at the end, or
/// before a chosen one with `Target::Unchosen`.
pub(crate) fn validate_targets(
    s: &GameState,
    specs: &[TargetSpec],
    targets: &[Target],
    chooser: PlayerId,
    source: Option<ObjectId>,
    by_what: TargetedBy,
) -> Result<(), InvalidAction> {
    check_targets(s, specs, targets, None, chooser, source, by_what)
}

/// Rules 115.7d / 115.7e: new targets chosen for a spell or ability that
/// had `original` (one per slot): a target left as it was may stay even if
/// it's illegal now, a changed one must be legal, and only the final set is
/// evaluated, so the changes mustn't make the targets illegal together
/// (the same object twice for one "target", 115.3; "from a single
/// graveyard"; "controlled by different players").
pub(crate) fn validate_new_targets(
    s: &GameState,
    specs: &[TargetSpec],
    targets: &[Target],
    original: &[Target],
    chooser: PlayerId,
    source: Option<ObjectId>,
    by_what: TargetedBy,
) -> Result<(), InvalidAction> {
    check_targets(s, specs, targets, Some(original), chooser, source, by_what)
}

fn check_targets(
    s: &GameState,
    specs: &[TargetSpec],
    targets: &[Target],
    original: Option<&[Target]>,
    chooser: PlayerId,
    source: Option<ObjectId>,
    by_what: TargetedBy,
) -> Result<(), InvalidAction> {
    let _layers = s.layer_session();
    // Whether the target at `i` was left as it was (only for new targets).
    let kept = |i: usize| original.is_some_and(|o| o.get(i) == targets.get(i));
    // Rule 601.2c: an "if able" target with no legal choice isn't required.
    let has_choice = |spec: &TargetSpec| any_legal_target(s, spec, chooser, source, by_what);
    // Rules 601.2d / 115.6: "[total] divided as you choose among any number
    // of targets" takes as many targets as the total allows, or none;
    // `check_target_set` checks that number against the total.
    let needed = |spec: &TargetSpec| {
        !(spec.any_number && spec.is_divided()) && spec.required(|| has_choice(spec))
    };
    let required = specs.iter().filter(|t| needed(t)).count();
    // "Any number of targets": the last spec absorbs every extra target
    // (rule 115.7f / 601.2d for divided effects: one entry per unit).
    let open = specs.last().is_some_and(|spec| spec.any_number);
    if targets.len() < required || (!open && targets.len() > specs.len()) {
        return Err(InvalidAction::WrongTargetCount {
            expected: required,
            got: targets.len(),
        });
    }
    // Rule 601.2c: a required target after optional ones left out still
    // needs its place filled.
    if let Some(missing) = (targets.len()..specs.len()).find(|i| needed(&specs[*i])) {
        return Err(InvalidAction::WrongTargetCount {
            expected: missing + 1,
            got: targets.len(),
        });
    }
    let spec_for = |index: usize| &specs[index.min(specs.len() - 1)];
    if open && let Some(last) = specs.last() {
        let taken = &targets[(specs.len() - 1).min(targets.len())..];
        let bad = || InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-targets-not-together"),
        };
        if last.distinct_controllers {
            let controllers: Vec<Option<PlayerId>> = taken
                .iter()
                .map(|t| match t {
                    Target::Object(id) => s.object(*id).map(|o| o.controller),
                    Target::Player(p) => Some(*p),
                    Target::Unchosen => None,
                })
                .collect();
            if (1..controllers.len()).any(|i| controllers[..i].contains(&controllers[i])) {
                return Err(bad());
            }
        }
        // Rule 205.2a: each target is assigned a card type of its own.
        if last.one_per_card_type {
            let types: Vec<Vec<CardType>> = taken
                .iter()
                .map(|t| match t {
                    Target::Object(id) => s
                        .characteristics_arc(*id)
                        .map(|c| c.types.clone())
                        .unwrap_or_default(),
                    Target::Player(_) | Target::Unchosen => vec![],
                })
                .collect();
            if !distinct_representatives(&types) {
                return Err(bad());
            }
        }
    }
    for (index, target) in targets.iter().enumerate() {
        let spec = spec_for(index);
        // Rule 601.2c: an optional target may be left unchosen, even with
        // one chosen for a spec after it.
        if *target == Target::Unchosen {
            if !spec.required(|| has_choice(spec)) || kept(index) {
                continue;
            }
            return Err(InvalidAction::IllegalTarget {
                index,
                target: *target,
            });
        }
        // Rule 115.7d: an unchanged target may stay even if illegal; a
        // relation between targets is checked when either side changed.
        let changed = |other: Option<usize>| !kept(index) || other.is_some_and(|o| !kept(o));
        if !kept(index)
            && !is_legal_target(
                s,
                spec,
                *target,
                Asker::new(chooser, source).choosing(ChosenTargets::These(&targets[..index])),
                by_what,
            )
        {
            return Err(InvalidAction::IllegalTarget {
                index,
                target: *target,
            });
        }
        if (changed(spec.same_zone_as)
            || changed(spec.attached_to_target)
            || changed(spec.same_controller_as)
            || changed(spec.different_controller_from))
            && !related_target_ok(s, spec, *target, targets)
        {
            return Err(InvalidAction::IllegalTarget {
                index,
                target: *target,
            });
        }
        // Rule 115.3: the same target can't be chosen twice for one "target"
        // (a divided effect lists a target once per unit instead), but may
        // be chosen once for each instance of the word.
        let word = |i: usize| {
            specs[..=i.min(specs.len() - 1)]
                .iter()
                .filter(|spec| spec.separate_word)
                .count()
        };
        // The text may say each instance must choose a different one
        // ("each mode must target a different player").
        let same_kept_apart = |i: usize| {
            word(i) == word(index)
                || spec.different_from == Some(i)
                || (spec.each_different && specs.get(i).is_some_and(|other| other.each_different))
        };
        if !spec.is_divided()
            && targets[..index]
                .iter()
                .enumerate()
                .any(|(i, t)| t == target && same_kept_apart(i) && changed(Some(i)))
        {
            return Err(InvalidAction::IllegalTarget {
                index,
                target: *target,
            });
        }
    }
    Ok(())
}

/// Rules 601.2c / 115.3: which instance of the word "target" each of the
/// first `n` targets is for, or none when `specs` has a single one.
pub(crate) fn instances(specs: &[TargetSpec], n: usize) -> Vec<usize> {
    if !specs.iter().skip(1).any(|spec| spec.separate_word) {
        return vec![];
    }
    let mut instance = 0;
    let each: Vec<usize> = specs
        .iter()
        .enumerate()
        .map(|(i, spec)| {
            instance += usize::from(i > 0 && spec.separate_word);
            instance
        })
        .collect();
    (0..n).map(|i| each[i.min(each.len() - 1)]).collect()
}

/// Rule 601.2c: once the targets are chosen, the number a spell or ability
/// with a variable number of them takes ("up to X", "exactly X", "up to
/// that many": `TargetSpec::max_count`, computed with X and the event's
/// amount as `ctx` has them), and the requirements on the targets of one
/// instance of the word "target" as a whole (`TargetSpec::together`: "that
/// share a creature type", "with total mana value 3 or less", "with
/// different names").
pub(crate) fn check_target_set(
    s: &GameState,
    specs: &[TargetSpec],
    targets: &[Target],
    ctx: &ResolutionContext,
) -> Result<(), InvalidAction> {
    let Some(last) = specs.last() else {
        return Ok(());
    };
    // Rule 601.2c: a number of targets may be counted by an earlier target
    // ("up to X target cards, where X is the number of creatures target
    // opponent controls").
    let ctx = &ResolutionContext {
        targets: targets.iter().copied().map(Some).collect(),
        ..ctx.clone()
    };
    // Rule 601.2d: a divided effect lists each target once per unit, and
    // every unit is assigned; the total is computed now (601.2b: the X
    // announced; 603.3d: a triggered ability's, as it's put on the stack).
    if last.any_number
        && let Some(total) = last.divided_total()
    {
        let total = crate::engine::resolve::amount(s, ctx, &total).max(0) as usize;
        let units = (targets.len() + 1).saturating_sub(specs.len());
        // Rules 115.6 / 107.1c / 601.2d: "among any number of targets" or
        // "among up to N targets" with none chosen divides nothing.
        let none_chosen = units == 0 && last.optional;
        // "Up to that many": some of the total may be left out.
        let fewer = last.divide_up_to && units < total;
        if units != total && !none_chosen && !fewer {
            return Err(InvalidAction::WrongTargetCount {
                expected: total,
                got: units,
            });
        }
    }
    if last.any_number
        && let Some(max) = &last.max_count
    {
        let fixed = specs.len() - 1;
        let mut taken = targets.len().saturating_sub(fixed);
        // Rule 601.2d: a divided effect lists a target once per unit;
        // "divided as you choose among one or two targets" counts the
        // different targets.
        if last.is_divided() {
            let mut distinct: Vec<&Target> = vec![];
            for t in &targets[fixed.min(targets.len())..] {
                if !distinct.contains(&t) {
                    distinct.push(t);
                }
            }
            taken = distinct.len();
        }
        let n = crate::engine::resolve::amount(s, ctx, max).max(0) as usize;
        if taken > n || (last.exact_count && taken != n) {
            return Err(InvalidAction::WrongTargetCount {
                expected: fixed + n,
                got: targets.len(),
            });
        }
    }
    // Rule 115.3: specs up to the next `separate_word` are one "target".
    let word = |i: usize| {
        specs[..=i.min(specs.len() - 1)]
            .iter()
            .filter(|spec| spec.separate_word)
            .count()
    };
    for (i, spec) in specs.iter().enumerate() {
        if spec.together.is_empty() {
            continue;
        }
        let ids: Vec<ObjectId> = targets
            .iter()
            .enumerate()
            .filter(|(j, _)| word(*j) == word(i))
            .filter_map(|(_, t)| match t {
                Target::Object(id) => Some(*id),
                _ => None,
            })
            .collect();
        if let Some(r) = spec
            .together
            .iter()
            .find(|r| !together_holds(s, r, &ids, ctx))
        {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-targets-not-together-because",
                    rule = crate::queries::describe::describe_together(r)
                ),
            });
        }
    }
    Ok(())
}

/// A "must choose at least one [filter] if able" effect that holds for a
/// player's targets (`StaticAbility::MustTargetIfAble`): the filter, judged
/// for this controller with this source as "this".
pub(crate) struct RequiredTarget {
    pub what: ObjectFilter,
    controller: PlayerId,
    source: ObjectId,
}

impl RequiredTarget {
    pub(crate) fn met_by(&self, s: &GameState, target: &Target) -> bool {
        matches!(target, Target::Object(id)
            if object_matches(s, &self.what, *id, Asker::new(self.controller, Some(self.source))))
    }
}

/// Rules 601.2c / 602.2b: what `player` must choose as a target if able as
/// they cast a spell or activate an ability.
pub(crate) fn required_targets(s: &GameState, player: PlayerId) -> Vec<RequiredTarget> {
    use crate::ability::StaticAbility;
    let _layers = s.layer_session();
    s.static_sources()
        .flat_map(|o| {
            s.active_statics(o)
                .iter()
                .filter_map(|st| match st {
                    StaticAbility::MustTargetIfAble { players, what }
                        if GameState::who_ok(*players, player, o.controller) =>
                    {
                        Some(RequiredTarget {
                            what: what.clone(),
                            controller: o.controller,
                            source: o.id,
                        })
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The most sets of targets `check_required_targets` tries when replacing
/// one target alone isn't legal.
const REQUIRED_TARGET_SETS: usize = 5_000;

/// Rules 601.2c / 602.2b: the targets the player casting a spell (`cast`,
/// its card) or activating an ability chose must obey as many "must choose
/// at least one [filter] if able" effects as they can without breaking a
/// rule or another effect. The number of targets is announced before the
/// targets, so it's as many as could be obeyed with that many (a divided
/// effect's: that many different ones). A target another player chooses
/// isn't one this player is choosing.
pub(crate) fn check_required_targets(
    s: &GameState,
    specs: &[TargetSpec],
    targets: &[Target],
    source: ObjectId,
    cast: Option<&crate::card::CardDefinition>,
    ctx: &ResolutionContext,
) -> Result<(), InvalidAction> {
    let player = ctx.controller;
    if targets.is_empty() || specs.is_empty() || specs.iter().any(|spec| spec.at_random) {
        return Ok(());
    }
    let _layers = s.layer_session();
    let required = required_targets(s, player);
    let met = |targets: &[Target]| {
        required
            .iter()
            .filter(|r| targets.iter().any(|t| r.met_by(s, t)))
            .count()
    };
    let now = met(targets);
    if now == required.len() {
        return Ok(());
    }
    // The targets this player chooses, each with the places it takes (one,
    // or one for each unit of a divided effect).
    let mut slots = chosen_places(specs, targets);
    slots.retain(|slot| !specs[slot[0].min(specs.len() - 1)].chosen_by_opponent);
    let by_what = match cast {
        Some(_) => TargetedBy::Spell,
        None => TargetedBy::ActivatedAbility,
    };
    let choices: Vec<Vec<Target>> = slots
        .iter()
        .map(|slot| {
            let spec = &specs[slot[0].min(specs.len() - 1)];
            let mut legal = s.legal_targets_for(spec, player, Some(source), by_what);
            if let Some(card) = cast {
                legal.retain(|t| s.allowed_as_cast_target(card, t, player, source));
            }
            legal
        })
        .collect();
    let better = |targets: &[Target]| {
        met(targets) > now
            && validate_targets(s, specs, targets, player, Some(source), by_what).is_ok()
            && check_target_set(s, specs, targets, ctx).is_ok()
    };
    let with = |targets: &[Target], slot: usize, target: Target| {
        let mut changed = targets.to_vec();
        for &i in &slots[slot] {
            changed[i] = target;
        }
        changed
    };
    let refused = || InvalidAction::InvalidChoice {
        reason: crate::i18n::msg!(
            "errors-must-target",
            what = required
                .iter()
                .find(|r| !targets.iter().any(|t| r.met_by(s, t)))
                .map(|r| crate::queries::describe::describe_filter(&r.what))
                .unwrap_or_default()
        ),
    };
    let wanted: Vec<(usize, Target)> = choices
        .iter()
        .enumerate()
        .flat_map(|(slot, legal)| legal.iter().map(move |t| (slot, *t)))
        .filter(|(_, t)| required.iter().any(|r| r.met_by(s, t)))
        .collect();
    // One of the targets chosen instead of another, the rest as they are.
    if wanted
        .iter()
        .any(|&(slot, target)| better(&with(targets, slot, target)))
    {
        return Err(refused());
    }
    // Else with the other targets chosen anew too ("controlled by different
    // players", "a creature that player controls").
    let mut tried = 0;
    for (slot, target) in wanted {
        let mut sets = vec![with(targets, slot, target)];
        for other in (0..slots.len()).filter(|other| *other != slot) {
            sets = sets
                .iter()
                .flat_map(|set| {
                    choices[other]
                        .iter()
                        .map(|t| with(set, other, *t))
                        .collect::<Vec<_>>()
                })
                .take(REQUIRED_TARGET_SETS)
                .collect();
        }
        for set in sets {
            tried += 1;
            if tried > REQUIRED_TARGET_SETS {
                return Ok(());
            }
            if better(&set) {
                return Err(refused());
            }
        }
    }
    Ok(())
}

/// Whether the spell or ability `id` is on the stack and is what `filter`
/// describes ("a spell or ability that targets you"), whether or not it
/// could be targeted.
pub(crate) fn on_stack_as_described(
    s: &GameState,
    filter: &TargetFilter,
    id: ObjectId,
    by: Asker,
) -> bool {
    match filter {
        TargetFilter::Object(f) => {
            f.zone == FilterZone::Stack && object_matches(s, f, id, by)
        }
        TargetFilter::AnyOf(any) => any.iter().any(|f| on_stack_as_described(s, f, id, by)),
        TargetFilter::AllOf(all) => all.iter().all(|f| on_stack_as_described(s, f, id, by)),
        // Rule 115.1d: an activated or triggered ability on the stack, of a
        // controller and (as it is, or last existed) a source as stated.
        TargetFilter::StackAbility {
            controller,
            triggered_only,
            activated_only,
            loyalty_only,
            source: from,
            single_target,
            with_targets,
            targeting,
        } => s.ability_on_stack(id).is_some_and(|e| {
            player_matches(s, *controller, e.controller, by)
                && (!triggered_only || e.triggered)
                // Rule 115.1d: "target activated ability".
                && (!activated_only || !e.triggered)
                // Rule 606.1.
                && (!loyalty_only || e.loyalty)
                && (!single_target || has_single_target(&e.target_specs, &e.targets))
                && (!with_targets || has_targets(&e.targets))
                // Rule 115.9b: "an ability that targets [something]": its
                // targets as they are now; one that left the zone it was
                // expected in (a new object, 400.7) is ignored.
                && targeting.as_ref().is_none_or(|wanted| {
                    (!wanted.only || only_target(&e.targets).is_some()) && e.targets.iter().any(|t| match t {
                        Target::Object(o) => wanted
                            .objects
                            .as_ref()
                            .is_some_and(|f| s.object(*o).is_some() && object_matches(s, f, *o, by)),
                        Target::Player(p) => wanted.players.is_some_and(|c| {
                            s.has_player(*p) && s.player(*p).in_game() && player_matches(s, c, *p, by)
                        }),
                        Target::Unchosen => false,
                    })
                })
                && from.as_ref().is_none_or(|f| {
                    // Rules 113.7a / 400.7j: a source its cost moved out of
                    // a hidden zone (channel's or cycling's discard) left no
                    // last known information there; it's judged as the
                    // card that move made it, which has the same
                    // characteristics.
                    let src = e.source_object();
                    let judged = match e.source_found {
                        Some(found)
                            if s.object(src).is_none() && !s.last_known.contains_key(&src) =>
                        {
                            found
                        }
                        _ => src,
                    };
                    matches_now_or_last_known(s, f, judged, by)
                })
        }),
        TargetFilter::Player(_)
        | TargetFilter::AnyTarget
        | TargetFilter::PlayerOrPlaneswalker
        | TargetFilter::PlayerWhere { .. } => false,
    }
}

/// Rule 115.9c: the one object or player chosen for every target of a spell
/// or ability, if it's a single one.
fn only_target(targets: &[Target]) -> Option<Target> {
    let mut chosen = targets.iter().filter(|t| **t != Target::Unchosen);
    let first = chosen.next()?;
    chosen.all(|t| t == first).then_some(*first)
}

/// Rule 115.9c: whether the spell or ability `by` (its object id or
/// `ability_id`), on the stack or as it last existed there, targets `it`
/// and nothing else.
pub(crate) fn targets_only(s: &GameState, by: ObjectId, it: Target) -> bool {
    stack_entry(s, by)
        .or_else(|| {
            s.left_stack
                .iter()
                .rev()
                .find(|e| e.ability_id == Some(by) || (e.is_spell() && e.source_object() == by))
        })
        .is_some_and(|e| only_target(&e.targets) == Some(it))
}

/// Rule 608.2b: `spec` as its target is checked on resolution: a condition
/// that's only about the moment it was chosen ("as you activate this
/// ability", `TargetFilter::PlayerWhere`) isn't asked again.
pub(crate) fn as_rechecked(spec: &TargetSpec) -> std::borrow::Cow<'_, TargetSpec> {
    match &spec.filter {
        TargetFilter::PlayerWhere {
            who,
            only_as_chosen: true,
            ..
        } => std::borrow::Cow::Owned(TargetSpec {
            filter: TargetFilter::Player(*who),
            ..spec.clone()
        }),
        _ => std::borrow::Cow::Borrowed(spec),
    }
}

/// Rule 608.2b: `specs` as an activated or triggered ability of `source`
/// keeps them on the stack: "enchanted" or "equipped" creature in a target's
/// description is the one it was as the targets were chosen, whatever the
/// Aura or Equipment is attached to by the time they're checked again
/// (Plasma Caster's ruling: "target creature that's blocking equipped
/// creature").
pub(crate) fn hold_attached(s: &GameState, specs: &mut [TargetSpec], source: ObjectId) {
    struct Hold(ObjectId);
    impl crate::walk::Visitor for Hold {
        fn predicate(&mut self, p: &mut Predicate) -> bool {
            if let Predicate::Source(relation @ SourceRelation::EnchantedOrEquipped) = p {
                *relation = SourceRelation::EnchantedOrEquippedThen(self.0);
            }
            true
        }
    }
    let Some(attached) = s.last_known_object(source).and_then(|o| o.attached_to) else {
        return;
    };
    for spec in specs {
        crate::walk::Walk::walk(spec, &mut Hold(attached));
    }
}

/// Rule 608.2b: the requirements on the targets of one word as a whole
/// that are part of their legality (`Together::rechecked_as_it_resolves`),
/// checked again among the targets still legal as the spell or ability
/// resolves; where one no longer holds, none of that word's targets is
/// legal.
pub(crate) fn recheck_together(
    s: &GameState,
    specs: &[TargetSpec],
    legal: &mut [Option<Target>],
    ctx: &ResolutionContext,
) {
    if specs.is_empty() {
        return;
    }
    // Rule 115.3: specs up to the next `separate_word` are one "target".
    let word = |i: usize| {
        specs[..=i.min(specs.len() - 1)]
            .iter()
            .filter(|spec| spec.separate_word)
            .count()
    };
    let slots = legal.len();
    for (i, spec) in specs.iter().enumerate() {
        let rechecked: Vec<&Together> = spec
            .together
            .iter()
            .filter(|r| r.rechecked_as_it_resolves())
            .collect();
        if rechecked.is_empty() {
            continue;
        }
        let same_word: Vec<usize> = (0..slots).filter(|j| word(*j) == word(i)).collect();
        let ids: Vec<ObjectId> = same_word
            .iter()
            .filter_map(|j| match legal[*j] {
                Some(Target::Object(id)) => Some(id),
                _ => None,
            })
            .collect();
        if rechecked.iter().any(|r| !together_holds(s, r, &ids, ctx)) {
            for j in same_word {
                legal[j] = None;
            }
        }
    }
}

/// Whether `target` stands in the relation `spec` asks of another of the
/// chosen targets ("from a single graveyard", "attached to that
/// creature"). A relation to a target that wasn't chosen, or no longer
/// exists, doesn't restrict it.
pub(crate) fn related_target_ok(
    s: &GameState,
    spec: &TargetSpec,
    target: Target,
    targets: &[Target],
) -> bool {
    let Target::Object(id) = target else {
        return true;
    };
    let other = |index: Option<usize>| match index.and_then(|i| targets.get(i)) {
        Some(Target::Object(other)) => Some(*other),
        _ => None,
    };
    if let Some(other) = other(spec.same_zone_as)
        && let (Some(a), Some(b)) = (s.object(id), s.object(other))
        && a.zone != b.zone
    {
        return false;
    }
    // Rule 608.2h: one that's gone is judged by its last known controller.
    let controller = |id| s.last_known_object(id).map(|o| o.controller);
    if let Some(other) = other(spec.same_controller_as)
        && controller(id) != controller(other)
    {
        return false;
    }
    if let Some(other) = other(spec.different_controller_from)
        && controller(id) == controller(other)
    {
        return false;
    }
    if let Some(other) = other(spec.attached_to_target)
        && s.object(id).and_then(|o| o.attached_to) != Some(other)
    {
        return false;
    }
    true
}

/// "Target ... chosen at random" (rules 115.1, 601.2c / 602.2b / 603.3d,
/// `TargetSpec::at_random`): when `specs` are chosen at random, the
/// action names no target (`given` must be empty) and each is picked
/// among its legal targets with `state.rng`, a different one for each spec
/// of one instance of the word; `Ok(None)` when they aren't. An error when
/// a required one has no legal target.
pub(crate) fn pick_random_targets(
    s: &mut GameState,
    specs: &[TargetSpec],
    given: &[Target],
    chooser: PlayerId,
    source: Option<ObjectId>,
    by_what: TargetedBy,
) -> Result<Option<Vec<Target>>, InvalidAction> {
    if !specs.iter().any(|spec| spec.at_random) {
        return Ok(None);
    }
    if !given.is_empty() || !specs.iter().all(|spec| spec.at_random) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-targets-at-random"),
        });
    }
    let mut picked: Vec<Target> = vec![];
    for spec in specs {
        let by = Asker::new(chooser, source).choosing(ChosenTargets::These(&picked));
        let legal: Vec<Target> = s
            .legal_targets_given(spec, by, by_what)
            .into_iter()
            .filter(|t| spec.separate_word || !picked.contains(t))
            .collect();
        if legal.is_empty() {
            if spec.optional || spec.if_able {
                continue;
            }
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-no-random-target"),
            });
        }
        picked.push(legal[s.rng.below(legal.len() as u64) as usize]);
    }
    Ok(Some(picked))
}

/// Rules 603.3d / 601.2c: whether there are enough legal targets for every
/// required one: each spec's own, "two target lands" as two of them, and
/// the ones of one instance of the word "target" all different (115.3).
/// "If able" and "up to" targets aren't required.
pub(crate) fn enough_legal_targets(
    s: &GameState,
    specs: &[TargetSpec],
    ctx: &ResolutionContext,
    by_what: TargetedBy,
) -> bool {
    // The required targets of each instance of the word.
    let mut words: Vec<Vec<&TargetSpec>> = vec![vec![]];
    for spec in specs {
        if spec.separate_word {
            words.push(vec![]);
        }
        let needed = match &spec.max_count {
            Some(n) if spec.any_number && spec.exact_count => {
                crate::engine::resolve::amount(s, ctx, n).max(0) as usize
            }
            _ => usize::from(!spec.optional && !spec.if_able),
        };
        if let Some(word) = words.last_mut() {
            word.extend(std::iter::repeat_n(spec, needed));
        }
    }
    let source = Some(ctx.source);
    words.iter().all(|word| match word.as_slice() {
        [spec] => any_legal_target(s, spec, ctx.controller, source, by_what),
        _ => {
            let legal: Vec<Vec<Target>> = word
                .iter()
                .map(|spec| all_legal_targets(s, spec, ctx.controller, source, by_what).collect())
                .collect();
            let mut taken_by = std::collections::HashMap::new();
            (0..word.len()).all(|i| takes_a_target(i, &legal, &mut taken_by, &mut vec![]))
        }
    })
}

/// Finds place `i` one of its `legal` targets that no other place has,
/// moving those to others where that frees one (bipartite matching).
fn takes_a_target(
    i: usize,
    legal: &[Vec<Target>],
    taken_by: &mut std::collections::HashMap<Target, usize>,
    tried: &mut Vec<Target>,
) -> bool {
    for t in &legal[i] {
        if tried.contains(t) {
            continue;
        }
        tried.push(*t);
        let free = match taken_by.get(t).copied() {
            None => true,
            Some(other) => takes_a_target(other, legal, taken_by, tried),
        };
        if free {
            taken_by.insert(*t, i);
            return true;
        }
    }
    false
}

/// Whether at least one legal target exists for `spec` (rule 603.3d).
pub(crate) fn any_legal_target(
    s: &GameState,
    spec: &TargetSpec,
    chooser: PlayerId,
    source: Option<ObjectId>,
    by_what: TargetedBy,
) -> bool {
    all_legal_targets(s, spec, chooser, source, by_what)
        .next()
        .is_some()
}

/// Every legal target for `spec`, no other target being chosen yet.
pub(crate) fn all_legal_targets(
    s: &GameState,
    spec: &TargetSpec,
    chooser: PlayerId,
    source: Option<ObjectId>,
    by_what: TargetedBy,
) -> impl Iterator<Item = Target> {
    let players = s.players.iter().map(|p| Target::Player(p.id));
    let objects = s
        .objects
        .keys()
        .copied()
        .chain(s.abilities_on_stack().filter_map(|e| e.ability_id))
        .map(Target::Object);
    players.chain(objects).filter(move |t| {
        let by = Asker::new(chooser, source).choosing(ChosenTargets::NotYet);
        is_legal_target(s, spec, *t, by, by_what)
    })
}

/// Matches a filter against an object wherever it is (for "hexproof from
/// [quality]" checking the targeting spell or ability's source).
pub(crate) fn matches_ignoring_zone(
    s: &GameState,
    filter: &ObjectFilter,
    id: ObjectId,
    by: Asker,
) -> bool {
    let mut f = filter.clone();
    f.zone = FilterZone::Any;
    object_matches(s, &f, id, by)
}

/// Rules 601.2a / 609.4b: `matches_ignoring_zone` for a card as its costs are
/// paid, known by where it's cast from ("you may spend mana as though it were
/// mana of any type to cast spells from the top of your library").
pub(crate) fn matches_paid_for(
    s: &GameState,
    filter: &ObjectFilter,
    card: ObjectId,
    by: Asker,
) -> bool {
    let mut f = filter.clone();
    f.zone = FilterZone::Any;
    let from = s.object(card).map(|o| o.zone);
    object_matches_cast_from(s, &f, card, by, from)
}

/// Rules 702.16a / 702.11d: whether `source` has the quality an object has
/// protection or hexproof from, wherever it is, or as it last existed if
/// it's gone (113.7a). A filter about spells ("protection from colored
/// spells", 109.2a) is only about a spell: one on the stack, or the one
/// `targeting` says is being cast.
fn source_matches(
    s: &GameState,
    filter: &ObjectFilter,
    source: ObjectId,
    by: Asker,
    targeting: Option<TargetedBy>,
) -> bool {
    if filter.zone == FilterZone::Stack
        && !targeting.is_some_and(TargetedBy::is_spell)
        && s.last_known_object(source)
            .is_none_or(|o| o.zone != Zone::Stack)
    {
        return false;
    }
    let mut f = filter.clone();
    f.zone = FilterZone::Any;
    matches_now_or_last_known(s, &f, source, by)
}

/// Rules 602.5 / 113.6: whether an activation prohibition's `sources`
/// filter covers `id`. A filter about permanents ("activated abilities of
/// creatures", the default zone) or any zone ("sources with the chosen
/// name") is judged whatever zone the source is in; one
/// that names another zone ("abilities of cards in graveyards") covers only
/// sources in that zone.
pub(crate) fn prohibition_source_matches(
    s: &GameState,
    filter: &ObjectFilter,
    id: ObjectId,
    by: Asker,
) -> bool {
    match filter.zone {
        FilterZone::Battlefield | FilterZone::Any => matches_ignoring_zone(s, filter, id, by),
        _ => object_matches(s, filter, id, by),
    }
}

/// Rules 506.4 / 608.2h: whether `id` is an attacking creature, or was one as
/// it left the battlefield: not one removed from combat (it regenerated,
/// changed controllers, stopped being a creature), which nothing blocks.
fn attacking_now_or_last_known(s: &GameState, id: ObjectId) -> bool {
    s.last_known_object(id).is_some_and(|o| o.is_attacking())
}

/// Rule 608.2h: does the object match the filter as it is now, or, if it
/// left the battlefield, as it last existed there (types, subtypes, colors,
/// controller, counters, and whether it was tapped or attacking)?
pub(crate) fn matches_now_or_last_known(
    s: &GameState,
    filter: &ObjectFilter,
    id: ObjectId,
    by: Asker,
) -> bool {
    // A filter about another zone ("if it's still in a graveyard") is about
    // the object now; otherwise an object that left the battlefield this
    // turn is judged as it last existed there (rule 603.10a).
    let about_battlefield = matches!(filter.zone, FilterZone::Battlefield | FilterZone::Any);
    if s.object(id).is_some() && !(about_battlefield && s.last_known.contains_key(&id)) {
        return object_matches(s, filter, id, by);
    }
    let Some(o) = s.last_known.get(&id) else {
        return false;
    };
    // Rule 608.2h: a spell that has left the stack is judged as it last
    // existed there ("copy that spell" after it was countered).
    let spell_as_it_was = filter.zone == FilterZone::Stack && o.zone == Zone::Stack;
    if filter.zone != FilterZone::Battlefield && filter.zone != FilterZone::Any && !spell_as_it_was
    {
        return false;
    }
    // A spell that left the stack was never a permanent.
    if filter.zone == FilterZone::Battlefield && o.zone != Zone::Battlefield {
        return false;
    }
    matches_as_it_was(s, filter, id, o, by)
}

/// Rule 608.2h: whether the object that was `o` matched the filter as it
/// last existed.
pub(crate) fn matches_as_it_was(
    s: &GameState,
    filter: &ObjectFilter,
    id: ObjectId,
    o: &GameObject,
    by: Asker,
) -> bool {
    Probe {
        s,
        card: &o.card,
        id,
        zone: filter.zone,
        by,
        subject: Subject::LastKnown {
            owner: None,
            controller: o.controller,
            token: o.card.is_token,
            copy: o.is_copy,
            status: Some(o),
            permanent: o.zone == Zone::Battlefield,
        },
        casting_from: None,
        being_cast: false,
    }
    .matches(filter)
}

/// Rule 607.2d: having the name chosen for `source`, or either of the two
/// ("the chosen names").
pub(crate) fn chosen_names(source: &GameObject) -> Option<Predicate> {
    one_of_names(
        [&source.chosen_name, &source.second_chosen_name]
            .into_iter()
            .flatten(),
    )
}

/// Rule 607.2d: having any of the names chosen for `source` so far.
pub(crate) fn any_name_chosen(source: &GameObject) -> Option<Predicate> {
    one_of_names(source.names_chosen())
}

/// Having one of these names; `None` with none.
fn one_of_names<'a>(names: impl Iterator<Item = &'a String>) -> Option<Predicate> {
    let mut names: Vec<&String> = names.collect();
    match names.as_slice() {
        [] => None,
        [_] => names.pop().cloned().map(Predicate::Name),
        _ => Some(Predicate::AnyOf(
            names
                .into_iter()
                .map(|n| ObjectFilter::in_zone(FilterZone::Any).named(n))
                .collect(),
        )),
    }
}

/// Bakes the source's "as this enters" choices (rule 614.12a) into a
/// filter, for filters that outlive the moment (mana restrictions, 106.6).
pub(crate) fn resolve_source_choices(
    s: &GameState,
    filter: &ObjectFilter,
    source: Option<ObjectId>,
) -> ObjectFilter {
    let mut f = filter.clone();
    if let Some(src) = source.and_then(|id| s.object(id)) {
        bind_choices(src, &mut f);
    }
    f
}

/// Puts what `src` chose in the place of each reference to it in `it`. One
/// to a choice it didn't make stays.
fn bind_choices(src: &GameObject, it: &mut dyn Walk) {
    crate::walk::each_predicate(it, &mut |p| {
        let chosen = match p {
            Predicate::Source(SourceRelation::ChosenType) => src
                .chosen_creature_type
                .clone()
                .map(|t| Predicate::Subtype(vec![t])),
            Predicate::Source(SourceRelation::ChosenColor) => {
                src.chosen_color.map(|c| Predicate::Color(vec![c]))
            }
            Predicate::Source(SourceRelation::SecondChosenColor) => {
                src.second_chosen_color.map(|c| Predicate::Color(vec![c]))
            }
            Predicate::Source(SourceRelation::ChosenName) => chosen_names(src),
            Predicate::Source(SourceRelation::AnyNameChosen) => any_name_chosen(src),
            Predicate::Source(SourceRelation::ChosenCardType) => {
                src.chosen_card_type.map(|t| Predicate::Type(vec![t]))
            }
            _ => None,
        };
        if let Some(chosen) = chosen {
            *p = chosen;
        }
    });
}

/// Rules 607.5a / 707.6: takes away the choices `id` made, as it becomes a
/// copy of something: none was made for the abilities it copies. Its own
/// abilities already on the stack still target by what was chosen.
pub(crate) fn set_aside_choices(s: &mut GameState, id: ObjectId) -> crate::object::LinkedChoices {
    let Some(object) = s.object(id).cloned() else {
        return Default::default();
    };
    for entry in s.stack.iter_mut() {
        if matches!(entry.source, StackSource::Ability { source, .. } if source == id) {
            bind_choices(&object, &mut entry.target_specs);
        }
    }
    s.object_mut(id)
        .map(|o| o.replace_choices(Default::default()))
        .unwrap_or_default()
}

/// Rules 607.2d / 201.5a: a filter in an ability `granter` grants another
/// object ("protection from creatures of the chosen type"), with its
/// references to the source's "as this enters" choices bound to the
/// granter's (614.12a), not the object's that gains it; a choice the
/// granter didn't make matches nothing (607.5a). A granter no longer
/// around leaves the filter as it is.
pub(crate) fn bound_to_granters_choices(
    s: &GameState,
    filter: &ObjectFilter,
    granter: ObjectId,
) -> ObjectFilter {
    if s.object(granter).is_none() {
        return filter.clone();
    }
    let mut f = resolve_source_choices(s, filter, Some(granter));
    crate::walk::each_predicate(&mut f, &mut |p| {
        if matches!(
            p,
            Predicate::Source(
                SourceRelation::ChosenType
                    | SourceRelation::ChosenColor
                    | SourceRelation::SecondChosenColor
                    | SourceRelation::ChosenName
                    | SourceRelation::AnyNameChosen
                    | SourceRelation::ChosenCardType
            )
        ) {
            *p = Predicate::ObjectIn(vec![]);
        }
    });
    f
}

/// Whether a spell or ability of `source` controlled by `chooser` can't
/// target `player` because of an ability the player has (rule 113.1b,
/// `StaticAbility::YouHave`): rule 702.18a (shroud), 702.11c (hexproof,
/// against opponents), 702.11d (hexproof from [quality]: opponents' spells
/// and abilities from sources of that quality), 702.16b (protection from
/// [quality]: any spell or ability from a source of that quality). Rule
/// 702.11e: an effect letting `chooser` target as though the player
/// didn't have hexproof covers "hexproof from" too.
fn player_untargetable(
    s: &GameState,
    player: PlayerId,
    chooser: PlayerId,
    source: Option<ObjectId>,
    by_what: TargetedBy,
) -> bool {
    use crate::ability::Ability;
    let _layers = s.layer_session();
    if by_what != TargetedBy::TriggeredAbility && player_not_targeted(s, player) {
        return true;
    }
    let abilities = s.player_abilities(player);
    if abilities.is_empty() {
        return false;
    }
    let matches_source = |filter: &ObjectFilter, this: ObjectId| {
        source.is_some_and(|src| {
            source_matches(
                s,
                filter,
                src,
                Asker::new(player, Some(this)),
                Some(by_what),
            )
        })
    };
    let opponent = chooser != player;
    let hexproof_ignored = || opponent && ignores_hexproof(s, chooser, Target::Player(player));
    abilities.iter().any(|(this, a)| match a {
        Ability::Keyword(Keyword::Shroud) => true,
        Ability::Keyword(Keyword::Hexproof) => opponent && !hexproof_ignored(),
        Ability::HexproofFrom(filter) => {
            opponent && matches_source(filter, *this) && !hexproof_ignored()
        }
        Ability::HexproofFromAbilities => opponent && !by_what.is_spell() && !hexproof_ignored(),
        Ability::ProtectionFrom(filter) => matches_source(filter, *this),
        _ => false,
    })
}

/// Rule 115.1: "players can't be the targets of spells or activated
/// abilities" (`StaticAbility::NotTargetedBySpellsOrActivatedAbilities`).
fn player_not_targeted(s: &GameState, player: PlayerId) -> bool {
    use crate::ability::StaticAbility;
    s.static_sources().any(|o| {
        s.active_statics(o).iter().any(|st| {
            matches!(st, StaticAbility::NotTargetedBySpellsOrActivatedAbilities {
                players: Some(who), ..
            } if GameState::who_ok(*who, player, o.controller))
        })
    })
}

/// Rules 702.16b-c / 702.16e: whether `player` has protection from
/// `source` ("you have protection from the chosen card name").
pub(crate) fn player_protected_from(s: &GameState, player: PlayerId, source: ObjectId) -> bool {
    use crate::ability::Ability;
    s.player_abilities(player).iter().any(|(this, a)| {
        matches!(a, Ability::ProtectionFrom(filter)
            if source_matches(s, filter, source, Asker::new(player, Some(*this)), None))
    })
}

/// Rule 702.11e: whether `chooser` may target `target` as though it didn't
/// have hexproof (`StaticAbility::TargetAsThoughNoHexproof` of a permanent
/// or effect `chooser` controls).
fn ignores_hexproof(s: &GameState, chooser: PlayerId, target: Target) -> bool {
    use crate::ability::StaticAbility;
    let _layers = s.layer_session();
    s.static_sources()
        .filter(|o| o.controller == chooser)
        .any(|o| {
            s.active_statics(o).iter().any(|st| match (st, target) {
                (StaticAbility::TargetAsThoughNoHexproof { players, .. }, Target::Player(p)) => {
                    GameState::who_ok(*players, p, chooser)
                }
                (StaticAbility::TargetAsThoughNoHexproof { objects, .. }, Target::Object(id)) => {
                    object_matches(s, objects, id, Asker::new(chooser, Some(o.id)))
                }
                _ => false,
            })
        })
}

/// Rules 609.4 / 702.18a: whether `chooser` may target `id` as though it
/// didn't have shroud (`StaticAbility::TargetAsThoughNoShroud` they have).
fn ignores_shroud(s: &GameState, chooser: PlayerId, id: ObjectId) -> bool {
    use crate::ability::StaticAbility;
    s.static_sources()
        .filter(|o| o.controller == chooser)
        .any(|o| {
            s.active_statics(o).iter().any(|st| {
                matches!(st, StaticAbility::TargetAsThoughNoShroud { objects }
                    if object_matches(s, objects, id, Asker::new(chooser, Some(o.id))))
            })
        })
}

/// Rules 115.1 / 601.2c: "[filter] can't be the target of [filter] spells
/// [or abilities from [filter] sources]" (`StaticAbility::CantBeTargeted`)
/// stops a spell (`by_what`, the spell being `source`) or an ability of
/// `source` from targeting `id`, chosen for its target `spec`; so does
/// "[filter] can't be the target of spells [or abilities] that can target
/// only [subtype]s" (`StaticAbility::CantBeTargetedByWhatTargetsOnly`).
fn cant_be_targeted(
    s: &GameState,
    id: ObjectId,
    source: Option<ObjectId>,
    spec: &TargetSpec,
    by_what: TargetedBy,
) -> bool {
    use crate::ability::StaticAbility;
    let Some(src) = source else { return false };
    let _layers = s.layer_session();
    s.static_sources().any(|o| {
        s.active_statics(o).iter().any(|st| match st {
            StaticAbility::CantBeTargeted {
                filter,
                spells,
                abilities,
            } => {
                let by = if by_what.is_spell() {
                    spells
                } else {
                    abilities
                };
                by.as_ref().is_some_and(|by| {
                    source_matches(
                        s,
                        by,
                        src,
                        Asker::new(o.controller, Some(o.id)),
                        Some(by_what),
                    )
                }) && object_matches(s, filter, id, Asker::new(o.controller, Some(o.id)))
            }
            StaticAbility::CantBeTargetedByWhatTargetsOnly { filter, subtype } => {
                spec.requires_subtype(subtype)
                    && targets_only_subtype(s, src, spec, by_what, subtype)
                    && object_matches(s, filter, id, Asker::new(o.controller, Some(o.id)))
            }
            StaticAbility::NotTargetedBySpellsOrActivatedAbilities { what, .. } => {
                by_what != TargetedBy::TriggeredAbility
                    && object_matches(s, what, id, Asker::new(o.controller, Some(o.id)))
            }
            _ => false,
        })
    })
}

/// Rules 115.1 / 700.2: whether the spell `source`, or its ability that has
/// the target `spec`, can target only objects with this subtype: each of its
/// targets has to have it, whichever modes are chosen. (An ability that isn't
/// one of its source's own, a delayed trigger, has the targets of `spec`.)
fn targets_only_subtype(
    s: &GameState,
    source: ObjectId,
    spec: &TargetSpec,
    by_what: TargetedBy,
    subtype: &str,
) -> bool {
    let Some(card) = s
        .characteristics_arc(source)
        .or_else(|| s.last_known.get(&source).map(|o| o.card.clone()))
    else {
        return true;
    };
    let only = |targets: &[TargetSpec], modes: &[crate::ability::SpellMode]| {
        targets
            .iter()
            .chain(modes.iter().flat_map(|m| &m.targets))
            .all(|t| t.requires_subtype(subtype))
    };
    if by_what.is_spell() {
        return card
            .spell_ability()
            .is_none_or(|spell| only(&spell.targets, &spell.modes));
    }
    card.abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Activated(a) => Some((&a.targets, &a.modes)),
            Ability::Triggered(t) => Some((&t.targets, &t.modes)),
            _ => None,
        })
        .filter(|(targets, modes)| {
            targets
                .iter()
                .chain(modes.iter().flat_map(|m| &m.targets))
                .any(|t| t == spec)
        })
        .all(|(targets, modes)| only(targets, modes))
}
