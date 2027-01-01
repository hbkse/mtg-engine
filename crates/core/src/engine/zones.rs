//! Moving objects between zones (rule 400).

mod arriving;
mod attaching;
mod destroying;
mod discarding;
mod durations;
mod instead;
mod library;
mod outside;
mod player_rules;
mod tokens_and_copies;

use crate::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use crate::card::CardType;
use crate::engine::ask::{Shown, ask};
use crate::engine::asker::Asker;
use crate::engine::entering::{self};
use crate::engine::replacement::{self};
use crate::engine::{control, triggers};
use crate::event::GameEvent;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::{CounterKind, GameObject};
use crate::state::{ArrivalPlace, ContinuousEffectKind, Decision, Duration, GameState};
use crate::target::Target;
use crate::zone::Zone;
pub(crate) use arriving::{
    answer_choose_enchanted, answer_choose_player, answer_enter_as_copy, answer_enter_choice,
    answer_enter_choose_object, answer_enter_exiling, attack_choice, attack_target_still_there,
    await_face_up_choice, copied_as_it_enters, could_enter_battlefield, counter_choices_left,
    entry_abilities, entry_characteristics, finish_entering, finish_simultaneous_entries,
    has_face_up_choice, most_life_to_pay, player_candidates, wanted_for,
};
use arriving::{
    attach_entering_aura, could_enchant, enter_battlefield, entering_controller, entering_copy,
    has_enchant, record_enter_choice, waits_no_more,
};
use attaching::note_chosen_object;
pub(crate) use attaching::{attach, attach_to_player, unattach};
pub(crate) use destroying::{
    destroy, destroy_by_effect, indestructible_as_destroyed, regenerating_last, sacrifice,
    sacrifice_paying,
};
pub(crate) use discarding::{discard, discard_to_library_top};
use durations::return_exiled_with;
pub(crate) use durations::{
    duration_holds, end_effects, end_effects_where, end_exiles_until, end_keyed_effects,
    end_lapsed_durations, return_until_exiled,
};
use instead::{
    ExiledWith, GoesElsewhere, GraveyardOutcome, ThenFollows, apply_entering_with,
    apply_graveyard_instead, cards_go_elsewhere, graveyard_replacements, instead_of_entering,
    may_be_turned_away, optional_replacements_chosen, sent_elsewhere,
};
pub(crate) use instead::{InsteadOfEntering, copy_goes_instead, never_entered, spell_merges};
use library::shuffle_library_because;
pub(crate) use library::{
    chosen_card_name, draw_and_reveal, draw_card, draw_cards, shuffle_library,
};
pub(crate) use outside::{bring_in_matching, bring_in_to_play, return_unplayed_outside};
pub(crate) use player_rules::{
    create_emblem, end_granted_player_abilities, grant_player_abilities, rule_about,
    rule_holder_apart,
};
use player_rules::{effects_continue, holder_of_player_abilities};
use tokens_and_copies::create_token_carrying;
pub(crate) use tokens_and_copies::{
    conditional_exceptions, copied_object_counters, copy_with_exceptions, create_token,
    create_token_attached, permanent_types_as, token_types_as,
};

/// Rule 400.7: moves an object to another zone. The object becomes a new
/// object with a new id, untapped, undamaged and without counters (122.2:
/// they cease to exist rather than being removed).
pub(crate) fn move_object(s: &mut GameState, id: ObjectId, to: Zone) -> Option<ObjectId> {
    move_object_inner(s, id, to, None, false, false, None, false)
}

/// Puts an object onto the battlefield under `controller`'s control.
/// `kicked` records whether it came from a kicked spell (rule 702.33d).
/// Rule 305.1: `player` plays the land `card`: it's put onto the
/// battlefield under their control, known as a land they played as it
/// enters (614.12: "creatures played by your opponents enter tapped").
pub(crate) fn play_land_onto_battlefield(
    s: &mut GameState,
    card: ObjectId,
    player: PlayerId,
) -> Option<ObjectId> {
    if let Some(o) = s.object_mut(card) {
        o.land_played_by = Some(player);
    }
    move_to_battlefield(s, card, player, false)
}

pub(crate) fn move_to_battlefield(
    s: &mut GameState,
    id: ObjectId,
    controller: PlayerId,
    kicked: bool,
) -> Option<ObjectId> {
    move_object_inner(
        s,
        id,
        Zone::Battlefield,
        Some(controller),
        false,
        kicked,
        None,
        false,
    )
}

/// Rules 608.3c / 303.4f: a resolving Aura spell enters the battlefield
/// attached to the object or player (702.5d) its target is, attached as it
/// enters (so its "enters" triggers and their intervening "if" see it
/// attached, 603.4).
pub(crate) fn move_aura_spell_to_battlefield(
    s: &mut GameState,
    id: ObjectId,
    controller: PlayerId,
    kicked: bool,
    host: Target,
) -> Option<ObjectId> {
    move_object_inner(
        s,
        id,
        Zone::Battlefield,
        Some(controller),
        false,
        kicked,
        Some(host),
        false,
    )
}

pub(crate) fn move_to_library_bottom(s: &mut GameState, id: ObjectId) -> Option<ObjectId> {
    let owner = s.object(id)?.owner;
    move_object_inner(s, id, Zone::Library(owner), None, true, false, None, false)
}

/// Puts a card onto the battlefield "attached to" `host` under
/// `controller`'s control. Rule 303.4i: an Aura that can't legally enchant
/// `host` (or with no `host` left) stays in its zone; rule 301.5e: an
/// Equipment that can't equip it enters unattached. Either way the object
/// it attaches to is specified, so nothing is chosen (303.4f).
pub(crate) fn move_to_battlefield_attached(
    s: &mut GameState,
    id: ObjectId,
    controller: PlayerId,
    host: ObjectId,
) -> Option<ObjectId> {
    let is_aura = crate::engine::targets::enchant_filter_of(s, id).is_some();
    let host_here = s
        .object(host)
        .is_some_and(|o| o.is_on_battlefield())
        .then_some(host)
        .filter(|h| *h != id);
    if is_aura {
        let legal = host_here
            .filter(|h| crate::engine::targets::can_enchant(s, id, *h, controller))
            // Rule 702.16c.
            .filter(|h| !crate::engine::targets::protected_from(s, *h, Some(id)));
        let Some(host) = legal else {
            s.log(msg!("log-cant-enchant-stays", card = s.name_arg(id)));
            return None;
        };
        return move_object_inner(
            s,
            id,
            Zone::Battlefield,
            Some(controller),
            false,
            false,
            Some(Target::Object(host)),
            false,
        );
    }
    let legal =
        host_here.filter(|h| crate::engine::targets::can_attach(s, id, *h, controller, false));
    if legal.is_none() {
        s.log(msg!("log-enters-unattached", card = s.name_arg(id)));
    }
    move_object_inner(
        s,
        id,
        Zone::Battlefield,
        Some(controller),
        false,
        false,
        legal.map(Target::Object),
        false,
    )
}

/// Rules 303.4f / 702.5d: puts an Aura card with "enchant player" onto the
/// battlefield under `controller`'s control attached to `player`. Rule
/// 303.4i: one that can't legally enchant that player (or isn't such an
/// Aura) stays in its zone.
pub(crate) fn move_to_battlefield_attached_to_player(
    s: &mut GameState,
    id: ObjectId,
    controller: PlayerId,
    player: PlayerId,
) -> Option<ObjectId> {
    let filter = s.object(id)?.card.enchant_player();
    let legal = filter.is_some_and(|f| enchants_player_ok(s, f, controller, player));
    if !legal {
        s.log(msg!("log-cant-enchant-stays", card = s.name_arg(id)));
        return None;
    }
    move_object_inner(
        s,
        id,
        Zone::Battlefield,
        Some(controller),
        false,
        false,
        Some(Target::Player(player)),
        false,
    )
}

/// Rule 702.5d: whether an Aura with "enchant [filter] player" controlled
/// by `controller` may enchant `player`.
pub(crate) fn enchants_player_ok(
    s: &GameState,
    filter: crate::target::ControllerFilter,
    controller: PlayerId,
    player: PlayerId,
) -> bool {
    s.player(player).in_game()
        && match filter {
            crate::target::ControllerFilter::You => player == controller,
            crate::target::ControllerFilter::Opponent => player != controller,
            _ => true,
        }
}

/// Rules 303.4c / 702.5d / 702.16c: whether the Aura `aura`, on the
/// battlefield, can become attached to `player`: it enchants players, that
/// one among them, isn't a creature, and they have no protection from it.
pub(crate) fn can_enchant_player(s: &GameState, aura: ObjectId, player: PlayerId) -> bool {
    s.object(aura)
        .filter(|o| o.is_on_battlefield())
        .and_then(|o| Some((o.controller, o.card.enchant_player()?)))
        .is_some_and(|(controller, filter)| enchants_player_ok(s, filter, controller, player))
        && !s.is_creature(aura)
        && !crate::engine::targets::player_protected_from(s, player, aura)
}

/// Rule 401.7: puts a card into its owner's library "Nth from the top";
/// in a library with fewer than N cards it goes on the bottom.
pub(crate) fn move_to_library_nth_from_top(
    s: &mut GameState,
    id: ObjectId,
    n: u32,
) -> Option<ObjectId> {
    let owner = s.object(id)?.owner;
    let library = Zone::Library(owner);
    // The N-1 cards above it must already be there (it isn't one of them).
    let others = s.player(owner).library.iter().filter(|c| **c != id).count();
    if others < n as usize {
        let new = move_object_inner(s, id, library, None, true, false, None, false)?;
        order_its_cards(s, id, owner, ArrivalPlace::LibraryBottom);
        return Some(new);
    }
    let new = move_object_inner(s, id, library, None, false, false, None, false)?;
    // It went on top; slide it down to position N (the library may have
    // been reshuffled by a replacement, in which case it stays put).
    // Rules 713.8 / 731.3: a melded or merged permanent is several cards
    // there, all on top now.
    let moved = order_its_cards(s, id, owner, ArrivalPlace::LibraryTop);
    let moved = moved.unwrap_or_else(|| vec![new]);
    let lib = &mut s.player_mut(owner).library;
    if lib.starts_with(&moved) {
        lib.drain(..moved.len());
        let place = (n as usize).saturating_sub(1).min(lib.len());
        lib.splice(place..place, moved);
    }
    Some(new)
}

/// Rules 713.8a / 731.3a: the cards the melded or merged permanent
/// `permanent` became in its owner's library, highest first, for that player
/// to order where they are; `None` if it's one card there.
fn order_its_cards(
    s: &mut GameState,
    permanent: ObjectId,
    owner: PlayerId,
    place: ArrivalPlace,
) -> Option<Vec<ObjectId>> {
    let library = &s.player(owner).library;
    let there: Vec<ObjectId> = library
        .iter()
        .copied()
        .filter(|c| s.object(*c).is_some_and(|o| o.came_from(permanent)))
        .collect();
    // Rule 111.1: a token isn't a card.
    let cards: Vec<ObjectId> = there
        .iter()
        .copied()
        .filter(|c| s.object(*c).is_some_and(|o| !o.card.is_token))
        .collect();
    if cards.len() > 1 {
        s.arrivals
            .extend(cards.iter().map(|&now| crate::state::Arrival {
                card: now,
                now,
                owner,
                place,
            }));
    }
    (there.len() > 1).then_some(there)
}

/// Rules 601.2a / 601.2g-h: `card`'s costs are about to be paid. It's on the
/// stack by then, so until `paid_for` nothing finds it in the zone it's cast
/// from: a mill takes the card under it, and what would return or remove it
/// doesn't.
pub(crate) fn begin_to_pay_for(s: &mut GameState, card: ObjectId) {
    if let Some(from) = s.object(card).map(|o| o.zone) {
        let top_of_library =
            matches!(from, Zone::Library(p) if s.player(p).library.first() == Some(&card));
        remove_from_zone_list(s, card, from);
        s.paid_for = Some(crate::state::PaidFor {
            card,
            top_of_library,
        });
    }
}

/// Rule 601.2a: `card`, its costs paid, becomes a spell.
pub(crate) fn paid_for(s: &mut GameState, card: ObjectId) -> Option<ObjectId> {
    s.paid_for = None;
    move_object(s, card, Zone::Stack)
}

#[allow(clippy::too_many_arguments)]
fn move_object_inner(
    s: &mut GameState,
    id: ObjectId,
    to: Zone,
    controller: Option<PlayerId>,
    library_bottom: bool,
    kicked: bool,
    attach_to: Option<Target>,
    face_down: bool,
) -> Option<ObjectId> {
    // Rule 601.2a: a card whose costs are being paid is on the stack.
    if s.paid_for.is_some_and(|p| p.card == id) {
        return None;
    }
    // Rule 614.17d: "can't enter the battlefield" stops the move.
    if to == Zone::Battlefield {
        let under = controller.unwrap_or(s.object(id)?.owner);
        if entering::cant_enter(s, id, under) {
            s.log(msg!("log-cant-enter", card = s.name_arg(id)));
            return None;
        }
    }
    // Rule 101.2: "triggered abilities you control can't cause you to exile
    // [this]" stops an effect that would exile it, not one replacing where
    // it would go.
    if to == Zone::Exile && s.cant_be_exiled_by_this(id) {
        return None;
    }
    // Rule 400.3: an object headed for a library, hand or graveyard goes to
    // its owner's, whoever controlled it and whatever the effect said.
    let owner = s.object(id)?.owner;
    let to = match to {
        Zone::Library(_) => Zone::Library(owner),
        Zone::Hand(_) => Zone::Hand(owner),
        Zone::Graveyard(_) => Zone::Graveyard(owner),
        other => other,
    };
    // Moving within the same library only reorders it: rule 400.7 applies to
    // zone changes, and this isn't one. (An object exiled while in exile
    // doesn't change zones either, but still becomes a new object, rules
    // 400.8 / 406.7, like any move below.)
    if let Zone::Library(_) = to
        && s.object(id).is_some_and(|o| o.zone == to)
    {
        remove_from_zone_list(s, id, to);
        push_to_zone_list(s, id, to, library_bottom);
        return Some(id);
    }
    // Rule 111.8: a token that has left the battlefield can't change zones
    // again; it stays where it is until state-based actions remove it
    // (704.5d).
    if s.object(id)
        .is_some_and(|o| o.card.is_token && o.zone != Zone::Battlefield)
    {
        s.log(msg!("log-token-left-stays", card = s.name_arg(id)));
        return None;
    }
    // Rule 400.6: the event moving the object is known (a move to this
    // zone); replacement effects that apply to it are applied first, and
    // the object ends up wherever they send it. Rule 614.1a replacement
    // effects on the move itself: "if this would
    // die, exile it instead" (from an effect this turn) and "if [filter]
    // would be put into a graveyard from anywhere, [exile it / shuffle it
    // into its owner's library] instead" (from static abilities, including
    // the card's own wherever it is). Rule 616.1f: once one has sent it
    // elsewhere, the others no longer apply.
    let mut exiled_with_source: ExiledWith = None;
    // Rule 614.1a: what follows it going elsewhere.
    let mut follows: ThenFollows = vec![];
    // Rules 614.1a / 122.6: "exile it with an ice counter on it instead".
    let mut exile_counters: Vec<(CounterKind, u32)> = vec![];
    // Rule 614.1a: "if this permanent would leave the battlefield, exile it
    // instead of putting it anywhere else", from a static ability or from
    // an effect on this permanent. (Every other replacement of the move
    // leaves it applicable, so in any order it ends up exiled, 616.1.)
    let to = if to != Zone::Exile
        && to != Zone::Battlefield
        && s.object(id).is_some_and(|o| o.is_on_battlefield())
        && replacement::static_replacements(s, Some(id), |e| matches!(e, ProposedEvent::LeavesBattlefield { .. }))
            .into_iter()
            .any(|(src, _, st)| {
                matches!(st, StaticAbility::Replace {
                event: ProposedEvent::LeavesBattlefield { what },
                instead: Instead::Exile,
            } if crate::engine::targets::object_matches(s, &what, id, Asker::new(src.controller, Some(src.id))))
            }) {
        s.log(msg!("log-exiled-instead", card = s.name_arg(id)));
        Zone::Exile
    } else {
        to
    };
    // Rule 401.4: a card a replacement put on top or at the bottom of its
    // owner's library, for its owner to order with others put there at the
    // same time.
    let mut to_order = None;
    // Rule 731.3e: where the cards of a merged permanent that's a token go,
    // when it's not where it goes.
    let mut its_cards: Option<GoesElsewhere> = None;
    let (to, library_bottom, shuffle_after) = match to {
        Zone::Graveyard(_) => {
            let obj = s.object(id)?;
            let affected = obj.controller;
            // Rules 614.1a / 616.1: an optional replacement is its
            // controller's choice, asked before the action that moves it
            // (`Decision::OptionalReplacement`).
            let chosen = optional_replacements_chosen(s, id);
            // Where it goes, and what it's exiled with (the whole outcome).
            let mut dest: GraveyardOutcome = ((to, library_bottom, None), None, vec![]);
            crate::engine::replacement::apply_all(
                s,
                &mut dest,
                affected,
                Target::Object(id),
                |s, _| {
                    msg!(
                        "replacement-event-put-into-graveyard",
                        card = s.name_arg(id)
                    )
                },
                |s, dest| graveyard_replacements(s, id, dest.0.0, &chosen),
                |s, dest, one| apply_graveyard_instead(s, id, owner, dest, &mut follows, one),
            );
            to_order = match dest.0 {
                (Zone::Library(_), true, None) => Some(ArrivalPlace::LibraryBottom),
                (Zone::Library(_), false, None) => Some(ArrivalPlace::LibraryTop),
                _ => None,
            };
            exiled_with_source = dest.1;
            exile_counters = dest.2;
            if matches!(dest.0.0, Zone::Graveyard(_)) {
                its_cards = cards_go_elsewhere(s, id, &chosen);
            }
            dest.0
        }
        _ => (to, library_bottom, None),
    };
    // Rules 614.1a / 614.12: "if [filter] would enter, [exile it / shuffle
    // it into its owner's library] instead".
    let from = s.object(id)?.zone;
    let instead = (to == Zone::Battlefield && from != Zone::Battlefield)
        .then(|| instead_of_entering(s, id, controller.unwrap_or(owner)))
        .flatten();
    let (to, controller, shuffle_after) = match instead {
        Some((to, by)) => (
            to,
            None,
            matches!(to, Zone::Library(_)).then_some((owner, by)),
        ),
        None => (to, controller, shuffle_after),
    };
    // Rules 707.10a / 704.5e / 608.3f: a copy of a spell in a zone other than the
    // stack ceases to exist; that state-based action is performed as the
    // copy leaves the stack, since nothing can refer to it in between
    // (707.10f / 111.13: a copied permanent spell becomes a token instead).
    // A copy of a card made to be cast (707.12) moves to the stack normally.
    if s.object(id)
        .is_some_and(|o| o.is_copy && !(o.zone != Zone::Stack && to == Zone::Stack))
    {
        if to == Zone::Battlefield {
            // Rule 709.5b: a copy of a Room spell becomes the whole Room.
            let mut card = crate::mechanics::room::whole_card((*s.object(id)?.card).clone());
            card.is_token = true;
            let controller = controller.unwrap_or(s.object(id)?.owner);
            let whose = (controller, controller);
            return create_token_carrying(s, card, whose, Some(id), false, vec![], attach_to);
        }
        s.log(msg!("log-copy-ceases-to-exist", card = s.name_arg(id)));
        // Rules 113.7a / 608.2h: a copy that left the stack is judged by
        // how it last existed there ("the mana spent to cast that spell"),
        // like a spell card that left it.
        if let Some(old) = s.object(id).filter(|o| o.zone == Zone::Stack) {
            let mut snapshot = old.clone();
            snapshot.card = s.characteristics_arc(id)?;
            snapshot.copiable_as_it_left = Some(old.card.clone());
            s.last_known.insert(id, snapshot.into());
        }
        remove_object(s, id);
        return None;
    }
    // Rules 400.4 / 400.4a: an instant or sorcery card can't enter the
    // battlefield; it stays where it was. Rule 712.11b: that includes a
    // modal double-faced card whose front face (the face it has here,
    // 712.6a) isn't a permanent card.
    let from = s.object(id)?.zone;
    if to == Zone::Battlefield && from != Zone::Battlefield {
        let chars = s.characteristics_arc(id)?;
        if chars.has_type(CardType::Instant) || chars.has_type(CardType::Sorcery) {
            s.log(msg!("log-cant-enter-stays", card = s.name_arg(id)));
            return None;
        }
    }
    // Rule 303.4f: an Aura entering other than by resolving as an Aura
    // spell (whose target says what it enchants, 608.3c) needs something
    // to enchant; 303.4g: with nothing legal, it stays where it was
    // (`could_enter_battlefield` asks the same).
    let choose_enchanted = to == Zone::Battlefield
        && attach_to.is_none()
        && from != Zone::Stack
        && from != Zone::Battlefield
        && has_enchant(s, id);
    if choose_enchanted && !could_enchant(s, id, controller.unwrap_or(s.object(id)?.owner), &[]) {
        s.log(msg!("log-nothing-to-enchant-stays", card = s.name_arg(id)));
        return None;
    }
    // Rules 613.1f / 603.10a: abilities the object gained (until end of
    // turn) are part of how it last existed, so a granted "when this dies"
    // ability triggers too.
    // Rule 603.10a: one of several leaving at the same time is as it was
    // before the first of them left ("another Wizard" still there).
    let leaving_battlefield = s.object(id).is_some_and(|o| o.zone == Zone::Battlefield);
    let before = if leaving_battlefield {
        crate::engine::history::before_departures(s)
            .get(&id)
            .cloned()
    } else {
        None
    };
    let goaded = if leaving_battlefield {
        crate::engine::history::goaded_before_departures(s, id)
    } else {
        vec![]
    };
    let alone_in_combat =
        leaving_battlefield && crate::engine::history::alone_before_departures(s, id);
    let base_power = if leaving_battlefield {
        crate::engine::history::base_power_before_departures(s, id)
    } else {
        None
    };
    let base_toughness = if leaving_battlefield {
        crate::engine::history::base_toughness_before_departures(s, id)
    } else {
        None
    };
    let last_known = match before {
        Some(c) => c,
        None => s.characteristics_arc(id)?,
    };
    // Rule 122.2: "counters remain on [this] as it moves", if it has the
    // ability in the zone it's leaving, as it last existed there.
    let counters_remain = last_known.abilities.iter().any(|a| {
        matches!(a, Ability::Static(StaticAbility::CountersRemain { except })
            if !except.iter().any(|z| crate::engine::targets::zone_ok(*z, to)))
    });
    // Who could see it (or knew it) before it moved: entering a library,
    // they know which card it is there (401.2; `visibility` module doc),
    // and entering any hidden zone, the log names it to them.
    let knew = if matches!(to, Zone::Library(_) | Zone::Hand(_)) {
        crate::visibility::knowers(s, id)
    } else {
        vec![]
    };
    // Rule 406.3: who could look at it, exiled face down.
    let seen_in_exile = crate::visibility::seen_face_down_in_exile(s, id);
    // Rule 400.7: where it stays if it doesn't enter after all
    // (`never_left`). One leaving with it may have left already.
    let zone_was = if to == Zone::Battlefield && from != Zone::Battlefield {
        let before = s
            .entering
            .iter()
            .map(|e| &e.zone_was)
            .find(|was| was.contains(&id))
            .cloned();
        before.unwrap_or_else(|| zone_list_mut(s, from).cloned().unwrap_or_default())
    } else {
        vec![]
    };
    let everyone: Vec<PlayerId> = s.players_in_game().collect();
    let put_under = controller.unwrap_or(owner);
    let new_controller = match to == Zone::Battlefield && from != Zone::Battlefield {
        true => entering_controller(s, id, put_under),
        false => put_under,
    };
    let old = s.objects.remove(&id)?;
    remove_from_zone_list(s, id, old.zone);
    // Rule 701.20a: cards revealed to cast a spell stay revealed until it
    // leaves the stack.
    if old.zone == Zone::Stack {
        crate::visibility::spell_left_stack(s, id);
    }
    if old.zone == Zone::Battlefield {
        leave_battlefield_cleanup(s, id);
        // Rule 610.3: cards exiled "until this leaves" come back.
        return_exiled_with(s, &old.exiled_until_leaves);
        crate::mechanics::phasing::source_left(s, id);
        // Rule 723.3c: designations tied to it end (the copy of its
        // prepare spell leaves with it).
        crate::mechanics::left_battlefield(s, &old);
    }
    // Rules 707.5 / 400.7: a permanent that entered as a copy is its own
    // card again anywhere else. Rules 716.3b / 716.4 / 721.3b / 721.4: a
    // card being cast as an Adventure or an Omen has the inset spell's
    // characteristics on the stack only.
    // Rule 709.3b: so does a split card cast as one of its halves. Rules
    // 719.3b / 719.4: a prototyped spell has its prototyped characteristics
    // on the stack and as the permanent it becomes, nowhere else.
    let cast_characteristics = (to == Zone::Stack
        && (old.card.is_inset_spell || crate::mechanics::room::is_cast_half(&old.card)))
        || crate::mechanics::prototype::keeps_characteristics(&old.card, old.zone, to)
        || crate::mechanics::cleave::keeps_characteristics(&old, to)
        || crate::mechanics::splice::keeps_characteristics(&old, to)
        // Rules 608.3 / 707.10: a copied spell becomes what it copied.
        || (old.is_remembered_spell && to == Zone::Battlefield);
    let card = match &old.original_card {
        Some(own) if !cast_characteristics => own.clone(),
        _ => old.card.clone(),
    };
    // Rules 712.6a / 712.11: a double-faced card anywhere but the
    // battlefield and the stack has its front face up, and one entering the
    // battlefield from anywhere else does too (whoever puts it onto the
    // battlefield transformed turned it over first, 712.11a); 712.10: a
    // spell becoming a permanent keeps the face it had on the stack, and
    // 712.8b: a card cast was turned over as it was cast, if at all.
    let card = if to == Zone::Battlefield && old.zone != Zone::Battlefield {
        // Rule 614.1c: a keyword may say it enters transformed (daybound
        // at night, 702.145b).
        crate::mechanics::entering_face(s, card)
    } else if to == Zone::Stack {
        card
    } else {
        crate::mechanics::double_faced::front_face(card)
    };
    // Rules 710.2 / 710.4: a flip card is unflipped anywhere else, and as
    // it enters, unless an effect puts it there flipped (110.5b).
    let flipped = old.flipped && to == Zone::Battlefield && old.zone != Zone::Battlefield;
    let card = crate::mechanics::flip::half(card, flipped);
    // Rules 713.8 / 731.3 / 400.7: a melded or merged permanent leaving the
    // battlefield (or failing to enter it) is each of its cards and tokens
    // in the new zone, each a new object: the first is the object this move
    // is about, the others join it (713.8d / 731.3d: the same replacement
    // effects sent them all there). A card goes first, for what finds the
    // object later: a token ceases to exist.
    let mut pieces = match to {
        Zone::Battlefield => vec![],
        _ => old.representing(),
    };
    if let Some(i) = pieces.iter().position(|(c, _)| !c.is_token) {
        pieces[..=i].rotate_right(1);
    }
    // Rule 731.3e: a token among them is what the permanent goes as.
    if its_cards.is_some() {
        pieces.sort_by_key(|(c, _)| !c.is_token);
    }
    let was_face_down = pieces
        .first()
        .map_or(old.face_down_as.is_some(), |(_, down)| *down);
    let mut pieces = pieces.into_iter().map(|(card, down)| {
        let card = crate::mechanics::double_faced::front_face(card);
        (crate::mechanics::flip::half(card, false), down)
    });
    let card = pieces.next().map_or(card, |(card, _)| card);
    let other_cards: Vec<_> = pieces.collect();
    let new_id = s.new_object(card, old.owner, to);
    if cast_characteristics && let Some(obj) = s.object_mut(new_id) {
        obj.original_card = old.original_card.clone();
    }
    // Rule 109.5: "exiled by an ability you controlled".
    if to == Zone::Exile
        && let Some(by) = s.resolving.as_ref().filter(|r| !r.spell)
    {
        let by = by.controller;
        if let Some(obj) = s.object_mut(new_id) {
            obj.exiled_by_ability_of = Some(by);
        }
    }
    // Rules 400.7a / 112.4: effects on a permanent spell carry over to the
    // permanent.
    if old.zone == Zone::Stack && to == Zone::Battlefield {
        carry_to_permanent(s, id, new_id);
    } else {
        forget_effects_on(s, id);
    }
    // Rules 302.2 / 116.2a: who puts it onto the battlefield: the player it's
    // put there under the control of, unless the instruction was another's.
    let put_by = (to == Zone::Battlefield).then(|| old.put_by.unwrap_or(put_under));
    if let Some(obj) = s.object_mut(new_id) {
        obj.controller = new_controller;
        obj.put_by = put_by;
        // Rules 110.2b / 400.7a: control of a permanent spell carries over
        // to the permanent, whose default controller is the spell's, unless
        // a replacement effect made it enter under another's.
        if old.zone == Zone::Stack && to == Zone::Battlefield && old.base_controller.is_some() {
            obj.base_controller = if Some(new_controller) == controller {
                old.base_controller
            } else {
                Some(new_controller)
            };
        }
        // Rule 122.2: counters don't stay on an object that changes zones,
        // unless its own ability says so. They aren't put on it (122.6).
        if counters_remain {
            obj.counters = old.counters.clone();
            obj.counter_timestamps = old.counter_timestamps.clone();
        }
        obj.flipped = flipped;
        obj.kicked = kicked;
        // Rule 702.33f: which kicker costs the spell was kicked with.
        if kicked && old.zone == Zone::Stack && to == Zone::Battlefield {
            obj.kicked_with = old.kicked_with;
        }
        // Rule 702.167c: the cards used to craft it, known as it enters.
        if to == Zone::Battlefield && old.zone == Zone::Exile {
            obj.crafted_with = old.crafted_with.clone();
        }
        obj.previous_id = Some(id);
        // Rule 122.2: counters cease to exist, unless the object says
        // otherwise in the zone it's leaving.
        if counters_remain {
            obj.counters = old.counters.clone();
            obj.counter_timestamps = old.counter_timestamps.clone();
        }
        // Rule 603.6a: where a permanent entered from ("enters from a
        // graveyard"); rule 610.3: where an exiled card was before, for an
        // "until" effect to return it there.
        if to == Zone::Battlefield || to == Zone::Exile {
            obj.entered_from = Some(old.zone);
        }
        // Rule 406.3a: exiled face down, it has no characteristics from
        // the start.
        if face_down && to == Zone::Exile {
            obj.face_down = true;
        }
        // Rule 707.12: a copy of a card cast from its zone is still a copy
        // (a spell that ceases to exist once it leaves the stack).
        obj.is_copy = old.is_copy && to == Zone::Stack;
        obj.played_enters_tapped = old.played_enters_tapped && to == Zone::Battlefield;
        obj.land_played_by = old
            .land_played_by
            .filter(|_| to == Zone::Battlefield && !old.is_on_battlefield());
        obj.put_onto_battlefield_tapped =
            old.put_onto_battlefield_tapped && to == Zone::Battlefield;
        obj.put_onto_battlefield_enchanting = old
            .put_onto_battlefield_enchanting
            .clone()
            .filter(|_| to == Zone::Battlefield);
        if to == Zone::Battlefield {
            obj.put_onto_battlefield_with = old.put_onto_battlefield_with.clone();
            obj.put_onto_battlefield_with_if = old.put_onto_battlefield_with_if.clone();
        }
        // Rules 400.7 / 607.1: the new object's abilities aren't linked to
        // what the old one exiled, so `exiled_with` starts empty; a
        // leaves-the-battlefield ability finds the old object's cards
        // through last known information (603.10a). Rule 607.2q: cards
        // exiled paying a permanent spell's cost stay with the spell and
        // the permanent it becomes.
        if to == Zone::Stack || (old.zone == Zone::Stack && to == Zone::Battlefield) {
            obj.exiled_with = old.exiled_with.clone();
        }
        // Rule 702.143c: a foretold card that becomes a spell was foretold;
        // so is the permanent the spell becomes (400.7d).
        obj.was_foretold =
            (to == Zone::Stack && old.zone == Zone::Exile && old.foretold_turn.is_some())
                || (old.zone == Zone::Stack && to == Zone::Battlefield && old.was_foretold);
        if old.zone == Zone::Stack && to == Zone::Battlefield {
            remember_the_spell(obj, &old);
            // Rule 709.5d: the half cast enters unlocked.
            obj.unlocked = crate::mechanics::room::cast_half(&old.card)
                .into_iter()
                .collect();
        }
        // Rules 702.103b / 400.7d: a card cast bestowed is a bestowed Aura
        // spell, and the permanent it becomes a bestowed Aura.
        obj.bestowed = old.bestowed
            && (to == Zone::Stack || (old.zone == Zone::Stack && to == Zone::Battlefield));
        obj.mutating = old.mutating && to == Zone::Stack;
        // Rule 506.3a: entering tapped and attacking (702.190b, 702.49c).
        if to == Zone::Battlefield {
            obj.enters_attacking = old.enters_attacking;
        }
        // Rules 701.42a / 713.6: the cards being melded enter as one
        // permanent.
        if to == Zone::Battlefield && old.zone != Zone::Battlefield {
            obj.melded = old.melded.clone();
        }
        // Rules 708.3 / 708.4: a card turned face down as it's cast or put
        // onto the battlefield is face down there; 702.37c: a face-down
        // spell resolves into a face-down permanent. Anywhere else it's a
        // new, face-up object (400.7).
        if old.face_down_as.is_some() && (to == Zone::Stack || to == Zone::Battlefield) {
            obj.face_down = true;
            obj.face_down_as = old.face_down_as;
        }
    }
    crate::visibility::learn(s, new_id, &knew);
    // Rule 708.9: revealed as it leaves the battlefield or the stack.
    if was_face_down {
        crate::mechanics::face_down::left_face_down(s, &old, new_id, to);
    }
    if old.exiled_by_madness {
        crate::mechanics::madness::left_exile(s, id, new_id, to);
    }
    // Rule 608.3g: a spell's static ability may create a delayed triggered
    // ability as the permanent it becomes is put onto the battlefield.
    if old.zone == Zone::Stack && to == Zone::Battlefield {
        crate::mechanics::entered_from_stack(s, new_id);
    }
    if old.zone == Zone::Battlefield {
        // Rules 113.7a / 608.2h: last known information for the rest of the turn.
        let mut snapshot = old.clone();
        snapshot.card = last_known.clone();
        snapshot.copiable_as_it_left = Some(old.card.clone());
        (
            snapshot.attachment_ids_when_left,
            snapshot.attachments_when_left,
        ) = attachments_as_it_left(s, id).into_iter().unzip();
        // Rules 303.4c / 608.2h: an Aura on a card in a graveyard that had
        // already left it enchanted nothing as it last existed.
        if snapshot
            .attached_to
            .is_some_and(|h| s.object(h).is_none() && s.as_graveyard_card(h).is_some())
        {
            snapshot.attached_to = None;
        }
        // Rule 701.15b: goaded as it left.
        snapshot.goaded_as_it_left = goaded;
        // Rule 506.5: alone in combat as it left.
        snapshot.alone_in_combat_as_it_left = alone_in_combat;
        // Rule 603.10a: those still on the battlefield, by id.
        snapshot.attachment_ids_when_left = s
            .permanents()
            .filter(|a| a.attached_to == Some(id))
            .map(|a| a.id)
            .collect();
        // Rule 208.4b: its base power and toughness then.
        snapshot.base_power_as_it_left = base_power;
        snapshot.base_toughness_as_it_left = base_toughness;
        s.last_known.insert(id, snapshot.clone());
        s.last_known.insert(new_id, snapshot);
    }
    if old.zone == Zone::Stack {
        // Rules 113.7a / 608.2h: a spell that left the stack is judged by
        // how it last existed there ("the mana spent to cast that spell",
        // "this spell's mana value"), under its old id only.
        let mut snapshot = old.clone();
        snapshot.card = last_known.clone();
        snapshot.copiable_as_it_left = Some(old.card.clone());
        s.last_known.insert(id, snapshot);
    }
    if matches!(
        old.zone,
        Zone::Graveyard(_) | Zone::Exile | Zone::Command | Zone::Hand(_)
    ) {
        // Rule 608.2h: a card that left another zone while an effect
        // refers to it ("return target creature card from your graveyard
        // ... damage equal to that card's power", "the revealed card's mana
        // value") is judged by how it last existed there, under its old id
        // only (a hand is hidden: `GameState::view_for`). A card that left
        // the battlefield this turn keeps the information keyed to it from
        // there: its "this" abilities found the card it became that way
        // (rule 400.7e) and still look back at it (603.10a); how it was in
        // this zone is kept apart (`last_known_off_battlefield`).
        let mut snapshot = old.clone();
        snapshot.card = last_known.clone();
        if old.face_down {
            snapshot.revealed.extend(seen_in_exile);
        }
        // Rule 707.2: what a copy of it copies, where an effect changed it
        // (compared by value: the layers may hand back an equal card).
        if last_known != old.card {
            snapshot.copiable_as_it_left = Some(old.card.clone());
        }
        if s.last_known.contains_key(&id) {
            s.last_known_off_battlefield.insert(id, snapshot);
        } else {
            s.last_known.insert(id, snapshot);
        }
    }
    push_to_zone_list(s, new_id, to, library_bottom);
    let card = crate::visibility::moved_name(s, &old, new_id, &knew);
    s.log(msg!(
        "log-moves",
        card = card,
        from = crate::engine::log::zone(s, old.zone),
        to = crate::engine::log::zone(s, to),
        id = id.to_string(),
        new_id = new_id.to_string()
    ));
    // Rules 713.8 / 731.3: its other cards and tokens.
    let mut joined: Vec<ObjectId> = vec![];
    let mut elsewhere: Vec<ObjectId> = vec![];
    for (card, face_down) in other_cards {
        // Rule 731.3e.
        let (to, library_bottom) = match &its_cards {
            Some(dest) if !card.is_token => (dest.to, dest.library_bottom),
            _ => (to, library_bottom),
        };
        let other = s.new_object(card, old.owner, to);
        if let Some(obj) = s.object_mut(other) {
            obj.controller = new_controller;
            obj.previous_id = Some(id);
            if to == Zone::Exile {
                obj.entered_from = Some(old.zone);
            }
        }
        push_to_zone_list(s, other, to, library_bottom);
        // What was face up was seen; what was face down, by who could look.
        let mut knew = match face_down {
            false => everyone.clone(),
            true if old.face_down => knew.clone(),
            true => vec![old.controller],
        };
        crate::visibility::learn(s, other, &knew);
        if face_down {
            crate::mechanics::face_down::left_face_down(s, &old, other, to);
        }
        let card = s.object(other).expect("just made").name_arg();
        knew.extend(crate::visibility::knowers(s, other));
        let card = crate::visibility::name_known_to(s, card, knew, None);
        s.log(msg!(
            "log-moves-too",
            card = card,
            from = crate::engine::log::zone(s, old.zone),
            to = crate::engine::log::zone(s, to),
            id = id.to_string(),
            new_id = other.to_string()
        ));
        match &its_cards {
            Some(_) if s.object(other).is_some_and(|o| !o.card.is_token) => elsewhere.push(other),
            _ => joined.push(other),
        }
    }
    // Rule 404.3: cards put into one graveyard at the same time, when a card
    // of the game looks at their order; 713.8a / 731.3a: a melded or merged
    // permanent's cards included.
    let place = match to {
        Zone::Graveyard(_) if s.card_table.reads_graveyard_order() => Some(ArrivalPlace::Graveyard),
        _ => to_order,
    };
    let arrived = std::iter::once((id, new_id, place))
        .chain(joined.iter().map(|o| (*o, *o, place)))
        .chain(elsewhere.iter().map(|o| {
            let place = its_cards.as_ref().and_then(GoesElsewhere::place);
            (*o, *o, place)
        }));
    for (card, now, place) in arrived.collect::<Vec<_>>() {
        // Rule 111.1: a token isn't a card.
        if let Some(place) = place
            && s.object(now).is_some_and(|o| !o.card.is_token)
        {
            s.arrivals.push(crate::state::Arrival {
                card,
                now,
                owner: old.owner,
                place,
            });
        }
    }
    // Rules 400.7 / 700.4 / 603.10: the zone change ("dies" when from the
    // battlefield to a graveyard); abilities and later questions about it
    // look back at the object as it last existed on the battlefield. A move
    // onto the battlefield is a zone change too, for what it left ("a card
    // leaves your graveyard", 603.10a); its entering is announced once the
    // entry is complete (`GameEvent::Entered`, 603.6a).
    let mut held_event = None;
    // Every zone change records the object as it last existed in the zone
    // it left (rules 603.10a, 608.2h): what looks back at it, or at an
    // object that has moved on since, is judged by that record.
    if to != old.zone {
        // Rule 601.2a: a card being cast was given the characteristics it
        // has as a spell (an Adventure or Omen, a split card's half,
        // prototyped: 716.3b, 709.3b, 719.3b) as it began to move; in the
        // zone it left it was its own card.
        let was_card = match &old.original_card {
            Some(own) if to == Zone::Stack && old.zone != Zone::Battlefield => own.clone(),
            _ => last_known.clone(),
        };
        let was = Some(std::sync::Arc::new(
            crate::event::LastKnown::new(was_card, old.controller, old.card.is_token)
                .owned_by(old.owner),
        ));
        let event = GameEvent::ZoneChange {
            object: new_id,
            from: old.zone,
            to,
            player: old.controller,
            last_known: was,
            cause: s.resolving_controller(),
            crafting: s.crafting,
            melded_card: false,
            // Rule 608.2n: the spell that is resolving, leaving the stack
            // as it finishes.
            resolved: old.zone == Zone::Stack
                && s.resolving
                    .as_ref()
                    .is_some_and(|r| r.spell && r.source == id),
            sacrificed: s.sacrificing == Some(id),
            surveilled: s.surveilling == Some(id),
        };
        // Rule 614.1a: one that might not enter goes nowhere until that's
        // decided.
        if to == Zone::Battlefield && may_be_turned_away(s, new_id) {
            held_event = Some(Box::new(event));
        } else {
            triggers::fire(s, event);
        }
        // Rules 713.8 / 713.8e / 731.3: a melded or merged permanent's other
        // cards are put into a zone too (cards that moved, not more
        // permanents leaving the battlefield).
        let others: Vec<ObjectId> = joined.iter().chain(&elsewhere).copied().collect();
        for other in others.iter().copied() {
            let Some(there) = s.object(other).map(|o| o.zone) else {
                continue;
            };
            triggers::fire(
                s,
                GameEvent::ZoneChange {
                    object: other,
                    from: old.zone,
                    to: there,
                    player: old.controller,
                    last_known: None,
                    cause: s.resolving_controller(),
                    crafting: s.crafting,
                    melded_card: true,
                    resolved: false,
                    sacrificed: s.sacrificing == Some(id),
                    surveilled: s.surveilling == Some(id),
                },
            );
        }
        // Rule 700.11: a permanent card put into a graveyard from anywhere
        // is its owner's descent, judged by the card as it is there (a
        // token isn't a card; a copy of a spell never gets there).
        for card in std::iter::once(new_id).chain(others) {
            if let Some(Zone::Graveyard(owner)) = s.object(card).map(|o| o.zone)
                && s.object(card).is_some_and(|o| !o.card.is_token)
                && s.characteristics_arc(card)
                    .is_some_and(|c| c.is_permanent_card())
            {
                triggers::fire(
                    s,
                    GameEvent::Descended {
                        player: owner,
                        card,
                    },
                );
            }
        }
    }
    // Rule 603.10c: an Aura or Equipment leaving the battlefield becomes
    // unattached; its "becomes unattached" ability looks back.
    if old.zone == Zone::Battlefield
        && let Some(host) = old.attached_to
        && s.object(host).is_some_and(|o| o.is_on_battlefield())
    {
        triggers::became_unattached(s, new_id, host, &last_known, old.controller);
    }
    if old.zone == Zone::Battlefield {
        effects_continue(s, &old, &last_known);
        triggers::left_battlefield(s, id, new_id, to);
        // Rule 603.10d: leaving the battlefield, it's no longer controlled
        // by anyone ("when you lose control of ...").
        if to != Zone::Battlefield {
            triggers::lost_control(s, id, old.controller);
        }
    }
    if to != Zone::Battlefield {
        // Rules 611.2e / 400.7: changes waiting for this object to enter
        // (a spell cast with a permission that says what it is as it
        // enters) end with it when it goes anywhere else (countered).
        s.entering_with.retain(|(o, _)| *o != id);
    }
    if to == Zone::Battlefield {
        match attach_to {
            Some(Target::Object(host)) => attach(s, new_id, host),
            // Rule 702.145b: not one entering transformed into something
            // else.
            Some(Target::Player(player))
                if s.object(new_id)
                    .is_some_and(|o| o.card.enchant_player().is_some()) =>
            {
                attach_to_player(s, new_id, player)
            }
            _ => {}
        }
        // Rule 611.2e.
        let (with, others) = std::mem::take(&mut s.entering_with)
            .into_iter()
            .partition(|(o, _)| *o == id);
        s.entering_with = others;
        apply_entering_with(s, new_id, with);
        enter_battlefield(s, new_id, choose_enchanted);
        if let Some(event) = held_event {
            match s.entering.iter_mut().find(|e| e.object == new_id) {
                Some(e) => {
                    e.held_event = Some(event);
                    e.zone_was = zone_was;
                    // What it is again if it stays (`never_left`): a hidden
                    // zone's card isn't otherwise kept.
                    if matches!(old.zone, Zone::Hand(_) | Zone::Library(_)) {
                        s.last_known.insert(id, old);
                    }
                }
                None => triggers::fire(s, *event),
            }
        }
    }
    if let Some((owner, cause)) = shuffle_after {
        shuffle_library_because(s, owner, Some(cause));
    }
    sent_elsewhere(s, new_id, exile_counters, exiled_with_source, follows);
    // Rule 731.3e.
    if let Some(dest) = its_cards {
        if let Some((owner, cause)) = dest.shuffled {
            shuffle_library_because(s, owner, Some(cause));
        }
        for card in elsewhere {
            sent_elsewhere(
                s,
                card,
                dest.counters.clone(),
                dest.exiled_with.clone(),
                dest.follows.clone(),
            );
        }
    }
    Some(new_id)
}

/// Runs `f` with the permanents `ids`, which are just entering, not on the
/// battlefield yet (rule 614.12), then puts them back where they were.
pub(crate) fn without_on_battlefield(
    s: &mut GameState,
    ids: &[ObjectId],
    f: impl FnOnce(&mut GameState),
) {
    let was = s.battlefield.clone();
    s.battlefield.retain(|o| !ids.contains(o));
    f(s);
    let now = std::mem::take(&mut s.battlefield);
    s.battlefield = was
        .iter()
        .filter(|o| ids.contains(o) || now.contains(o))
        .chain(now.iter().filter(|o| !was.contains(o)))
        .copied()
        .collect();
}

/// Rules 401.4 / 404.3: the cards put into a library or a graveyard together
/// in the group of simultaneous events that just ended
/// (`GameState::arrivals`): two or more in one place go in the order their
/// owner chooses, asked before the action (`Decision::OrderLibraryCards`,
/// `Decision::OrderGraveyardCards`). In a library the order is known only to that owner.
pub(crate) fn order_arrivals(s: &mut GameState) {
    if s.arrivals.is_empty() {
        return;
    }
    // Each place's cards: (id before the move, id there).
    type Group = ((PlayerId, ArrivalPlace), Vec<(ObjectId, ObjectId)>);
    let arrivals = std::mem::take(&mut s.arrivals);
    let mut groups: Vec<Group> = vec![];
    for a in arrivals {
        let there = match a.place {
            ArrivalPlace::Graveyard => &s.player(a.owner).graveyard,
            _ => &s.player(a.owner).library,
        };
        // One that has left since is a new object (400.7).
        if !there.contains(&a.now) {
            continue;
        }
        let key = (a.owner, a.place);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, cards)) => cards.push((a.card, a.now)),
            None => groups.push((key, vec![(a.card, a.now)])),
        }
    }
    // Rule 101.4: the active player chooses first.
    let active = s.turn.active_player;
    groups.sort_by_key(|((owner, _), _)| *owner != active);
    for ((owner, place), cards) in groups {
        if cards.len() < 2 {
            continue;
        }
        let graveyard = place == ArrivalPlace::Graveyard;
        let bottom = place == ArrivalPlace::LibraryBottom;
        let before: Vec<ObjectId> = cards.iter().map(|(b, _)| *b).collect();
        let cards_before = before.clone();
        let names: Vec<String> = cards
            .iter()
            .map(|(_, now)| {
                let name = s.object(*now).map(|o| o.card.name.clone());
                name.unwrap_or_default()
            })
            .collect();
        let question = match graveyard {
            true => Decision::OrderGraveyardCards {
                player: owner,
                cards: before,
                names,
            },
            false => Decision::OrderLibraryCards {
                player: owner,
                cards: before,
                names,
                bottom,
            },
        };
        let order = ask(s, question, Shown::BeforeTheAction, |_, answer| {
            crate::engine::ask::in_order(&cards_before, answer)
        });
        if let Some(order) = order {
            // The positions the cards took now hold them in the chosen
            // order, highest first. A graveyard's top card is its last.
            let zone = match graveyard {
                true => &mut s.player_mut(owner).graveyard,
                false => &mut s.player_mut(owner).library,
            };
            let mut positions: Vec<usize> = cards
                .iter()
                .filter_map(|(_, now)| zone.iter().position(|c| c == now))
                .collect();
            positions.sort();
            if graveyard {
                positions.reverse();
            }
            let ordered: Vec<ObjectId> = order
                .iter()
                .filter_map(|b| cards.iter().find(|(c, _)| c == b).map(|(_, n)| *n))
                .collect();
            if ordered.len() == positions.len() {
                for (p, c) in positions.into_iter().zip(ordered) {
                    zone[p] = c;
                }
            }
            let player = s.player_arg(owner);
            s.log(match graveyard {
                true => msg!("log-orders-graveyard-cards", player = player),
                false => msg!("log-orders-library-cards", player = player),
            });
        }
        if !graveyard {
            let now: Vec<ObjectId> = cards.iter().map(|(_, n)| *n).collect();
            crate::visibility::placed_together(s, &now, crate::visibility::Arranged::ByOwner);
        }
    }
}

/// Rule 406.3: exiles `id` face down; returns the card it became. The log
/// names it only to the players who knew it before or may look at it there.
pub(crate) fn exile_face_down(s: &mut GameState, id: ObjectId) -> Option<ObjectId> {
    let knew = crate::visibility::knowers(s, id);
    let logged = s.log.clone();
    let new = move_object_inner(s, id, Zone::Exile, None, false, false, None, true)?;
    if !s.object(new).is_some_and(|o| o.zone == Zone::Exile) {
        return Some(new);
    }
    crate::visibility::exiled_unseen(s, new, &knew, &logged);
    Some(new)
}

/// Removes an object from the game entirely (tokens, rule 704.5d).
pub(crate) fn remove_object(s: &mut GameState, id: ObjectId) {
    // Rule 601.2a: a copy whose costs are being paid is on the stack.
    if s.paid_for.is_some_and(|p| p.card == id) {
        return;
    }
    if let Some(obj) = s.objects.remove(&id) {
        remove_from_zone_list(s, id, obj.zone);
        if obj.zone == Zone::Battlefield {
            leave_battlefield_cleanup(s, id);
            // Rule 723.3c: designations tied to it end (the copy of its
            // prepare spell ceases to exist).
            crate::mechanics::left_battlefield(s, &obj);
        }
        forget_effects_on(s, id);
    }
}

/// Rules 400.7a / 400.7c: the effects on a permanent spell go on applying to
/// the permanent it becomes (a card, or the token a copy of one becomes,
/// 608.3f).
pub(crate) fn carry_to_permanent(s: &mut GameState, spell: ObjectId, permanent: ObjectId) {
    // Rules 400.7a / 112.1: "if that spell would be put into a graveyard"
    // is said of the spell, which the permanent isn't.
    let of_the_spell = |s: &GameState, e: &crate::state::ContinuousEffect| {
        e.affected == [spell]
            && matches!(&e.kind, ContinuousEffectKind::PlayerAbilities { holder }
            if s.object(*holder).is_some_and(|o| {
                o.card.abilities.iter().all(|a| matches!(a, Ability::Static(
                    StaticAbility::Replace { event: ProposedEvent::PutIntoGraveyard { .. }, .. }
                )))
            }))
    };
    let ended: Vec<ContinuousEffectKind> = s
        .continuous_effects
        .iter()
        .filter(|e| of_the_spell(s, e))
        .map(|e| e.kind.clone())
        .collect();
    if !ended.is_empty() {
        end_effects_where(s, |e| ended.contains(&e.kind));
    }
    for e in &mut s.continuous_effects {
        for a in &mut e.affected {
            if *a == spell {
                *a = permanent;
            }
        }
        // Rules 611.2b / 702.62a: "for as long as [it is ...]" said of
        // the spell goes on with the permanent it becomes ("until you
        // lose control of the spell or the permanent it becomes").
        if let Duration::WhileMatches { object, .. } = &mut e.duration
            && *object == spell
        {
            *object = permanent;
        }
        // Rules 400.7c / 609.7a: a shield from the spell's damage is one
        // from the permanent's.
        if let ContinuousEffectKind::PreventionShield(shield) = &mut e.kind
            && shield.source == Some(spell)
        {
            shield.source = Some(permanent);
        }
    }
    // Rule 603.7g: a delayed ability created as the spell was cast is
    // about the permanent it becomes, which is its source too.
    for d in &mut s.delayed_triggers {
        if d.source == spell {
            d.source = permanent;
        }
        for t in &mut d.targets {
            if *t == crate::target::Target::Object(spell) {
                *t = crate::target::Target::Object(permanent);
            }
        }
        d.outer_roles.replace(spell, permanent);
    }
}

/// What the permanent a spell becomes knows of the spell (rule 400.7d), a
/// token that a copy of one becomes included (608.3f).
fn remember_the_spell(obj: &mut GameObject, old: &GameObject) {
    // Rule 601.2i: "if you cast it" is remembered by the permanent.
    obj.cast = old.cast;
    obj.cast_from_hand = old.cast_from_hand;
    obj.cast_from_graveyard = old.cast_from_graveyard;
    obj.cast_from_zone = old.cast_from_zone;
    obj.cast_by_its_permission = old.cast_by_its_permission;
    obj.cast_by = old.cast_by;
    // Rule 400.7d: the spell it was ("the second spell you cast").
    obj.spell_it_was = old.cast.then_some(old.id);
    // Rule 118.9: "cast for its warp cost" is remembered too.
    obj.alternative_cost_paid = old.alternative_cost_paid;
    obj.cast_when_sorcery_couldnt = old.cast_when_sorcery_couldnt;
    // Rules 400.7d / 607.2d: the creature type chosen as a cost.
    obj.chosen_creature_type = old.chosen_creature_type.clone();
    obj.second_chosen_type = old.second_chosen_type.clone();
    obj.held_as_cast = old.held_as_cast.clone();
    // Rule 107.3m: "enters with X" uses the X paid for the spell.
    obj.x = old.x;
    // Rule 601.2h: "the mana spent to cast it" (converge) is what
    // paid the spell it was.
    obj.mana_spent_to_cast = old.mana_spent_to_cast.clone();
    // Rules 702.66a / 400.7d: the cards its delve exiled.
    obj.delved = old.delved.clone();
    // Rules 702.138a / 400.7d: and those its escape cost did.
    obj.exiled_to_escape = old.exiled_to_escape.clone();
    obj.mana_spent_snow = old.mana_spent_snow.clone();
    obj.mana_spent_on_x = old.mana_spent_on_x.clone();
    obj.mana_spent_sources = old.mana_spent_sources.clone();
    obj.helped_by = old.helped_by;
    // Rules 118.9 / 400.7d: "if its [keyword] cost was paid".
    obj.costs_paid = old.costs_paid.clone();
}

/// Rule 400.7: continuous effects on an object don't follow it to a new
/// zone; an effect that no longer affects anything can be forgotten.
fn forget_effects_on(s: &mut GameState, id: ObjectId) {
    // Effects that applied only to this object end; those about players
    // (no affected objects) are untouched, and so is a shield from this
    // source's damage to players, to anything, or to whatever matches as it
    // would be dealt (rules 113.7a / 609.7a: its damage dealt as it last
    // existed, by an ability of it on the stack, is still its damage).
    end_effects_where(s, |e| {
        !e.affected.is_empty()
            && e.affected.iter().all(|a| *a == id)
            && !matches!(&e.kind, ContinuousEffectKind::PreventionShield(sh)
                if sh.source == Some(id)
                    && (!sh.players.is_empty() || sh.any_recipient || !sh.matching.is_empty()))
    });
    if s.continuous_effects
        .iter()
        .any(|e| e.affected.contains(&id))
    {
        for effect in &mut s.continuous_effects {
            effect.affected.retain(|a| *a != id);
        }
    }
}

pub(crate) fn remove_from_zone_list(s: &mut GameState, id: ObjectId, zone: Zone) {
    if let Some(list) = zone_list_mut(s, zone) {
        list.retain(|x| *x != id);
    }
}

/// The objects in `zone`, for the zones that keep a list of theirs.
fn zone_list_mut(s: &mut GameState, zone: Zone) -> Option<&mut Vec<ObjectId>> {
    Some(match zone {
        Zone::Library(p) => &mut s.player_mut(p).library,
        Zone::Hand(p) => &mut s.player_mut(p).hand,
        Zone::Graveyard(p) => &mut s.player_mut(p).graveyard,
        Zone::Battlefield => &mut s.battlefield,
        Zone::Exile => &mut s.exile,
        Zone::Command => &mut s.command,
        // Rule 400.11b: a card played from outside the game left its
        // owner's sideboard as it was given its object.
        Zone::Stack | Zone::PhasedOut | Zone::Outside(_) => return None,
    })
}

pub(crate) fn push_to_zone_list(s: &mut GameState, id: ObjectId, zone: Zone, library_bottom: bool) {
    match zone {
        // Rules 111.6 / 401.1: a token isn't a card, and a library is made of
        // cards. One put there is in that zone until state-based actions
        // are checked (111.7), but never among the cards an instruction
        // shuffles, draws, reveals or counts.
        Zone::Library(_) if s.object(id).is_some_and(|o| o.card.is_token) => {}
        Zone::Library(p) => {
            let lib = &mut s.player_mut(p).library;
            if library_bottom {
                lib.push(id)
            } else {
                lib.insert(0, id)
            }
        }
        Zone::Hand(p) => s.player_mut(p).hand.push(id),
        Zone::Graveyard(p) => s.player_mut(p).graveyard.push(id),
        Zone::Battlefield => s.battlefield.push(id),
        Zone::Exile => s.exile.push(id),
        Zone::Command => s.command.push(id),
        Zone::Stack | Zone::PhasedOut | Zone::Outside(_) => {}
    }
}

/// Forget combat relationships and continuous effects tied to an object that
/// left the battlefield.
/// Rules 301.5 / 303.4 / 603.10a: the Auras and Equipment attached to the
/// permanent `id` as it leaves the battlefield, as they are then: those
/// still on the battlefield (they stay attached to it until state-based
/// actions, 704.5m-n) and those that left with it in the same event
/// (already moved by the instruction moving them all, judged as they last
/// existed: their zone changes are in the current group, 603.2c); each with
/// the id it had on the battlefield.
fn attachments_as_it_left(s: &GameState, id: ObjectId) -> Vec<(ObjectId, crate::event::LastKnown)> {
    let _layers = s.layer_session();
    let mut out: Vec<(ObjectId, crate::event::LastKnown)> = s
        .permanents()
        .filter(|a| a.attached_to == Some(id))
        .filter_map(|a| {
            let was = crate::event::LastKnown::new(
                s.characteristics_arc(a.id)?,
                a.controller,
                a.card.is_token,
            );
            Some((a.id, was.owned_by(a.owner)))
        })
        .collect();
    // Rule 603.2c: the permanents moved together with this one so far.
    let left_together: std::collections::BTreeSet<ObjectId> = crate::engine::history::this_group(s)
        .iter()
        .filter_map(|e| match e {
            GameEvent::ZoneChange {
                object,
                from: Zone::Battlefield,
                ..
            } => Some(*object),
            _ => None,
        })
        .collect();
    for (key, was) in left_together
        .iter()
        .filter_map(|key| Some((key, s.last_known.get(key)?)))
    {
        if *key != was.id && was.attached_to == Some(id) {
            let last =
                crate::event::LastKnown::new(was.card.clone(), was.controller, was.card.is_token);
            out.push((was.id, last.owned_by(was.owner)));
        }
    }
    out
}

fn leave_battlefield_cleanup(s: &mut GameState, id: ObjectId) {
    // Rules 506.4 / 510.1d: a creature blocking the one that left stays a
    // blocking creature (blocking no creature, so it deals no combat
    // damage); the departed attacker's id stays in its `blocking`, so
    // "each creature blocking it" still finds it by the attacker as it last
    // existed (608.2h). Readers of whom it blocks look the attacker up.
    // Rules 704.5m-n will deal with the now-unattached Aura or Equipment;
    // `attached_to` is left pointing at the old object so "enchanted
    // creature" look-backs (603.10a) still work until then.
    // Rules 611.2a / 611.3a: effects lasting while it's attached end when
    // it leaves, "you control enchanted permanent" (613.1b) among them.
    // Rule 701.3d: what was attached to it has become unattached too: a
    // bestowed Aura is a creature from now on (702.103f), as is a reconfigured
    // Equipment (702.151b).
    let loose: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.attached_to == Some(id))
        .map(|o| o.id)
        .collect();
    for what in &loose {
        crate::mechanics::bestow::cease(s, *what);
    }
    end_effects(
        s,
        |d| matches!(d, Duration::WhileAttached(what) if *what == id || loose.contains(what)),
    );
    // Rule 611.2b: "for as long as" durations tied to it end.
    end_lapsed_durations(s);
    control::settle(s);
    s.take_spell_entry(id);
}
