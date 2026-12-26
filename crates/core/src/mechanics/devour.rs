//! Devour (rule 702.82): a static ability (`StaticAbility::Devour`) that
//! is an "as this enters" replacement effect (rule 614.12): as the
//! permanent enters, its controller may sacrifice any number of permanents
//! matching the quality (creatures for plain devour, 702.82a; "devour
//! [quality]", 702.82c), chosen through `Decision::EnterSacrificing`; it
//! enters with N +1/+1 counters for each one sacrificed. A permanent with
//! several devour abilities would sacrifice for each separately; no card
//! has two, so only the first is asked. Permanents with devour entering at
//! the same time choose in turn, each knowing the earlier choices (614.12b:
//! it can't devour what another chose, nor anything entering with it), and
//! everything they chose is sacrificed at once, as the last of them
//! finishes entering (rulings: "all creatures devoured this way are
//! sacrificed at the same time"; `EnteringChoice::devouring`). Rule
//! 702.82b: the permanent
//! remembers what it devoured, each as it last existed
//! (`GameObject::devoured`), for "for each creature it devoured"
//! (`Quantity::Devoured`).
//!
//! "As this enters, sacrifice any number of [permanents]" without the
//! keyword (614.1c, 614.13, `StaticAbility::AsEntersSacrifice`) is the same
//! step, with counters, its power and toughness, or only what's remembered
//! made of them.

use crate::ability::{Ability, StaticAbility};
use crate::engine::asker::Asker;
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::ObjectId;
use crate::object::CounterKind;
use crate::state::{EnteringChoice, GameState};
use crate::target::ObjectFilter;

impl Ability {
    /// Devour N (rule 702.82a): sacrifice creatures as it enters.
    pub fn devour(n: u32) -> Ability {
        Ability::devour_quality(ObjectFilter::creature(), n)
    }

    /// Devour [quality] N (rule 702.82c): `quality` is the permanents that
    /// may be sacrificed ("devour land 3": lands).
    pub fn devour_quality(quality: ObjectFilter, n: u32) -> Ability {
        Ability::Static(StaticAbility::Devour {
            filter: quality,
            per: n,
        })
    }
}

/// An "as this enters, sacrifice any number of [filter]" ability.
struct Sacrifices {
    filter: ObjectFilter,
    /// The +1/+1 counters it enters with for each.
    counters_each: u32,
    /// Its power and toughness become theirs added up.
    becomes_their_total: bool,
    /// It's devour (702.82).
    devour: bool,
}

/// The entering permanent's devour or `AsEntersSacrifice` ability, if it
/// has one.
fn sacrifices_of(s: &GameState, id: ObjectId) -> Option<Sacrifices> {
    crate::engine::zones::entry_abilities(s, id)
        .iter()
        .find_map(|a| match a {
            Ability::Static(StaticAbility::Devour { filter, per }) => Some(Sacrifices {
                filter: filter.clone(),
                counters_each: *per,
                becomes_their_total: false,
                devour: true,
            }),
            Ability::Static(StaticAbility::AsEntersSacrifice {
                filter,
                counters_each,
                becomes_their_total,
            }) => Some(Sacrifices {
                filter: filter.clone(),
                counters_each: *counters_each,
                becomes_their_total: *becomes_their_total,
                devour: false,
            }),
            _ => None,
        })
}

/// What the entering permanent `id` says it sacrifices ("creatures").
pub(crate) fn wanted(s: &GameState, id: ObjectId) -> Option<crate::state::Wanted> {
    let filter = sacrifices_of(s, id)?.filter;
    crate::engine::zones::wanted_for(s, id, s.object(id)?.controller, &filter)
}

/// Rule 702.82a: what the entering permanent `id` could sacrifice to its
/// devour ability (permanents its controller controls with the quality,
/// other than itself), or `None` if it has no devour ability. Rule 614.12:
/// "as this enters" applies before it and whatever enters with it
/// (`entered_with`, or the open batch of simultaneous entries) are on the
/// battlefield, so none of those can be devoured (rulings).
pub(crate) fn candidates(
    s: &GameState,
    id: ObjectId,
    entered_with: &[ObjectId],
) -> Option<Vec<ObjectId>> {
    let filter = sacrifices_of(s, id)?.filter;
    let player = s.object(id)?.controller;
    // Rule 701.21a: a player sacrifices only permanents they control.
    let filter = filter.you_control();
    let batch = s.simultaneous_entries.as_deref().unwrap_or_default();
    // Chosen by another permanent with devour entering with it.
    let held: Vec<ObjectId> = s
        .entering
        .iter()
        .flat_map(|e| e.devouring.clone())
        .collect();
    Some(
        crate::engine::targets::matching_objects(s, &filter, Asker::new(player, Some(id)))
            .into_iter()
            .filter(|c| *c != id && !entered_with.contains(c) && !batch.contains(c))
            .filter(|c| !held.contains(c))
            // Rule 101.2: not one that can't be sacrificed.
            .filter(|c| !s.cant_be_sacrificed(*c))
            .collect(),
    )
}

/// Answers a `Decision::EnterSacrificing` (rule 702.82a): the chosen
/// permanents are held for sacrifice (`sacrifice_held`); the entry goes on.
pub(crate) fn answer_enter_sacrificing(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
) -> Result<(), InvalidAction> {
    for (i, id) in chosen.iter().enumerate() {
        if !candidates.contains(id) || chosen[..i].contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-sacrifice-this-way", object = id.to_string()),
            });
        }
    }
    s.pending = None;
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.devoured = Some(0);
        e.devouring = chosen.to_vec();
    }
    Ok(())
}

/// Whether `a` and `b` (waiting entries) entered at the same time.
fn entered_together(a: &EnteringChoice, b: &EnteringChoice) -> bool {
    a.object == b.object || a.entered_with.contains(&b.object) || b.entered_with.contains(&a.object)
}

/// Rule 702.82a: the index in `GameState::entering` of a permanent entering
/// at the same time as `entering` whose devour choice isn't made yet.
pub(crate) fn undecided_batch_mate(s: &GameState, entering: &EnteringChoice) -> Option<usize> {
    s.entering.iter().position(|e| {
        e.object != entering.object
            && entered_together(e, entering)
            && e.devoured.is_none()
            && sacrifices_of(s, e.object).is_some()
    })
}

/// Rule 702.82a: sacrifices, at the same time, what `entering` and the
/// permanents entering with it chose to devour (rulings), each devourer
/// remembering what it devoured as it last existed (702.82b) and how many.
pub(crate) fn sacrifice_held(s: &mut GameState, entering: &EnteringChoice) {
    let devourers: Vec<(ObjectId, Vec<ObjectId>)> = s
        .entering
        .iter()
        .filter(|e| entered_together(e, entering) && !e.devouring.is_empty())
        .map(|e| (e.object, e.devouring.clone()))
        .collect();
    if devourers.is_empty() {
        return;
    }
    // Rule 702.82b: what each devoured, as it last existed.
    let mut was = vec![];
    for (devourer, chosen) in &devourers {
        let devours = sacrifices_of(s, *devourer).is_some_and(|a| a.devour);
        for id in chosen {
            s.log(if devours {
                msg!(
                    "log-devours",
                    card = s.name_arg(*devourer),
                    devoured = s.name_arg(*id)
                )
            } else {
                msg!(
                    "log-sacrificed-as-it-enters",
                    card = s.name_arg(*devourer),
                    sacrificed = s.name_arg(*id)
                )
            });
            let lk = s.object(*id).and_then(|o| {
                Some(
                    crate::event::LastKnown::new(
                        s.characteristics_arc(*id)?,
                        o.controller,
                        o.card.is_token,
                    )
                    .owned_by(o.owner),
                )
            });
            was.push((*devourer, *id, lk));
        }
    }
    for e in s.entering.iter_mut() {
        if devourers.iter().any(|(d, _)| *d == e.object) {
            e.devouring.clear();
        }
    }
    // Rule 614.12: before any of them is on the battlefield, so their own
    // abilities don't see it.
    let mut entering_now = entering.entered_with.clone();
    entering_now.push(entering.object);
    // One event: sacrificed at the same time.
    crate::engine::history::new_group(s);
    crate::engine::zones::without_on_battlefield(s, &entering_now, |s| {
        for (devourer, id, lk) in was {
            if crate::engine::zones::sacrifice(s, id).is_some() {
                if let (Some(lk), Some(o)) = (lk, s.object_mut(devourer)) {
                    o.devoured.push(lk);
                }
                if let Some(e) = s.entering.iter_mut().find(|e| e.object == devourer) {
                    e.devoured = Some(e.devoured.unwrap_or(0) + 1);
                }
            }
        }
    });
}

/// "This creature's power becomes the total power of those creatures and
/// its toughness becomes their total toughness": set as it enters, part of
/// its copiable values (613.2a, 707.2), each creature's as it last existed
/// (608.2h).
pub(crate) fn set_power_toughness(s: &mut GameState, id: ObjectId) {
    if !sacrifices_of(s, id).is_some_and(|a| a.becomes_their_total) {
        return;
    }
    let Some(o) = s.object_mut(id) else { return };
    let total = |value: fn(&crate::card::CardDefinition) -> Option<i32>| {
        o.devoured
            .iter()
            .filter_map(|d| value(&d.card))
            .sum::<i32>()
    };
    let (power, toughness) = (total(|c| c.power), total(|c| c.toughness));
    // Rule 400.7: anywhere else it's the printed card again.
    if o.original_card.is_none() {
        o.original_card = Some(o.card.clone());
    }
    let card = std::sync::Arc::make_mut(&mut o.card);
    card.power = Some(power);
    card.toughness = Some(toughness);
}

/// The +1/+1 counters it enters with: N for each permanent sacrificed this
/// way.
pub(crate) fn counters(
    s: &GameState,
    id: ObjectId,
    entering: &EnteringChoice,
) -> Vec<(CounterKind, u32)> {
    let devoured = entering.devoured.unwrap_or(0);
    match sacrifices_of(s, id) {
        Some(a) if devoured > 0 && a.counters_each > 0 => {
            vec![(CounterKind::PlusOnePlusOne, a.counters_each * devoured)]
        }
        _ => vec![],
    }
}
