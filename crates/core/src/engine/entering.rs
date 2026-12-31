//! What decides how a permanent enters the battlefield, whether it does and
//! under whose control (rules 614.12, 616.1): the effects of the static
//! abilities there are just before, and its own.
//!
//! Whether an effect applies to it is judged by its characteristics as it
//! would exist on the battlefield. Everything else is as things are just
//! before: neither it nor what enters at the same time is there yet, to have
//! an effect, to meet a condition ("enters tapped unless you control a
//! Swamp") or to be counted, and each card is still in the zone it comes
//! from.

use std::borrow::Cow;
use std::cell::OnceCell;

use crate::ability::{ProposedEvent, StaticAbility};
use crate::effect::Amount;
use crate::engine::asker::Asker;
use crate::engine::zones::{push_to_zone_list, remove_from_zone_list};
use crate::engine::{replacement, targets};
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::state::{ContinuousEffect, ContinuousEffectKind, Duration, GameState};
use crate::target::{FilterZone, ObjectFilter};
use crate::zone::Zone;

/// The permanents whose entering a static ability changes, for one that
/// changes it in the way asked about.
pub(crate) type Changes = fn(&StaticAbility) -> Option<&ObjectFilter>;

/// A permanent entering the battlefield, and the game around it.
pub(crate) struct AsItEnters<'a> {
    id: ObjectId,
    /// The game as it's kept while the permanent is entering, it and what
    /// enters with it on the battlefield as soon as they're put there.
    now: &'a GameState,
    /// With it on the battlefield, and nothing that enters with it.
    there: Cow<'a, GameState>,
    before: OnceCell<GameState>,
}

impl<'a> AsItEnters<'a> {
    /// Of `id`, already put on the battlefield.
    pub(crate) fn of(now: &'a GameState, id: ObjectId) -> Self {
        AsItEnters {
            id,
            now,
            there: with_it_there(now, id, &entering_with(now, id)),
            before: OnceCell::new(),
        }
    }

    /// Of `id`, about to enter under `controller`'s control, from the zone
    /// it's in, or a token being created.
    pub(crate) fn about_to(now: &'a GameState, id: ObjectId, controller: PlayerId) -> Self {
        let before = just_before(now, id);
        AsItEnters {
            id,
            now,
            there: Cow::Owned(put_there(before.clone(), id, controller)),
            before: OnceCell::from(before),
        }
    }

    pub(crate) fn there(&self) -> &GameState {
        &self.there
    }

    pub(crate) fn before(&self) -> &GameState {
        self.before.get_or_init(|| just_before(self.now, self.id))
    }

    /// The static abilities that change how it enters, in the way `changes`
    /// asks about: those of anything else, and those of its own that affect
    /// only it ("this permanent enters tapped"), not a general subset of
    /// permanents that includes it ("permanents enter tapped"). Each comes
    /// with its index among its object's abilities.
    pub(crate) fn changed_by(&self, changes: Changes) -> Vec<(&GameObject, usize, StaticAbility)> {
        let only_it = |st: &StaticAbility| changes(st).is_some_and(|what| what.is_only_itself());
        let general = |st: &StaticAbility| changes(st).is_some_and(|what| !what.is_only_itself());
        let mut out = vec![];
        if replacement::could_apply(self.now, None, &general) {
            out = replacement::static_effects_like(self.before(), None, general);
        }
        if self.there.could_have_static(only_it)
            && let Some(it) = self.there.object(self.id)
        {
            let own = self.there.ability_list(self.id);
            let before = || self.before();
            out.extend(replacement::statics_at_work(
                before,
                it,
                &own,
                |_| true,
                &only_it,
            ));
        }
        out.retain(|(src, _, st)| {
            let by = Asker::new(src.controller, Some(src.id));
            changes(st).is_some_and(|what| targets::object_matches(&self.there, what, self.id, by))
        });
        out
    }

    /// Rule 614.17d: whether it can't enter: "lands can't enter the
    /// battlefield" is about what it would be there, "creature cards in
    /// graveyards can't" about the card where it is before.
    fn cant_enter(&self) -> bool {
        let before = self.before();
        before.cant_happen(|event, src| {
            let ProposedEvent::Enters { what } = event else {
                return false;
            };
            let judged = match what.zone {
                FilterZone::Battlefield => self.there(),
                _ => before,
            };
            let by = Asker::new(src.controller, Some(src.id));
            targets::object_matches(judged, what, self.id, by)
        })
    }
}

/// Whether anything might keep a permanent from entering (rule 614.17d).
fn something_cant_enter(s: &GameState) -> bool {
    s.could_have_static(|st| {
        matches!(st, StaticAbility::Cant(events)
            if events.iter().any(|e| matches!(e, ProposedEvent::Enters { .. })))
    })
}

/// Whether `id` can't enter the battlefield, about to under `controller`'s
/// control (rule 614.17d).
pub(crate) fn cant_enter(s: &GameState, id: ObjectId, controller: PlayerId) -> bool {
    something_cant_enter(s) && AsItEnters::about_to(s, id, controller).cant_enter()
}

/// The same for `id`, already put there, which became a copy as it enters.
pub(crate) fn copy_cant_enter(s: &GameState, id: ObjectId) -> bool {
    let copy = s.object(id).is_some_and(|o| o.original_card.is_some());
    copy && something_cant_enter(s) && AsItEnters::of(s, id).cant_enter()
}

/// What enters at the same time as `id`: the open batch, or as its record
/// says.
pub(crate) fn entering_with(s: &GameState, id: ObjectId) -> Vec<ObjectId> {
    s.entering
        .iter()
        .filter(|e| e.object == id)
        .flat_map(|e| &e.entered_with)
        .chain(s.simultaneous_entries.iter().flatten())
        .copied()
        .filter(|m| *m != id && s.battlefield.contains(m))
        .collect()
}

/// `s` without the `mates` that enter at the same time as `id`: nothing
/// they'd do has begun.
pub(crate) fn with_it_there<'a>(
    s: &'a GameState,
    id: ObjectId,
    mates: &[ObjectId],
) -> Cow<'a, GameState> {
    let gone = |o: &ObjectId| *o != id && mates.contains(o);
    if !s.battlefield.iter().any(gone) {
        return Cow::Borrowed(s);
    }
    let mut there = s.clone();
    there.battlefield.retain(|o| !gone(o));
    there.objects.retain(|o, _| !gone(o));
    there.simultaneous_entries = None;
    Cow::Owned(there)
}

/// The game just before `id` enters, or entered. `id` itself can still be
/// read.
pub(crate) fn just_before(s: &GameState, id: ObjectId) -> GameState {
    let mut before = s.clone();
    before.simultaneous_entries = None;
    let mates = entering_with(s, id);
    for it in mates.iter().chain([&id]) {
        if !s.battlefield.contains(it) {
            continue;
        }
        remove_from_zone_list(&mut before, *it, Zone::Battlefield);
        if *it != id {
            before.objects.remove(it);
        }
        back_where_it_was(s, &mut before, *it);
    }
    before
}

/// `amount`, for an ability of the entering permanent `id` asking `player`
/// for that many.
pub(crate) fn counted_before(
    s: &GameState,
    id: ObjectId,
    amount: &Amount,
    player: PlayerId,
) -> u32 {
    let n = match amount {
        Amount::Fixed(n) => *n,
        _ => just_before(s, id).evaluate_amount(amount, player, Some(id)),
    };
    n.max(0) as u32
}

/// Puts the card that `id`, on the battlefield in `s`, was back into the
/// zone it came from in `before`; nothing for a token.
fn back_where_it_was(s: &GameState, before: &mut GameState, id: ObjectId) {
    let Some(obj) = s.object(id) else { return };
    let (Some(prev), Some(from)) = (obj.former_id(), obj.entered_from) else {
        return;
    };
    if before.objects.contains_key(&prev) {
        return;
    }
    // As it last existed there (a card that was on the battlefield earlier
    // this turn is kept apart).
    let was = [
        s.last_known_off_battlefield.get(&prev),
        s.last_known.get(&prev),
    ]
    .into_iter()
    .flatten()
    .find(|was| was.zone == from)
    .cloned();
    match (was, from) {
        (Some(was), _) => {
            before.objects.insert(prev, was);
        }
        // How a card was in a hand or library isn't kept: it's the card
        // alone, its owner's (the card itself, if it's entering as a copy).
        (None, Zone::Graveyard(_) | Zone::Exile | Zone::Library(_) | Zone::Hand(_)) => {
            let card = obj.original_card.as_ref().unwrap_or(&obj.card);
            before.insert_object(prev, card.clone(), obj.owner, from);
        }
        _ => return,
    }
    push_to_zone_list(before, prev, from, true);
}

/// `before`, with `id` on the battlefield as it would enter it under
/// `controller`'s control: face down if it would enter face down (rule
/// 708.3), a token if it's a copy of a permanent spell (111.13), and with
/// the effects that say it "is" something as it enters (611.2e).
fn put_there(before: GameState, id: ObjectId, controller: PlayerId) -> GameState {
    let mut there = before;
    let Some(from) = there.object(id).map(|o| o.zone) else {
        return there;
    };
    remove_from_zone_list(&mut there, id, from);
    if let Some(o) = there.object_mut(id) {
        // Rules 719.3b / 719.4: as `move_object` gives it.
        if !crate::mechanics::prototype::keeps_characteristics(&o.card, from, Zone::Battlefield)
            && let Some(own) = o.original_card.take()
        {
            o.card = own;
        }
        if o.is_copy && from == Zone::Stack {
            std::sync::Arc::make_mut(&mut o.card).is_token = true;
        }
        o.zone = Zone::Battlefield;
        o.controller = controller;
        o.face_down = o.face_down_as.is_some();
        // A token being created comes from nowhere.
        if from != Zone::Battlefield {
            o.entered_from = Some(from);
        }
    }
    there.battlefield.push(id);
    let is: Vec<crate::effect::CharacteristicChanges> = there
        .entering_with
        .iter()
        .filter(|(o, _)| *o == id)
        .map(|(_, c)| c.clone())
        .collect();
    for changes in is {
        let timestamp = there.next_timestamp;
        there.next_timestamp += 1;
        let origin = there.resolving_origin();
        there.continuous_effects.push(ContinuousEffect {
            origin,
            kind: ContinuousEffectKind::Characteristics(changes),
            affected: vec![id],
            duration: Duration::Permanent,
            timestamp,
            key: None,
        });
    }
    there
}
