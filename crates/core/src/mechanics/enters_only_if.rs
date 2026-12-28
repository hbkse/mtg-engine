//! "If this [permanent] would enter, [sacrifice / you may discard
//! something] instead. If you do, put it onto the battlefield. If you
//! don't, put it into its owner's graveyard" (rule 614.1a, Lotus Vale, Mox
//! Diamond): `StaticAbility::EntersOnlyIf`.
//!
//! The card is asked about like a permanent waiting for its "as this
//! enters" choices (`GameState::entering`), before it enters (614.12a):
//! - What's sacrificed is chosen among what's there already, not the card
//!   itself nor anything entering with it (614.13a), and leaves before it
//!   enters. An instruction with no choice in it is followed at once; one
//!   that can't be followed in full is followed as far as possible (609.3)
//!   and the card doesn't enter.
//! - A card that doesn't enter never was on the battlefield: it goes to its
//!   owner's graveyard from the zone it was in, so nothing "enters" or
//!   "dies", and the event of it leaving that zone says so. That event is
//!   held back until the choice is made (`EnteringChoice::held_event`).
//! - A permanent entering as a copy of such a card has the ability as it
//!   would exist on the battlefield (614.12), so it's asked after what it
//!   copies is chosen (616.1c). An "exile it instead" is judged again then
//!   (`zones::copy_goes_instead`).

use crate::ability::{Ability, EntryAction, StaticAbility};
use crate::effect::Amount;
use crate::engine::asker::Asker;
use crate::engine::zones::InsteadOfEntering;
use crate::engine::{entering, triggers, zones};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{Decision, EnteringChoice, GameState};
use crate::target::ObjectFilter;
use crate::zone::Zone;

impl Ability {
    /// "If this would enter, sacrifice [count] [filter] instead. If you do,
    /// put it onto the battlefield. If you don't, put it into its owner's
    /// graveyard" (rule 614.1a).
    pub fn enters_only_if_you_sacrifice(filter: ObjectFilter, count: u32) -> Ability {
        Ability::Static(StaticAbility::EntersOnlyIf {
            action: EntryAction::Sacrifice,
            filter,
            count: Amount::Fixed(count as i32),
            optional: false,
        })
    }

    /// "If this would enter, you may discard a [filter] instead. If you do,
    /// put it onto the battlefield. If you don't, put it into its owner's
    /// graveyard" (rule 614.1a).
    pub fn enters_only_if_you_may_discard(filter: ObjectFilter) -> Ability {
        Ability::Static(StaticAbility::EntersOnlyIf {
            action: EntryAction::Discard,
            filter,
            count: Amount::Fixed(1),
            optional: true,
        })
    }

    /// "As this enters, exile [count] [filter] cards from your graveyard. If
    /// you can't, put it into its owner's graveyard instead of onto the
    /// battlefield" (rule 614.1a).
    pub fn enters_only_if_you_exile_from_graveyard(filter: ObjectFilter, count: Amount) -> Ability {
        Ability::Static(StaticAbility::EntersOnlyIf {
            action: EntryAction::ExileFromGraveyard,
            filter,
            count,
            optional: false,
        })
    }
}

/// The entering permanent's `EntersOnlyIf`, if it has one: what to do, to
/// how many of what, and whether its controller may decline.
fn condition_of(s: &GameState, id: ObjectId) -> Option<(EntryAction, ObjectFilter, u32, bool)> {
    let you = s.object(id)?.controller;
    crate::engine::zones::entry_abilities(s, id)
        .iter()
        .find_map(|a| match a {
            Ability::Static(StaticAbility::EntersOnlyIf {
                action,
                filter,
                count,
                optional,
            }) => {
                // Rule 107.3m: X is the spell's.
                let count = entering::counted_before(s, id, count, you);
                Some((*action, filter.clone(), count, *optional))
            }
            _ => None,
        })
}

/// Whether the entering permanent `id` has the ability.
pub(crate) fn has(s: &GameState, id: ObjectId) -> bool {
    condition_of(s, id).is_some()
}

/// What became of an entering permanent asked about.
pub(crate) enum Entry {
    /// `GameState::pending` is the choice.
    Asked,
    /// It enters.
    Enters,
    /// It went to its owner's graveyard, exile or library instead, and isn't
    /// entering.
    TurnedAway,
}

/// Asks the first waiting permanent's controller for what it takes for it
/// to enter, or does it when there's nothing to choose.
pub(crate) fn ask(s: &mut GameState, entering: &EnteringChoice) -> Entry {
    let id = entering.object;
    // Rules 614.17c-d: what it became a copy of may be something that can't
    // enter.
    if entering::copy_cant_enter(s, id) {
        s.log(msg!("log-doesnt-enter", card = s.name_arg(id)));
        s.entering.retain(|e| e.object != id);
        zones::never_entered(s, id, &entering.zone_was, InsteadOfEntering::Stays);
        return Entry::TurnedAway;
    }
    // Rules 614.1a / 616.1c: "exile it instead", of what it became a copy
    // of or about what it is now.
    if let Some((to, by)) = zones::copy_goes_instead(s, entering) {
        let instead = match to {
            Zone::Library(_) => InsteadOfEntering::Library(by),
            _ => InsteadOfEntering::Exile,
        };
        s.entering.retain(|e| e.object != id);
        zones::never_entered(s, id, &entering.zone_was, instead);
        return Entry::TurnedAway;
    }
    let Some((action, filter, count, optional)) = condition_of(s, id) else {
        enters(s, id);
        return Entry::Enters;
    };
    let Some(player) = s.object(id).map(|o| o.controller) else {
        return Entry::TurnedAway;
    };
    let wanted = zones::wanted_for(s, id, player, &filter);
    let candidates: Vec<ObjectId> = match action {
        // Rules 701.21a / 101.2: permanents they control that can be.
        EntryAction::Sacrifice => crate::engine::targets::matching_objects(
            s,
            &filter.you_control(),
            Asker::new(player, Some(id)),
        )
        .into_iter()
        .filter(|c| *c != id && !entering.entered_with.contains(c))
        .filter(|c| !s.cant_be_sacrificed(*c))
        .collect(),
        EntryAction::Discard => s
            .player(player)
            .hand
            .clone()
            .into_iter()
            .filter(|c| {
                crate::engine::targets::matches_ignoring_zone(
                    s,
                    &filter,
                    *c,
                    Asker::new(player, Some(id)),
                )
            })
            .collect(),
        EntryAction::ExileFromGraveyard => s
            .player(player)
            .graveyard
            .iter()
            .copied()
            .filter(|c| *c != id && !entering.entered_with.contains(c))
            .filter(|c| {
                crate::engine::targets::matches_ignoring_zone(
                    s,
                    &filter,
                    *c,
                    Asker::new(player, Some(id)),
                )
            })
            .collect(),
    };
    let enough = candidates.len() >= count as usize;
    // "If you can't": none of it is done.
    if !enough && action == EntryAction::ExileFromGraveyard {
        turned_away(s, id);
        return Entry::TurnedAway;
    }
    if count == 0 {
        enters(s, id);
        return Entry::Enters;
    }
    if enough && (optional || candidates.len() > count as usize) {
        s.pending = Some(Decision::EnterOnlyIf {
            player,
            object: id,
            action,
            candidates,
            count,
            optional,
            wanted,
        });
        return Entry::Asked;
    }
    // Rule 608.2d: with too few, "you may" can't be chosen; 609.3: a plain
    // instruction does what it can.
    if (enough || !optional) && does(s, id, action, player, &candidates) && enough {
        enters(s, id);
        return Entry::Enters;
    }
    turned_away(s, id);
    Entry::TurnedAway
}

/// Answers a `Decision::EnterOnlyIf`: exactly `count` of the candidates, or
/// none when it's optional.
pub(crate) fn answer(
    s: &mut GameState,
    (object, action, player): (ObjectId, EntryAction, PlayerId),
    candidates: &[ObjectId],
    (count, optional): (u32, bool),
    chosen: &[ObjectId],
) -> Result<(), InvalidAction> {
    for (i, id) in chosen.iter().enumerate() {
        if !candidates.contains(id) || chosen[..i].contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: msg!("errors-cant-be-chosen", object = id.to_string()),
            });
        }
    }
    let declines = optional && chosen.is_empty();
    if !declines && chosen.len() != count as usize {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-choose-exactly", count = count),
        });
    }
    s.pending = None;
    if !declines && does(s, object, action, player, chosen) {
        enters(s, object);
    } else {
        turned_away(s, object);
    }
    Ok(())
}

/// Sacrifices or discards `chosen` before `id` (and what enters with it) is
/// on the battlefield (614.12a). Whether all of it was done.
fn does(
    s: &mut GameState,
    id: ObjectId,
    action: EntryAction,
    player: PlayerId,
    chosen: &[ObjectId],
) -> bool {
    let mut entering_now = vec![id];
    if let Some(e) = s.entering.iter().find(|e| e.object == id) {
        entering_now.extend(&e.entered_with);
    }
    let mut done = 0;
    // One event: all at the same time.
    crate::engine::history::new_group(s);
    zones::without_on_battlefield(s, &entering_now, |s| {
        for c in chosen {
            let gone = match action {
                EntryAction::Sacrifice => zones::sacrifice(s, *c),
                EntryAction::Discard => zones::discard(s, player, *c, Some(player)),
                EntryAction::ExileFromGraveyard => {
                    zones::move_object(s, *c, crate::zone::Zone::Exile)
                }
            };
            done += usize::from(gone.is_some());
        }
    });
    done == chosen.len()
}

/// It enters: the event of it leaving the zone it was in, held back until
/// now, happens.
fn enters(s: &mut GameState, id: ObjectId) {
    let Some(e) = s.entering.iter_mut().find(|e| e.object == id) else {
        return;
    };
    e.may_enter = true;
    if let Some(event) = e.held_event.take() {
        triggers::fire(s, *event);
    }
}

/// It doesn't enter: put into its owner's graveyard from the zone it was
/// in.
fn turned_away(s: &mut GameState, id: ObjectId) {
    let zone_was = s
        .entering
        .iter()
        .find(|e| e.object == id)
        .map(|e| e.zone_was.clone())
        .unwrap_or_default();
    s.entering.retain(|e| e.object != id);
    s.log(msg!("log-doesnt-enter", card = s.name_arg(id)));
    zones::never_entered(s, id, &zone_was, InsteadOfEntering::Graveyard);
}
