//! Attaching Auras, Equipment and Fortifications (rule 701.3).

use super::{end_effects, record_enter_choice, wanted_for};
use crate::ability::{Ability, EnterChoiceKind, StaticAbility};
use crate::action::GameAction;
use crate::engine::ask::{Shown, ask};
use crate::engine::asker::Asker;
use crate::engine::{control, triggers};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{Decision, Duration, GameState};
use crate::target::ObjectFilter;

/// Rule 701.3d: `what` (an Aura, Equipment or Fortification on the
/// battlefield) becomes unattached: it stays where it is, attached to
/// nothing; its "whenever this becomes unattached" abilities trigger
/// (603.10c), and an effect lasting while it's attached ("you control
/// enchanted creature", 613.1b) ends. Returns whether it was attached.
pub(crate) fn unattach(s: &mut GameState, what: ObjectId) -> bool {
    // Rules 702.103f-g: a bestowed Aura that becomes unattached (or is
    // found unattached) ceases to be bestowed.
    crate::mechanics::bestow::cease(s, what);
    let Some(obj) = s.object_mut(what) else {
        return false;
    };
    let Some(host) = obj.attached_to.take() else {
        let player = obj.attached_to_player.take();
        if player.is_some() {
            s.log(msg!("log-becomes-unattached", card = s.name_arg(what)));
        }
        return player.is_some();
    };
    let controller = obj.controller;
    s.log(msg!("log-becomes-unattached", card = s.name_arg(what)));
    if let Some(card) = s.characteristics_arc(what) {
        triggers::became_unattached(s, what, host, &card, controller);
    }
    end_effects(s, |d| *d == Duration::WhileAttached(what));
    control::settle(s);
    true
}

/// Rules 701.3a / 614.1c: "as this becomes attached to a creature, choose
/// a [filter]": `what`'s controller chooses, and what they chose is noted
/// (`StaticAbility::AsBecomesAttachedChooseObject`). `false` while they
/// haven't chosen yet.
fn choose_object_as_attached(s: &mut GameState, what: ObjectId, to: ObjectId) -> bool {
    let Some((player, filters)) = s.object(what).map(|o| {
        let filters: Vec<ObjectFilter> = s
            .active_statics(o)
            .into_iter()
            .filter_map(|st| match st {
                StaticAbility::AsBecomesAttachedChooseObject { filter } => Some(filter),
                _ => None,
            })
            .collect();
        (o.controller, filters)
    }) else {
        return true;
    };
    if filters.is_empty() || !s.is_creature(to) {
        return true;
    }
    for filter in filters {
        let candidates =
            crate::engine::targets::matching_objects(s, &filter, Asker::new(player, Some(what)));
        let chosen = match candidates.as_slice() {
            [] => None,
            [only] => Some(*only),
            _ => {
                let question = Decision::EnterChooseObject {
                    player,
                    object: what,
                    candidates: candidates.clone(),
                    optional: false,
                    count: 1,
                    any_number: false,
                    becoming_attached: true,
                    wanted: wanted_for(s, what, player, &filter),
                };
                let answer = ask(s, question, Shown::Now, |_, answer| match answer {
                    GameAction::ChooseObjects { objects, .. } => match objects.as_slice() {
                        [one] if candidates.contains(one) => Ok(*one),
                        _ => Err(InvalidAction::InvalidChoice {
                            reason: crate::i18n::msg!("errors-choose-one-candidate"),
                        }),
                    },
                    _ => Err(InvalidAction::NoDecisionPending),
                });
                if answer.is_none() {
                    return false;
                }
                answer
            }
        };
        if let Some(chosen) = chosen {
            note_chosen_object(s, what, chosen);
        }
    }
    true
}

/// Rule 707.2c: notes the copiable values of the object chosen for
/// `object`, as they are now.
pub(super) fn note_chosen_object(s: &mut GameState, object: ObjectId, chosen: ObjectId) {
    // Rule 707.8: the face that's up, not the double-faced card.
    let values = s
        .object(chosen)
        .map(|o| Box::new(o.copiable_values().face_copy()));
    s.log(msg!(
        "log-permanent-chooses",
        card = s.name_arg(object),
        chosen = s.name_arg(chosen)
    ));
    if let Some(o) = s.object_mut(object) {
        o.chosen_copy_values = values;
    }
}

/// Rule 701.3a: `what` (an Aura or Equipment on the battlefield) becomes
/// attached to `to`; "you control enchanted permanent" (layer 2, 613.1b)
/// takes effect at once and lasts while the attachment does.
pub(crate) fn attach(s: &mut GameState, what: ObjectId, to: ObjectId) {
    if s.object(what).is_some_and(|o| o.attached_to != Some(to))
        && !(choose_as_attached(s, what, to) && choose_object_as_attached(s, what, to))
    {
        return;
    }
    let timestamp = s.next_timestamp;
    let Some(obj) = s.object_mut(what) else {
        return;
    };
    let previous = obj.attached_to.replace(to);
    // Rule 613.7e: an Aura or Equipment gets a new timestamp each time it
    // becomes attached.
    obj.timestamp = timestamp;
    s.next_timestamp += 1;
    // Rule 603.10c: moving it makes it unattached from the old permanent.
    if let Some(old) = previous
        && old != to
        && s.object(old).is_some_and(|o| o.is_on_battlefield())
        && let Some(card) = s.characteristics_arc(what)
    {
        let controller = s.object(what).map(|o| o.controller).unwrap();
        triggers::became_unattached(s, what, old, &card, controller);
    }
    // Rules 701.3d / 611.2a: an effect lasting while it's attached ends as
    // it becomes unattached from the old permanent.
    if previous.is_some_and(|old| old != to) {
        end_effects(s, |d| *d == Duration::WhileAttached(what));
    }
    if previous != Some(to) {
        crate::mechanics::reconfigure::became_attached(s, what, to);
    }
    // Rule 613.1b: "you control enchanted permanent" applies, or applies to
    // another permanent, now.
    control::settle(s);
    // Rules 701.3a / 603.2e: it became attached (not when it already was).
    if previous != Some(to) {
        triggers::fire(
            s,
            crate::event::GameEvent::BecameAttached {
                object: to,
                attachment: what,
            },
        );
    }
}

/// Rules 701.3a / 303.4: the Aura `what` becomes attached to `player`,
/// leaving what it was attached to (701.3d).
pub(crate) fn attach_to_player(s: &mut GameState, what: ObjectId, player: PlayerId) {
    if s.object(what).is_some_and(|o| o.attached_to.is_some()) {
        unattach(s, what);
    }
    // Rule 613.7e: a new timestamp each time it becomes attached.
    let timestamp = s.next_timestamp;
    let Some(obj) = s.object_mut(what) else {
        return;
    };
    obj.attached_to_player = Some(player);
    obj.timestamp = timestamp;
    s.next_timestamp += 1;
    s.log(msg!(
        "log-attached-to",
        card = s.name_arg(what),
        to = s.player_arg(player)
    ));
    // Rules 701.3d / 611.2a: an effect lasting while it was attached ends.
    end_effects(s, |d| *d == Duration::WhileAttached(what));
}

/// Rules 701.3a / 607.2d: the choices made as `what` becomes attached to `to`
/// (`StaticAbility::AsBecomesAttachedChoose`), if it isn't already. Whether
/// they're made; if not, one is being asked and the caller stops.
fn choose_as_attached(s: &mut GameState, what: ObjectId, to: ObjectId) -> bool {
    let Some(player) = s
        .object(what)
        .filter(|o| o.attached_to != Some(to))
        .map(|o| o.controller)
    else {
        return true;
    };
    let kinds: Vec<EnterChoiceKind> = s
        .ability_list(what)
        .iter()
        .filter_map(|a| match a {
            Ability::Static(StaticAbility::AsBecomesAttachedChoose { to: host, kind })
                if crate::engine::targets::object_matches(
                    s,
                    host,
                    to,
                    Asker::new(player, Some(what)),
                ) =>
            {
                Some(*kind)
            }
            _ => None,
        })
        .collect();
    for kind in kinds {
        let question = crate::state::Decision::EnterChoice {
            player,
            object: what,
            kind,
            looked: vec![],
            options: vec![],
        };
        let chosen = ask(s, question, Shown::Now, |s, answer| match answer {
            GameAction::ChooseName { name, .. } => {
                record_enter_choice(s, what, kind, Some(name.clone()), None)
            }
            GameAction::ChooseOption { option, .. } => {
                record_enter_choice(s, what, kind, None, Some(*option))
            }
            _ => Err(InvalidAction::NoDecisionPending),
        });
        if chosen.is_none() {
            return false;
        }
    }
    true
}
