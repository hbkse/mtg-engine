//! Moving objects between zones (rule 400).

use crate::ability::{
    Ability, CausedAction, CopyCountersIf, EnterChoiceKind, Instead, Keyword, ProposedEvent,
    StaticAbility,
};
use crate::action::GameAction;
use crate::card::{CardDefinition, CardType};
use crate::effect::PlayUntil;
use crate::engine::ask::{Shown, ask, decide, stopped, yes_or_no};
use crate::engine::asker::Asker;
use crate::engine::replacement::{self, Applicable, EffectId};
use crate::engine::resolve::condition_holds;
use crate::engine::{control, triggers};
use crate::error::InvalidAction;
use crate::event::GameEvent;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::object::{CounterKind, GameObject};
use crate::state::{
    AbilityList, ArrivalPlace, ContinuousEffectKind, Decision, Duration, EnteringChoice, GameState,
    Outcome,
};
use crate::target::{ObjectFilter, Target};
use crate::zone::Zone;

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
    if to == Zone::Battlefield && s.cant_enter_battlefield(id) {
        s.log(msg!("log-cant-enter", card = s.name_arg(id)));
        return None;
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
            return create_token_carrying(s, card, controller, Some(id), false, vec![], attach_to);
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
    let mut new_controller = controller.unwrap_or(old.owner);
    // Rules 302.2 / 116.2a: who puts it onto the battlefield: the player it's
    // put there under the control of, unless the instruction was another's.
    let put_by = (to == Zone::Battlefield).then(|| old.put_by.unwrap_or(new_controller));
    if to == Zone::Battlefield && last_known.is_creature() {
        new_controller = entering_controller(s, new_id, new_controller);
    }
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

/// The rest of the replacement effects that sent `id`, now where it went,
/// there instead of to a graveyard.
fn sent_elsewhere(
    s: &mut GameState,
    id: ObjectId,
    counters: Vec<(CounterKind, u32)>,
    exiled_with: ExiledWith,
    follows: ThenFollows,
) {
    // Rule 122.6: the counters it's exiled with.
    if let Some(o) = s.object_mut(id) {
        for (kind, n) in counters {
            *o.counters.entry(kind).or_insert(0) += n;
        }
    }
    // Rule 607.2b: exiled by a replacement effect "with" its source, then
    // the rest of that effect.
    if let Some((src, controller, then)) = exiled_with {
        if let Some(o) = s.object_mut(src) {
            o.exiled_with.push(id);
        }
        if let Some(then) = then {
            let ctx = crate::state::ResolutionContext::new(controller, src);
            crate::engine::resolve::execute(s, &then, &ctx);
        }
    }
    for (then, src, controller) in follows {
        let mut ctx = crate::state::ResolutionContext::new(controller, src);
        ctx.roles = crate::state::Roles::about(Target::Object(id));
        crate::engine::resolve::execute(s, &then, &ctx);
    }
}

/// Rule 731.3e: where a replacement effect that applies to a "card" being
/// put into a graveyard, without including tokens, sends the cards of a
/// merged permanent that's a token.
struct GoesElsewhere {
    to: Zone,
    library_bottom: bool,
    /// The player whose library is shuffled, and the replacement's
    /// controller, who causes it.
    shuffled: Option<(PlayerId, PlayerId)>,
    exiled_with: ExiledWith,
    counters: Vec<(CounterKind, u32)>,
    follows: ThenFollows,
}

impl GoesElsewhere {
    /// Rule 401.4: the place in a library their owner orders them in.
    fn place(&self) -> Option<ArrivalPlace> {
        match (self.to, self.library_bottom, self.shuffled) {
            (Zone::Library(_), true, None) => Some(ArrivalPlace::LibraryBottom),
            (Zone::Library(_), false, None) => Some(ArrivalPlace::LibraryTop),
            _ => None,
        }
    }
}

/// `GoesElsewhere` for the permanent `id` being put into a graveyard; `None`
/// when its cards go with it.
fn cards_go_elsewhere(
    s: &mut GameState,
    id: ObjectId,
    chosen: &[EffectId],
) -> Option<GoesElsewhere> {
    let o = s.object(id)?;
    if !o.card.is_token || !o.any_component(|c| !c.is_token) {
        return None;
    }
    let (owner, affected) = (o.owner, o.controller);
    // Judged as the nontoken permanent it would be with a card on top.
    let mut as_card = s.clone();
    if let Some(o) = as_card.object_mut(id) {
        std::sync::Arc::make_mut(&mut o.card).is_token = false;
    }
    let graveyard = Zone::Graveyard(owner);
    let about_cards = |a: &Applicable<GraveyardReplacement>| {
        let EffectId::Static(src, index) = a.id else {
            return false;
        };
        matches!(s.ability_list(src).get(index), Some(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard { what },
            ..
        })) if what.has(&crate::target::Predicate::Card))
    };
    let applicable: Vec<_> = graveyard_replacements(&as_card, id, graveyard, chosen)
        .into_iter()
        .filter(about_cards)
        .collect();
    if applicable.is_empty() {
        return None;
    }
    let mut dest: GraveyardOutcome = ((graveyard, false, None), None, vec![]);
    let mut follows: ThenFollows = vec![];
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
        |_, dest| match dest.0.0 {
            Zone::Graveyard(_) => applicable.clone(),
            _ => vec![],
        },
        |s, dest, one| apply_graveyard_instead(s, id, owner, dest, &mut follows, one),
    );
    let ((to, library_bottom, shuffled), exiled_with, counters) = dest;
    (to != graveyard).then_some(GoesElsewhere {
        to,
        library_bottom,
        shuffled,
        exiled_with,
        counters,
        follows,
    })
}

/// Rules 608.3d / 731.2b: the mutating creature spell `spell` leaves the
/// stack to become part of the permanent `host`, which isn't entering:
/// effects on the spell go on applying to the permanent (702.140f). Returns
/// the spell as it was.
pub(crate) fn spell_merges(
    s: &mut GameState,
    spell: ObjectId,
    host: ObjectId,
) -> Option<crate::shared::Shared<GameObject>> {
    let characteristics = s.characteristics_arc(spell)?;
    let old = s.objects.remove(&spell)?;
    remove_from_zone_list(s, spell, old.zone);
    crate::visibility::spell_left_stack(s, spell);
    carry_to_permanent(s, spell, host);
    // Rules 113.7a / 608.2h: it's judged by how it last existed.
    let mut snapshot = old.clone();
    snapshot.card = characteristics;
    snapshot.copiable_as_it_left = Some(old.card.clone());
    s.last_known.insert(spell, snapshot);
    // Rules 611.2e / 702.140f: what the permanent "is" as the spell
    // becomes one.
    let (with, others) = std::mem::take(&mut s.entering_with)
        .into_iter()
        .partition(|(o, _)| *o == spell);
    s.entering_with = others;
    apply_entering_with(s, host, with);
    Some(old)
}

/// Rule 611.2e: an effect that says the permanent "is" something as it's put
/// onto the battlefield applies as it enters. Rule 613.7n: its timestamp
/// comes after the permanent's own (so after its own static abilities'
/// effects).
fn apply_entering_with(
    s: &mut GameState,
    permanent: ObjectId,
    with: Vec<(ObjectId, crate::effect::CharacteristicChanges)>,
) {
    for (_, changes) in with {
        let timestamp = s.next_timestamp;
        s.next_timestamp += 1;
        s.continuous_effects.push(crate::state::ContinuousEffect {
            origin: s.resolving_origin(),
            kind: ContinuousEffectKind::Characteristics(changes),
            affected: vec![permanent],
            duration: Duration::Permanent,
            timestamp,
            key: None,
        });
    }
}

/// What becomes of a permanent that doesn't enter after all.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum InsteadOfEntering {
    /// It's put into its owner's graveyard.
    Graveyard,
    /// It's exiled.
    Exile,
    /// Its owner shuffles it into their library, as an effect this player
    /// controls says (`GameEvent::Shuffled::cause`).
    Library(PlayerId),
    /// Rule 303.4g: it remains where it was, unless that's the stack (then
    /// it's put into the graveyard).
    Stays,
}

/// Rule 614.1a: the permanent `id`, waiting to enter (`GameState::
/// entering`), goes elsewhere `instead` (`mechanics::enters_only_if`): it
/// was never on the battlefield, so it goes there from the zone it was in.
/// A token ceases to exist (704.5d). `zone_was`: the zone it was in, as it
/// was then.
pub(crate) fn never_entered(
    s: &mut GameState,
    id: ObjectId,
    zone_was: &[ObjectId],
    instead: InsteadOfEntering,
) {
    let from = s
        .object(id)
        .filter(|o| !o.card.is_token)
        .and_then(|o| o.entered_from);
    let Some(from) = from else {
        remove_object(s, id);
        return;
    };
    remove_from_zone_list(s, id, Zone::Battlefield);
    push_to_zone_list(s, id, from, false);
    if let Some(o) = s.object_mut(id) {
        o.zone = from;
        o.entered_from = None;
        o.put_by = None;
        o.controller = o.owner;
        o.base_controller = None;
        if let Some(own) = o.original_card.take() {
            o.card = own;
        }
    }
    let remains = match instead {
        InsteadOfEntering::Graveyard => matches!(from, Zone::Graveyard(_)),
        InsteadOfEntering::Stays => from != Zone::Stack,
        InsteadOfEntering::Exile | InsteadOfEntering::Library(_) => false,
    };
    if remains {
        never_left(s, id, from, zone_was);
        return;
    }
    let owner = s.object(id).map_or(PlayerId(0), |o| o.owner);
    match instead {
        InsteadOfEntering::Exile => {
            move_object(s, id, Zone::Exile);
        }
        InsteadOfEntering::Library(by) => {
            move_object(s, id, Zone::Library(owner));
            shuffle_library_because(s, owner, Some(by));
        }
        InsteadOfEntering::Graveyard | InsteadOfEntering::Stays => {
            move_object(s, id, Zone::Graveyard(owner));
        }
    }
}

/// Rule 400.7: the card `id`, back in the zone it was being put onto the
/// battlefield from, never changed zones: it's the object it was there,
/// without what it was told to enter with, and where it was among the cards
/// that were there (`was`, in the zone's order; 404.2), whichever of them
/// are left; what was put into a graveyard since is above them.
fn never_left(s: &mut GameState, id: ObjectId, zone: Zone, was: &[ObjectId]) {
    let Some(prev) = s.object(id).and_then(|o| o.former_id()) else {
        return;
    };
    // As it last existed there, or, when it died this turn, apart from how
    // it was on the battlefield (`move_object`).
    let as_it_was = match s.last_known_off_battlefield.remove(&prev) {
        Some(o) => o,
        None => match s.last_known.remove(&prev) {
            Some(o) => o,
            None => return,
        },
    };
    let Some(now) = s.objects.remove(&id) else {
        return;
    };
    remove_from_zone_list(s, id, zone);
    s.objects.insert(prev, as_it_was);
    if let Some(cards) = zone_list_mut(s, zone) {
        let below: Vec<ObjectId> = was.iter().copied().take_while(|c| *c != prev).collect();
        let place = cards
            .iter()
            .rposition(|c| below.contains(c))
            .map_or(0, |i| i + 1);
        cards.insert(place, prev);
    }
    if let Some(o) = s.object_mut(prev) {
        o.card = now.card.clone();
        o.flipped = false;
        o.played_enters_tapped = false;
        o.land_played_by = None;
        o.put_by = None;
        o.put_onto_battlefield_tapped = false;
        o.put_onto_battlefield_enchanting = None;
        o.put_onto_battlefield_with.clear();
        o.put_onto_battlefield_with_if.clear();
        o.enters_attacking = None;
    }
    // Everyone saw which card it is.
    let everyone: Vec<PlayerId> = s.players_in_game().collect();
    crate::visibility::learn(s, prev, &everyone);
}

/// Whether the arriving permanent `id` might not enter after all, once
/// asked (`mechanics::enters_only_if`): it has such an ability, or may
/// enter as a copy of something that does.
fn may_be_turned_away(s: &GameState, id: ObjectId) -> bool {
    crate::mechanics::enters_only_if::has(s, id)
        || s.object(id)
            .is_some_and(|o| o.face_down_as.is_none() && entering_copy(s, o).is_some())
}

/// An object just arrived on the battlefield: rule 614.12a: if an "as this
/// enters, choose ..." ability needs a decision, the entry waits for it
/// (see `complete_entry`); otherwise replacements apply and "enters"
/// triggers fire now.
fn enter_battlefield(s: &mut GameState, id: ObjectId, choose_enchanted: bool) {
    // Rules 614.1c / 616.1c: copy effects first ("they enter as copies of
    // the chosen creature").
    enters_as_copy_of_named(s, id);
    let own = entry_abilities(s, id);
    // A new object (400.7) hasn't paid or declined to pay life yet, nor
    // decided whether to enter as a copy.
    let needs_choice = choose_enchanted
        // Rules 310.9a / 310.12a: a battle's protector, among several.
        || protector_choice(s, id).len() > 1
        // Rules 702.155b / 715.3b: read ahead's chapter.
        || crate::mechanics::read_ahead::chapter_choice(s, id).is_some()
        // Rule 508.4: what it attacks, entering attacking.
        || attack_choice(s, id).is_some()
        // Riot and devour, printed or granted (rule 614.12: as it would
        // exist on the battlefield).
        || own.iter().any(|a| {
            matches!(
                a,
                Ability::Static(
                    StaticAbility::Riot
                        | StaticAbility::Tribute(_)
                        | StaticAbility::Unleash
                        | StaticAbility::Devour { .. }
                        | StaticAbility::AsEntersSacrifice { .. }
                        | StaticAbility::Amplify(_)
                        | StaticAbility::EntersOnlyIf { .. }
                        | StaticAbility::EntersWithCounterChoice { .. }
                )
            )
        })
        // Rule 708.3: a face-down permanent's printed "as this enters"
        // abilities don't apply.
        || s.object(id).is_some_and(|o| {
            o.face_down_as.is_none() && own.iter().any(|a| match a {
                // Rule 708.11: "as this enters or is turned face up".
                Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(_)) => true,
                Ability::Static(StaticAbility::AsEntersChoose { kind, .. }) => {
                    enter_choice_unmade(s, o, *kind, None)
                }
                Ability::Static(StaticAbility::AsEntersChooseSharedCardType { .. }) => {
                    enter_choice_unmade(s, o, EnterChoiceKind::CardType, None)
                }
                Ability::Static(StaticAbility::EntersAsCopy { .. }) => true,
                Ability::Static(StaticAbility::Conditional { ability, .. })
                    if matches!(**ability, StaticAbility::EntersAsCopy { .. }) =>
                {
                    entering_copy(s, o).is_some()
                }
                Ability::Static(StaticAbility::AsEntersBecomes { .. }) => true,
                Ability::Static(StaticAbility::AsEntersPayLife { .. }) => {
                    o.life_paid_on_entry.is_none()
                }
                Ability::Static(StaticAbility::AsEntersExile { .. }) => true,
                Ability::Static(StaticAbility::AsEntersChooseObject { .. }) => true,
                Ability::Static(
                    StaticAbility::BeholdOrEntersTapped { .. }
                    | StaticAbility::MayEnterTapped { .. },
                ) => true,
                _ => false,
            })
        });
    if needs_choice {
        s.entering.push(EnteringChoice {
            object: id,
            looked_at: None,
            life_paid: None,
            copy_decided: false,
            choose_enchanted,
            exile_decided: false,
            object_chosen: false,
            beheld: None,
            tapped_decided: false,
            devoured: None,
            devouring: vec![],
            amplified: vec![],
            may_enter: false,
            held_event: None,
            zone_was: vec![],
            riots: vec![],
            tributes: vec![],
            unleashes: vec![],
            chosen_counters: vec![],
            no_choice: vec![],
            entered_with: vec![],
            attack_target: None,
            turning_face_up: None,
            becomes_chosen: false,
        });
        // Rule 603.6a: it entered with the rest of the batch, though its
        // entry completes once its choices are made.
        if let Some(batch) = &mut s.simultaneous_entries {
            batch.push(id);
        }
        return;
    }
    complete_entry(s, id);
}

/// Rule 614.12a: whether `obj` still has to make an "as this enters,
/// choose ..." choice of this kind. `life_paid` is the entering record's
/// answer to "pay life or enter tapped", if any.
fn enter_choice_unmade(
    s: &GameState,
    obj: &GameObject,
    kind: EnterChoiceKind,
    life_paid: Option<bool>,
) -> bool {
    match kind {
        EnterChoiceKind::CreatureType
        | EnterChoiceKind::BasicLandType
        | EnterChoiceKind::LandType
        | EnterChoiceKind::PlaneswalkerType => obj.chosen_creature_type.is_none(),
        EnterChoiceKind::CardType => obj.chosen_card_type.is_none(),
        EnterChoiceKind::Color => obj.chosen_color.is_none(),
        EnterChoiceKind::SecondColor => obj.second_chosen_color.is_none(),
        EnterChoiceKind::SecondBasicLandType => obj.second_chosen_type.is_none(),
        EnterChoiceKind::CardName
        | EnterChoiceKind::NonlandCardName
        | EnterChoiceKind::LandCardName
        | EnterChoiceKind::CreatureCardName
        | EnterChoiceKind::ArtifactCardName
        | EnterChoiceKind::NonbasicLandCardName
        | EnterChoiceKind::NotBasicLandCardName
        | EnterChoiceKind::NonartifactNonlandCardName
        | EnterChoiceKind::NoncreatureNonlandCardName => obj.chosen_name.is_none(),
        EnterChoiceKind::SecondCardName => obj.second_chosen_name.is_none(),
        EnterChoiceKind::AnchorWord => obj.chosen_anchor.is_none(),
        EnterChoiceKind::WordOfEachPlayer => next_to_choose_a_word(s, obj).is_some(),
        EnterChoiceKind::PayLifeOrEnterTapped(_) => life_paid.is_none(),
        EnterChoiceKind::PayAnyLife | EnterChoiceKind::PayLifeUpTo { .. } => {
            obj.life_paid_on_entry.is_none()
        }
        EnterChoiceKind::OddOrEven => obj.chosen_parity.is_none(),
        EnterChoiceKind::Direction => obj.chosen_direction.is_none(),
        EnterChoiceKind::Player | EnterChoiceKind::Opponent | EnterChoiceKind::SecretOpponent => {
            obj.chosen_player.is_none()
        }
        EnterChoiceKind::Number { .. } => obj.chosen_number.is_none(),
        // Made once the option is applied (the ability is then used up).
        EnterChoiceKind::Becomes { .. } => true,
        // Asked from `BeholdOrEntersTapped` and `Riot`, never through
        // `AsEntersChoose`.
        EnterChoiceKind::BeholdOrEnterTapped
        | EnterChoiceKind::MayEnterTapped
        | EnterChoiceKind::Riot
        | EnterChoiceKind::Tribute(_)
        | EnterChoiceKind::Unleash
        | EnterChoiceKind::Counter
        | EnterChoiceKind::AttackTarget => false,
    }
}

/// Rule 101.4: who's next, in APNAP order, to choose a word for `obj` ("as
/// this enters, each player chooses [word A] or [word B]").
fn next_to_choose_a_word(s: &GameState, obj: &GameObject) -> Option<PlayerId> {
    s.apnap_order()
        .into_iter()
        .find(|p| !obj.words_chosen.iter().any(|(who, _)| who == p))
}

/// The second half of entering the battlefield: replacement effects
/// (614.1c), then "enters" triggers (603.6a).
pub(crate) fn complete_entry(s: &mut GameState, id: ObjectId) {
    complete_entry_with(s, id, vec![], None, &[]);
}

/// Rules 614.12 / 614.12a: runs `f`, something done as `id` enters (before
/// it's on the battlefield), as things are then: neither `id` nor the
/// permanents entering with it (`entered_with`, or the open batch of
/// simultaneous entries) are on the battlefield yet. `id` itself can still
/// be read and changed.
fn before_it_enters(
    s: &mut GameState,
    id: ObjectId,
    entered_with: &[ObjectId],
    f: impl FnOnce(&mut GameState),
) {
    let mut mates = s.simultaneous_entries.clone().unwrap_or_default();
    mates.extend(entered_with);
    mates.retain(|m| *m != id && s.battlefield.contains(m));
    let held: Vec<_> = mates
        .iter()
        .filter_map(|m| Some((*m, s.objects.remove(m)?)))
        .collect();
    mates.push(id);
    without_on_battlefield(s, &mates, f);
    s.objects.extend(held);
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

/// A counter a permanent enters with because of an "as this enters"
/// choice: its kind, how many, and who puts them (`None`: its controller).
type EnteringCounters = Vec<(CounterKind, u32, Option<PlayerId>)>;

/// `complete_entry` for a permanent whose "as this enters" choices have it
/// enter with these counters (riot, devour), which replacement effects on
/// counters then modify too (614.16). `entered_with`: what entered at the
/// same time, when it waited for its choices (`EnteringChoice`).
fn complete_entry_with(
    s: &mut GameState,
    id: ObjectId,
    counters: EnteringCounters,
    attack_target: Option<crate::object::AttackTarget>,
    entered_with: &[ObjectId],
) {
    if s.object(id).is_none() {
        return;
    }
    // Rules 310.9a / 310.12a: a battle with only one player who can be its
    // protector (an opponent, in a two-player game) gets that one.
    if let [only] = protector_choice(s, id)[..] {
        record_protector(s, id, only);
    }
    let mut mates = s.simultaneous_entries.clone().unwrap_or_default();
    mates.extend(entered_with);
    let own = characteristics_entering_with(s, id, &mates)
        .map(AbilityList::of)
        .unwrap_or_default();
    // Rules 614.1c / 110.2: "this permanent enters under the control of
    // [the chosen player]".
    let under = s.object(id).and_then(|o| {
        (o.face_down_as.is_none()
            && own.iter().any(|a| {
                matches!(
                    a,
                    Ability::Static(StaticAbility::EntersUnderChosenPlayersControl)
                )
            }))
        .then_some(o.chosen_player)
        .flatten()
    });
    if let Some(p) = under
        && let Some(o) = s.object_mut(id)
    {
        o.controller = p;
    }
    // Rule 614.1c: "as this enters, [effect]", from its own abilities
    // (614.12; 708.3: not a face-down permanent's).
    let actions: Vec<crate::effect::Effect> = s
        .object(id)
        .filter(|o| o.face_down_as.is_none())
        .map(|_| {
            own.iter()
                .filter_map(|a| match a {
                    Ability::Static(StaticAbility::AsEntersEffect { effect }) => {
                        Some((**effect).clone())
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    for effect in actions {
        let ctx = entering_context(s, id);
        before_it_enters(s, id, entered_with, |s| {
            crate::engine::resolve::execute(s, &effect, &ctx);
        });
    }
    if entered_with.is_empty() || s.simultaneous_entries.is_some() {
        apply_enters_replacements(s, id, counters, attack_target);
    } else {
        // Rule 614.12: what modifies how it enters is judged without the
        // permanents it entered with (`enters_modifiers`).
        s.simultaneous_entries = Some(entered_with.to_vec());
        apply_enters_replacements(s, id, counters, attack_target);
        s.simultaneous_entries = None;
    }
    if let Some(batch) = &mut s.simultaneous_entries {
        if !batch.contains(&id) {
            batch.push(id);
        }
        return;
    }
    enter_then_follow(s, &[id], &[id]);
}

/// Fires `entered` for each of `complete`, some or all of the permanents
/// `batch` that enter at the same time, and follows the "instead [it
/// enters], then [effect]" replacements that apply to them (rule 614.1a,
/// `Instead::EventThenEffect`), judged as things were just before (614.12).
fn enter_then_follow(s: &mut GameState, complete: &[ObjectId], batch: &[ObjectId]) {
    let mut follow: Vec<(crate::effect::Effect, crate::state::ResolutionContext)> = vec![];
    without_on_battlefield(s, batch, |s| {
        for (src, _, st) in
            replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Enters { .. }))
        {
            let StaticAbility::Replace {
                event: ProposedEvent::Enters { what },
                instead: Instead::EventThenEffect(effect),
            } = st
            else {
                continue;
            };
            let by = Asker::new(src.controller, Some(src.id));
            for id in complete {
                if !crate::engine::targets::object_matches(s, &what, *id, by) {
                    continue;
                }
                let mut ctx = crate::state::ResolutionContext::new(src.controller, src.id);
                ctx.that_player = s.object(*id).and_then(|o| o.put_by);
                ctx.roles = crate::state::Roles::about(Target::Object(*id));
                follow.push(((*effect).clone(), ctx));
            }
        }
    });
    for id in complete {
        entered(s, *id);
    }
    for (effect, ctx) in follow {
        crate::engine::resolve::execute_after_event(s, &effect, &ctx);
        if stopped(s) {
            return;
        }
    }
}

/// Rules 603.6a / 614.12a: ends a batch of permanents entering the
/// battlefield simultaneously (`GameState::simultaneous_entries`): each one
/// still waiting on an "as this enters" choice learns which entered with
/// it (they weren't on the battlefield as it entered, so they aren't its
/// choices), and the others' entry completes, each seeing the rest enter.
pub(crate) fn finish_simultaneous_entries(s: &mut GameState) {
    let batch = s.simultaneous_entries.take().unwrap_or_default();
    let mut waiting = vec![];
    for e in s.entering.iter_mut() {
        if batch.contains(&e.object) {
            e.entered_with = batch.iter().copied().filter(|o| *o != e.object).collect();
            waiting.push(e.object);
        }
    }
    let complete: Vec<ObjectId> = batch
        .iter()
        .copied()
        .filter(|id| !waiting.contains(id))
        .collect();
    enter_then_follow(s, &complete, &batch);
}

/// What follows from having `id` enter tapped, when it's entering with "you
/// may have this enter tapped" (rules 614.1c, 614.12).
fn may_enter_tapped(s: &GameState, id: ObjectId) -> Option<crate::effect::Effect> {
    entry_abilities(s, id).iter().find_map(|a| match a {
        Ability::Static(StaticAbility::MayEnterTapped { then }) => Some((**then).clone()),
        _ => None,
    })
}

/// Rules 614.1c / 614.12: the context an "as this enters" effect of `id`
/// (a replacement effect of the permanent) runs in: its controller, and
/// what the spell it was cast as had: the kicker costs paid (702.33d,
/// 400.7d) and the X chosen (107.3m).
/// Rules 614.1c / 707.5: the "you may have this enter as a copy of [of]"
/// replacement `obj` has as it enters: printed, or under a condition judged
/// now ("Raid — If you attacked this turn, you may have this creature
/// enter as a copy ...", 614.12).
fn entering_copy(
    s: &GameState,
    obj: &crate::object::GameObject,
) -> Option<(
    crate::target::ObjectFilter,
    crate::ability::CopyExceptions,
    Option<crate::effect::Effect>,
)> {
    copy_choice(s, obj, false)
}

/// The "enter as a copy" replacement of `obj` (rules 614.1c, 707.5), or,
/// with `turning_face_up`, only one that also applies as it's turned face
/// up (708.11, `StaticAbility::AlsoAsTurnedFaceUp`).
fn copy_choice(
    s: &GameState,
    obj: &crate::object::GameObject,
    turning_face_up: bool,
) -> Option<(
    crate::target::ObjectFilter,
    crate::ability::CopyExceptions,
    Option<crate::effect::Effect>,
)> {
    // Rule 708.11: what it will be face up; 614.12: what it would be on the
    // battlefield.
    let own = if turning_face_up {
        AbilityList::of(obj.card.clone())
    } else {
        entry_abilities(s, obj.id)
    };
    own.iter().find_map(|a| {
        let st = match a {
            Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(inner)) => &**inner,
            _ if turning_face_up => return None,
            Ability::Static(StaticAbility::Conditional { condition, ability })
                if condition_holds(
                    s,
                    condition,
                    obj.controller,
                    Some(obj.id),
                    obj.kickers_paid() > 0,
                ) =>
            {
                &**ability
            }
            Ability::Static(st) => st,
            _ => return None,
        };
        match st {
            StaticAbility::EntersAsCopy { of, except, then } => {
                Some((of.clone(), except.clone(), then.as_deref().cloned()))
            }
            _ => None,
        }
    })
}

fn entering_context(s: &GameState, id: ObjectId) -> crate::state::ResolutionContext {
    let obj = s.object(id);
    let controller = obj.map_or(PlayerId(0), |o| o.controller);
    let mut ctx = crate::state::ResolutionContext::new(controller, id);
    ctx.kicked = obj.map_or(0, |o| o.kickers_paid());
    ctx.x = obj.map_or(0, |o| o.x);
    ctx
}

/// Rule 603.6a: `id`'s entry is complete: fires `GameEvent::Entered`,
/// saying where from and whether it entered face down (708.3).
pub(crate) fn entered(s: &mut GameState, id: ObjectId) {
    next_time_entering_used_up(s, id);
    let (from, put_by, face_down, controller) =
        s.object(id).map_or((None, None, false, None), |o| {
            (o.entered_from, o.put_by, o.face_down, Some(o.controller))
        });
    // Rule 603.10: as it entered, for looking back later in the turn.
    let as_entered = s.object(id).and_then(|o| {
        Some(std::sync::Arc::new(
            crate::event::LastKnown::new(s.characteristics_arc(id)?, o.controller, o.card.is_token)
                .owned_by(o.owner),
        ))
    });
    triggers::fire(
        s,
        GameEvent::Entered {
            object: id,
            from,
            put_by,
            face_down,
            controller,
            as_entered,
        },
    );
    // Rule 709.5h: a door unlocked as it entered.
    crate::mechanics::room::entered(s, id);
}

/// How a permanent is entering the battlefield, as replacement effects
/// modify it (rule 614.1c-d).
#[derive(Clone)]
struct Entering {
    tapped: bool,
    counters: Vec<(CounterKind, u32)>,
    /// Who puts each entry of `counters` on it (rule 122.6a: its
    /// controller, unless another player does: tribute's opponent,
    /// 702.104a); `None`, the controller. Kept beside `counters`, entry for
    /// entry.
    put_by: Vec<Option<PlayerId>>,
    /// Rule 723.3a: "enters prepared".
    prepared: bool,
    /// Rule 508.4: "enters tapped and attacking".
    attacking: bool,
    /// Rule 614.1c: "enters as [characteristics]".
    becomes: Vec<crate::effect::CharacteristicChanges>,
}

impl Entering {
    /// How many counters of each kind it enters with, whatever the order
    /// they were added in.
    fn counter_totals(&self) -> std::collections::BTreeMap<&CounterKind, u32> {
        let mut totals = std::collections::BTreeMap::new();
        for (kind, n) in &self.counters {
            *totals.entry(kind).or_insert(0) += n;
        }
        totals.retain(|_, n| *n > 0);
        totals
    }
}

/// Two ways of entering are the same outcome when they have the same
/// status and counters (rule 616.1e: whether an order matters).
impl PartialEq for Entering {
    fn eq(&self, other: &Self) -> bool {
        self.tapped == other.tapped
            && self.prepared == other.prepared
            && self.attacking == other.attacking
            && self.becomes == other.becomes
            && self.counter_totals() == other.counter_totals()
    }
}

/// A replacement effect that modifies how a permanent enters.
#[allow(clippy::large_enum_variant)]
enum EnterModifier {
    /// "[Objects] enter tapped" (614.1d).
    Tapped,
    /// "[Objects] enter untapped" (614.1c).
    Untapped,
    /// "Enters with N [kind] counters" (614.1c), including a
    /// planeswalker's loyalty (306.5b), one effect's of several kinds too.
    Counters(Vec<(CounterKind, u32)>),
    /// "Twice that many of those counters instead" / "that many plus N"
    /// (614.1a, 614.16), for counters of a kind (or any kind).
    ModifyCounters(Option<CounterKind>, Instead),
    /// "Enters prepared" (723.3a).
    Prepared,
    /// "Enters tapped and attacking" (508.4, 614.1c).
    TappedAndAttacking,
    /// "Enters as [characteristics]" (614.1c).
    Becomes(crate::effect::CharacteristicChanges),
}

/// Rules 614.1c-d and 614.12: "enters tapped" / "enters with counters"
/// replacement effects, from the permanent's own static abilities (rule
/// 113.6h: they function as it enters) and from
/// other permanents' ("[filter] enter tapped", "each other Angel enters with
/// an additional counter"), applied as it enters, before "enters" triggers,
/// in the order of rule 616.1. Which apply is checked against the permanent
/// as it exists on the battlefield (614.12).
fn apply_enters_replacements(
    s: &mut GameState,
    id: ObjectId,
    counters: EnteringCounters,
    attack_target: Option<crate::object::AttackTarget>,
) {
    let Some(controller) = s.object(id).map(|o| o.controller) else {
        return;
    };
    // Rule 110.5b: untapped unless the instruction (or an "as this
    // enters" choice already made, 614.12) says tapped; replacement
    // effects modify that (614.1c).
    let tapped = s
        .object(id)
        .is_some_and(|o| o.tapped || o.put_onto_battlefield_tapped);
    // Rule 122.6a: the counters the instruction gives it as it enters.
    let given = s
        .object_mut(id)
        .map(|o| std::mem::take(&mut o.put_onto_battlefield_with))
        .unwrap_or_default();
    // Rules 614.1c / 614.12: "if a [filter] enters this way": judged on
    // the permanent as it exists on the battlefield.
    let given_if = s
        .object_mut(id)
        .map(|o| std::mem::take(&mut o.put_onto_battlefield_with_if))
        .unwrap_or_default();
    let given_if: Vec<(CounterKind, u32)> = given_if
        .into_iter()
        .filter(|(filter, _, _)| {
            crate::engine::targets::object_matches(s, filter, id, Asker::new(controller, None))
        })
        .map(|(_, counter, n)| (counter, n))
        .collect();
    // Rules 614.1c / 122.6: "that creature enters with that many
    // additional +1/+1 counters" for mana paid as it was cast.
    let paid = crate::engine::casting::counters_for_mana_paid(s, id);
    let given: Vec<(CounterKind, u32)> = given.into_iter().chain(given_if).chain(paid).collect();
    let put_by: Vec<Option<PlayerId>> = std::iter::repeat_n(None, given.len())
        .chain(counters.iter().map(|(_, _, by)| *by))
        .collect();
    let counters: Vec<(CounterKind, u32)> = given
        .into_iter()
        .chain(counters.into_iter().map(|(kind, n, _)| (kind, n)))
        .collect();
    let mut entering = Entering {
        tapped,
        counters,
        put_by,
        prepared: false,
        attacking: false,
        becomes: vec![],
    };
    replacement::apply_all(
        s,
        &mut entering,
        controller,
        Target::Object(id),
        |s, _| msg!("replacement-event-enters", card = s.name_arg(id)),
        |s, entering| enters_modifiers(s, id, entering),
        |_, entering, modifier| match modifier {
            EnterModifier::Tapped => entering.tapped = true,
            EnterModifier::Untapped => entering.tapped = false,
            EnterModifier::Counters(counters) => {
                for counter in counters {
                    entering.counters.push(counter);
                    entering.put_by.push(None);
                }
            }
            EnterModifier::ModifyCounters(kind, instead) => {
                for (counter, n) in &mut entering.counters {
                    if kind.as_ref().is_none_or(|k| k == counter) {
                        *n = crate::engine::resolve::modified_counter_count(*n, &instead);
                    }
                }
            }
            EnterModifier::Prepared => entering.prepared = true,
            EnterModifier::TappedAndAttacking => {
                entering.tapped = true;
                entering.attacking = true;
            }
            EnterModifier::Becomes(changes) => entering.becomes.push(changes),
        },
    );
    // Rules 614.1c / 611.2e: what it enters as, from the moment it enters,
    // for as long as it stays on the battlefield (400.7).
    for changes in std::mem::take(&mut entering.becomes) {
        let timestamp = s.next_timestamp;
        s.next_timestamp += 1;
        s.continuous_effects.push(crate::state::ContinuousEffect {
            origin: None,
            kind: ContinuousEffectKind::Characteristics(changes),
            affected: vec![id],
            duration: Duration::Permanent,
            timestamp,
            key: None,
        });
    }
    // Rules 723.3a / 723.3c: it enters with the prepared designation, its
    // prepare spell's copy created in exile.
    if entering.prepared {
        crate::mechanics::prepare::become_prepared(s, id);
    }
    if let Some(o) = s.object_mut(id) {
        o.tapped = entering.tapped;
        o.put_onto_battlefield_tapped = false;
    }
    // Rules 508.4 / 508.4e: entering attacking by a replacement effect: what
    // it attacks is what another effect putting it there attacking
    // specifies, else its controller's choice as it entered (the only
    // option, when there's one).
    if entering.attacking
        && s.entering_attacking.is_none()
        && s.object(id).is_some_and(|o| o.enters_attacking.is_none())
    {
        let target = attack_target.or_else(|| {
            let controller = s.object(id)?.controller;
            crate::engine::resolve::attack_options(s, controller)
                .first()
                .copied()
        });
        if let Some(target) = target
            && let Some(o) = s.object_mut(id)
        {
            o.enters_attacking = Some(target);
        }
    }
    enter_attacking(s, id);
    // Rule 113.6i: "can't have counters put on it" works as it enters.
    let put: Vec<((CounterKind, u32), Option<PlayerId>)> = entering
        .counters
        .into_iter()
        .zip(entering.put_by)
        .filter(|((counter, _), _)| !s.cant_have_counters(id, counter))
        .collect();
    for ((counter, n), put_by) in put {
        let total = s
            .object_mut(id)
            .unwrap()
            .counters
            .entry(counter.clone())
            .or_insert(0);
        *total += n;
        let total = *total;
        // Rule 122.6: "enters with" counters count as being put on it;
        // 122.6a: by its controller, unless another player puts them
        // (702.104a: tribute's opponent).
        let controller = s.object(id).unwrap().controller;
        triggers::fire(
            s,
            GameEvent::CountersPut {
                object: id,
                counter,
                count: n,
                by: put_by.unwrap_or(controller),
                total,
                controller: Some(controller),
            },
        );
    }
}

/// Rules 506.3a / 508.4: a permanent put onto the battlefield attacking
/// enters attacking, as part of the event that puts it there (603.6a:
/// "whenever a creature enters attacking" sees it): a sneak spell
/// (702.190b) or ninjutsu (702.49c) enters tapped and attacking the same
/// player or planeswalker as the creature it replaced; a permanent an
/// instruction puts onto the battlefield attacking (`entering_attacking`)
/// attacks what the effect says, or what its controller chooses (508.4:
/// as it enters; with more than one choice, it enters attacking the first
/// and the choice is asked right after the instruction). It is attacking
/// only if it's a creature (506.3a), not a battle (506.3f), there's a
/// combat, its controller is the attacking player (506.3b) and what it
/// would attack is still there (508.4a); it was never declared as an
/// attacker (508.4: "attacks" abilities don't trigger). Rule 508.4d: in
/// the declare blockers step or later it's unblocked.
fn enter_attacking(s: &mut GameState, id: ObjectId) {
    let (target, tap) = match s.object_mut(id).and_then(|o| o.enters_attacking.take()) {
        Some(target) => (target, true),
        None => {
            let Some(entering) = &s.entering_attacking else {
                return;
            };
            let (specified, of) = (entering.target, entering.of);
            let Some(controller) = s.object(id).map(|o| o.controller) else {
                return;
            };
            match specified {
                Some(target) => (target, false),
                None => {
                    let options = crate::engine::resolve::attack_options_of(s, controller, of);
                    let Some(first) = options.first().copied() else {
                        return;
                    };
                    if options.len() > 1
                        && can_be_attacking(s, id)
                        && let Some(e) = &mut s.entering_attacking
                    {
                        e.to_choose.push(id);
                    }
                    (first, false)
                }
            }
        }
    };
    if tap {
        s.object_mut(id).unwrap().tapped = true;
    }
    if attack_target_still_there(s, id, target) && can_be_attacking(s, id) {
        if let Some(o) = s.object_mut(id) {
            o.attacking = Some(target);
            o.blocked = false;
        }
        s.turn.had_attackers = true;
        s.log(msg!("log-enters-attacking", card = s.name_arg(id)));
    }
}

/// Rules 506.3a-b / 506.3f: whether the permanent `id` can be an attacking
/// creature now: a creature, not a battle, controlled by the attacking
/// player during combat.
fn can_be_attacking(s: &GameState, id: ObjectId) -> bool {
    use crate::turn::Step;
    let in_combat = crate::lookups::step_now(s, |now| {
        matches!(
            now,
            Step::DeclareAttackers
                | Step::DeclareBlockers
                | Step::FirstStrikeCombatDamage
                | Step::CombatDamage
                | Step::EndOfCombat
        )
    });
    let battle = s
        .characteristics_arc(id)
        .is_some_and(|c| c.has_type(crate::card::CardType::Battle));
    in_combat
        && s.is_creature(id)
        && !battle
        && s.object(id)
            .is_some_and(|o| o.controller == s.turn.active_player)
}

/// Rule 508.4: the things `id` could attack, when it's about to enter
/// attacking by a replacement effect (`EnterModifier::TappedAndAttacking`)
/// with more than one to choose from and no other effect specifying it
/// (508.4e): its controller chooses as it enters.
pub(crate) fn attack_choice(
    s: &GameState,
    id: ObjectId,
) -> Option<Vec<crate::object::AttackTarget>> {
    let o = s.object(id)?;
    if o.enters_attacking.is_some() || s.entering_attacking.is_some() || !can_be_attacking(s, id) {
        return None;
    }
    let options = crate::engine::resolve::attack_options(s, o.controller);
    if options.len() < 2 {
        return None;
    }
    let entering = Entering {
        tapped: o.tapped,
        counters: vec![],
        put_by: vec![],
        prepared: false,
        attacking: false,
        becomes: vec![],
    };
    enters_modifiers(s, id, &entering)
        .iter()
        .any(|m| matches!(m.kind, EnterModifier::TappedAndAttacking))
        .then_some(options)
}

/// Rules 508.4a-b: whether `id` could enter attacking `target`: that player
/// is still in the game, or that planeswalker still on the battlefield and
/// controlled by another player.
pub(crate) fn attack_target_still_there(
    s: &GameState,
    id: ObjectId,
    target: crate::object::AttackTarget,
) -> bool {
    match target {
        crate::object::AttackTarget::Player(p) => s.player(p).in_game(),
        crate::object::AttackTarget::Planeswalker(pw) => s.object(pw).is_some_and(|o| {
            o.is_on_battlefield() && s.object(id).is_some_and(|me| me.controller != o.controller)
        }),
        // Rule 508.4a: a battle still protected by a defending player.
        crate::object::AttackTarget::Battle(b) => s
            .object(id)
            .is_some_and(|me| crate::mechanics::battle::attackable_by(s, b, me.controller)),
        crate::object::AttackTarget::Nothing { .. } => false,
    }
}

/// Rule 614.12: the game as it was immediately before `id` entered the
/// battlefield from a graveyard, exile, a library or a hand: its card back
/// in that zone and not yet on the battlefield, for a number an "enters
/// with" replacement counts. `None` when it came from elsewhere (a resolving
/// spell).
fn before_entering(s: &GameState, id: ObjectId) -> Option<GameState> {
    let obj = s.object(id)?;
    let prev = obj.former_id()?;
    let from = obj.entered_from?;
    if !matches!(
        from,
        Zone::Graveyard(_) | Zone::Exile | Zone::Library(_) | Zone::Hand(_)
    ) || s.objects.contains_key(&prev)
    {
        return None;
    }
    // As it last existed there (a card that was on the battlefield earlier
    // this turn is kept apart). How a card was in a hand or library isn't
    // kept: it's the card alone, its owner's.
    let was = [
        s.last_known_off_battlefield.get(&prev),
        s.last_known.get(&prev),
    ]
    .into_iter()
    .flatten()
    .find(|was| was.zone == from)
    .cloned();
    let mut before = s.clone();
    remove_from_zone_list(&mut before, id, Zone::Battlefield);
    match was {
        Some(was) => {
            before.objects.insert(prev, was);
        }
        None => {
            // The card itself, if it's entering as a copy.
            let card = obj.original_card.as_ref().unwrap_or(&obj.card);
            before.insert_object(prev, card.clone(), obj.owner, from);
        }
    }
    push_to_zone_list(&mut before, prev, from, true);
    Some(before)
}

/// The replacement effects that would modify how `id` enters.
fn enters_modifiers(
    s: &GameState,
    id: ObjectId,
    entering: &Entering,
) -> Vec<Applicable<EnterModifier>> {
    let Some(obj) = s.object(id) else {
        return vec![];
    };
    // Rule 614.12: which effects apply, and the conditions they have
    // ("enters tapped unless you control a planeswalker"), are judged as
    // things were before the event: permanents entering at the same time,
    // already put onto the battlefield, are neither sources nor counted.
    if let Some(batch) = &s.simultaneous_entries
        && batch.iter().any(|o| *o != id && s.battlefield.contains(o))
    {
        let entering_with_it = |o: &ObjectId| *o != id && batch.contains(o);
        let mut before = s.clone();
        before.battlefield.retain(|o| !entering_with_it(o));
        before.objects.retain(|o, _| !entering_with_it(o));
        before.simultaneous_entries = None;
        return enters_modifiers(&before, id, entering);
    }
    let mut out = vec![];
    // Rule 306.5b: a planeswalker enters with loyalty counters equal to its
    // printed loyalty (306.5a); 306.5c: that is then its loyalty.
    // Rule 708.3: not a face-down permanent (it has no loyalty).
    if let Some(loyalty) = obj.card.loyalty.filter(|_| obj.face_down_as.is_none())
        && loyalty > 0
    {
        out.push(Applicable {
            id: EffectId::Loyalty(id),
            timestamp: obj.timestamp,
            label: msg!("replacement-label-loyalty", card = obj.name_arg()),
            kind: EnterModifier::Counters(vec![(CounterKind::Loyalty, loyalty)]),
            side_effects: false,
        });
    }
    // Rule 614.1c: counters a permanent of its kind intrinsically enters
    // with (a Saga's lore counter, 715.3a), judged by its characteristics
    // as it would exist on the battlefield (614.12).
    if let Some(chars) = s.characteristics_arc(id) {
        for (i, (counter, n)) in crate::mechanics::intrinsic_entering_counters(obj, &chars)
            .into_iter()
            .enumerate()
        {
            out.push(Applicable {
                id: EffectId::IntrinsicCounters(id, i),
                timestamp: obj.timestamp,
                label: msg!(
                    "replacement-label-intrinsic-counters",
                    card = obj.name_arg(),
                    counter = crate::engine::log::counter(&counter)
                ),
                kind: EnterModifier::Counters(vec![(counter, n)]),
                side_effects: false,
            });
        }
        // Rules 614.1c / 113.6h: its own keywords that change how many
        // counters it enters with (compleated, 702.150a), once it would
        // enter with them (616.2).
        for (index, counter, instead) in
            crate::mechanics::own_entering_counter_modifications(obj, &chars, &entering.counters)
        {
            out.push(Applicable::of_static(
                obj,
                index,
                EnterModifier::ModifyCounters(Some(counter), instead),
            ));
        }
    }
    // Rules 614.1c / 400.7i: the effect that let this land be played says
    // it enters tapped.
    if obj.played_enters_tapped {
        out.push(Applicable {
            id: EffectId::PlayedTapped(id),
            timestamp: obj.timestamp,
            label: msg!("replacement-label-played-enters-tapped"),
            kind: EnterModifier::Tapped,
            side_effects: false,
        });
    }
    // Rule 614.12: only the replacement effects of permanents already on
    // the battlefield (and the entering permanent's own) apply, not those
    // of permanents entering at the same time (left out of `s` above).
    for (src, index, st) in replacement::static_effects(s, None) {
        // Rule 614.12: the entering permanent's own abilities modify how it
        // enters only when they affect only it ("this permanent enters
        // tapped"), not a general subset of permanents that includes it
        // ("permanents enter tapped").
        if src.id == id {
            let general = match &st {
                StaticAbility::EntersTapped { filter }
                | StaticAbility::EntersUntapped { filter }
                | StaticAbility::EntersPrepared { filter }
                | StaticAbility::EntersTappedAndAttacking { filter }
                | StaticAbility::EntersWithCounters { filter, .. }
                | StaticAbility::EntersWithEachKindOfCounter { filter }
                | StaticAbility::EntersAs { filter, .. } => !filter.is_only_itself(),
                StaticAbility::Replace {
                    event:
                        ProposedEvent::Enters { what: filter }
                        | ProposedEvent::CountersPut { on: filter, .. },
                    ..
                } => !filter.is_only_itself(),
                _ => false,
            };
            if general {
                continue;
            }
        }
        let kind = match st {
            StaticAbility::EntersTapped { filter }
                if crate::engine::targets::object_matches(
                    s,
                    &filter,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                ) =>
            {
                EnterModifier::Tapped
            }
            // Rule 614.1c: "[filter] enter untapped".
            StaticAbility::EntersUntapped { filter }
                if crate::engine::targets::object_matches(
                    s,
                    &filter,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                ) =>
            {
                EnterModifier::Untapped
            }
            // Rules 614.1c / 723.3a: "this creature enters prepared".
            StaticAbility::EntersPrepared { filter }
                if !entering.prepared
                    && crate::engine::targets::object_matches(
                        s,
                        &filter,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    ) =>
            {
                EnterModifier::Prepared
            }
            // Rules 614.1c / 508.4: "[filter] enter tapped and attacking".
            StaticAbility::EntersTappedAndAttacking { filter }
                if !entering.attacking
                    && crate::engine::targets::object_matches(
                        s,
                        &filter,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    ) =>
            {
                EnterModifier::TappedAndAttacking
            }
            // Rule 614.1c: "[filter] enter as [characteristics]".
            StaticAbility::EntersAs { filter, changes }
                if crate::engine::targets::object_matches(
                    s,
                    &filter,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                ) =>
            {
                EnterModifier::Becomes(changes)
            }
            // "Enters with X counters, where X is ..." (614.1c, 608.2h).
            StaticAbility::EntersWithCounters {
                filter,
                counter,
                count,
                condition,
            } if crate::engine::targets::object_matches(
                s,
                &filter,
                id,
                Asker::new(src.controller, Some(src.id)),
            ) && condition.as_ref().is_none_or(|c| {
                condition_holds(s, c, src.controller, Some(src.id), src.kicked)
            }) =>
            {
                // Rule 614.1c: counted for the entering object ("for each
                // mana from a Treasure spent to cast them": `Affected`), as
                // things are immediately before it enters (614.12): a card
                // entering from a graveyard is still among "creature cards
                // in your graveyard".
                let before = before_entering(s, id);
                let n = before
                    .as_ref()
                    .unwrap_or(s)
                    .evaluate_amount_affecting(&count, src.controller, Some(src.id), Some(id))
                    .max(0) as u32;
                if n == 0 {
                    continue;
                }
                EnterModifier::Counters(vec![(counter, n)])
            }
            // Rule 614.1c: "for each kind of counter on this, [filter] enter
            // with a counter of that kind".
            StaticAbility::EntersWithEachKindOfCounter { filter }
                if src.counters.values().any(|n| *n > 0)
                    && crate::engine::targets::object_matches(
                        s,
                        &filter,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    ) =>
            {
                EnterModifier::Counters(
                    src.counters
                        .iter()
                        .filter(|(_, n)| **n > 0)
                        .map(|(kind, _)| (kind.clone(), 1))
                        .collect(),
                )
            }
            // Rule 614.1c: "[it] enters with N additional counters", as a
            // replacement effect a player has (the next time only, or this
            // turn); `next_time_entering_used_up` ends it once they've entered.
            StaticAbility::Replace {
                event: ProposedEvent::Enters { what },
                instead,
            } if crate::engine::targets::object_matches(
                s,
                &what,
                id,
                Asker::new(src.controller, Some(src.id)),
            ) =>
            {
                let Some((counter, count)) = entering_counters_instead(&instead) else {
                    continue;
                };
                let n = s
                    .evaluate_amount(count, src.controller, Some(src.id))
                    .max(0) as u32;
                if n == 0 {
                    continue;
                }
                EnterModifier::Counters(vec![(counter.clone(), n)])
            }
            // Rules 614.16 / 616.2: once another replacement effect has it
            // entering with counters, "if an effect would put one or more
            // counters on [it], it puts twice that many instead" applies.
            // Rule 122.6a: its controller puts the counters it enters with.
            StaticAbility::Replace {
                event:
                    ProposedEvent::CountersPut {
                        on, counter, by, ..
                    },
                instead: instead @ (Instead::Double | Instead::Half { .. } | Instead::Plus(_)),
            } if s
                .object(id)
                .is_some_and(|o| GameState::who_ok(by, o.controller, src.controller))
                && entering
                    .counters
                    .iter()
                    .any(|(k, _)| counter.as_ref().is_none_or(|c| c == k))
                && crate::engine::targets::object_matches(
                    s,
                    &on,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                ) =>
            {
                EnterModifier::ModifyCounters(counter, instead.evaluated(s, src.controller, src.id))
            }
            _ => continue,
        };
        out.push(Applicable::of_static(src, index, kind));
    }
    out
}

/// Rule 614.1c: the counters an "enters with N additional counters"
/// replacement adds, alone or "the next time" (611.2a).
fn entering_counters_instead(instead: &Instead) -> Option<(&CounterKind, &crate::effect::Amount)> {
    match instead {
        Instead::EntersWithCounters { counter, count } => Some((counter, count)),
        Instead::NextTimeOnly(inner) => match &**inner {
            Instead::EntersWithCounters { counter, count } => Some((counter, count)),
            _ => None,
        },
        _ => None,
    }
}

/// Rules 614.1c / 707.5: a replacement given by a resolving effect makes
/// `id` enter as a copy of the object it names (`Instead::EnterAsCopyOf`),
/// as that object is or last existed (707.2).
fn enters_as_copy_of_named(s: &mut GameState, id: ObjectId) {
    let named: Vec<ObjectId> =
        replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Enters { .. }))
            .into_iter()
            .filter_map(|(src, _, st)| match st {
                StaticAbility::Replace {
                    event: ProposedEvent::Enters { what },
                    instead,
                } if crate::engine::targets::object_matches(
                    s,
                    &what,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                ) =>
                {
                    match instead {
                        Instead::EnterAsCopyOf(f) => Some((f, src)),
                        Instead::NextTimeOnly(inner) => match *inner {
                            Instead::EnterAsCopyOf(f) => Some((f, src)),
                            _ => None,
                        },
                        _ => None,
                    }
                }
                _ => None,
            })
            .flat_map(|(f, src)| {
                // Bound as a resolving effect created it ("the chosen
                // creature": `ObjectIn`), copied as it is or last existed; a
                // permanent's own static names its object relative to itself
                // ("this creature", "enchanted creature"), on the battlefield.
                let named: Vec<ObjectId> = f
                    .all
                    .iter()
                    .filter_map(|p| match p {
                        crate::target::Predicate::ObjectIn(ids) => Some(ids.clone()),
                        _ => None,
                    })
                    .flatten()
                    .collect();
                if !named.is_empty() {
                    return named;
                }
                crate::engine::targets::matching_objects(
                    s,
                    &f,
                    Asker::new(src.controller, Some(src.id)),
                )
                .into_iter()
                .filter(|o| *o != id)
                .take(1)
                .collect()
            })
            .collect();
    // Rule 616.1e: the last one applied decides (applied in timestamp order).
    let Some(chosen) = named.last().copied() else {
        return;
    };
    let Some(mut card) = s
        .last_known_object(chosen)
        .map(|o| o.copiable_values().face_copy())
    else {
        return;
    };
    let Some(obj) = s.object(id) else { return };
    let own = obj
        .original_card
        .clone()
        .unwrap_or_else(|| obj.card.clone());
    card.is_token = own.is_token;
    s.log(msg!(
        "log-enters-as-copy",
        card = Arg::name(own.name.clone()),
        copied = s.name_arg(chosen)
    ));
    let obj = s.object_mut(id).expect("checked");
    obj.card = card.into();
    obj.original_card = Some(own);
    obj.set_half();
}

/// Rules 611.2a / 614.1c: "the next time one or more [permanents] enter,
/// each enters with ...": once a permanent it applied to has entered (with
/// the others entering in the same event, which it applied to as well), the
/// abilities granted with it end.
fn next_time_entering_used_up(s: &mut GameState, id: ObjectId) {
    if !s
        .continuous_effects
        .iter()
        .any(|e| matches!(e.kind, ContinuousEffectKind::PlayerAbilities { .. }))
    {
        return;
    }
    let used: Vec<ObjectId> = replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Enters { .. }))
        .into_iter()
        .filter(|(src, _, st)| {
            matches!(st, StaticAbility::Replace {
                event: ProposedEvent::Enters { what },
                instead: Instead::NextTimeOnly(inner),
            } if matches!(**inner, Instead::EntersWithCounters { .. } | Instead::EnterAsCopyOf(_))
                && crate::engine::targets::object_matches(s, what, id, Asker::new(src.controller, Some(src.id))))
        })
        .map(|(src, _, _)| src.id)
        .collect();
    for source in used {
        end_granted_player_abilities(s, source);
    }
}

/// Rule 614.12: the abilities the entering permanent `id` has as it would
/// exist on the battlefield, with the effects that are there already (a
/// nonbasic land under Blood Moon has none of its own).
pub(crate) fn entry_abilities(s: &GameState, id: ObjectId) -> AbilityList {
    entry_characteristics(s, id)
        .map(AbilityList::of)
        .unwrap_or_default()
}

/// Rule 614.12: the characteristics it has so (`entry_abilities`).
pub(crate) fn entry_characteristics(
    s: &GameState,
    id: ObjectId,
) -> Option<std::sync::Arc<CardDefinition>> {
    // What enters at the same time: the open batch, or as its record says.
    let mates: Vec<ObjectId> = s
        .entering
        .iter()
        .filter(|e| e.object == id)
        .flat_map(|e| &e.entered_with)
        .chain(s.simultaneous_entries.iter().flatten())
        .copied()
        .collect();
    characteristics_entering_with(s, id, &mates)
}

/// `entry_characteristics`, `mates` entering at the same time: their effects
/// don't exist yet.
fn characteristics_entering_with(
    s: &GameState,
    id: ObjectId,
    mates: &[ObjectId],
) -> Option<std::sync::Arc<CardDefinition>> {
    // Only a static ability of a mate could make a difference.
    let changes = |m: &ObjectId| {
        *m != id
            && s.battlefield.contains(m)
            && s.object(*m).is_some_and(|o| {
                o.card
                    .abilities
                    .iter()
                    .any(|a| matches!(a, Ability::Static(_)))
            })
    };
    if !mates.iter().any(changes) {
        return s.characteristics_arc(id);
    }
    let mut before = s.clone();
    before
        .battlefield
        .retain(|o| *o == id || !mates.contains(o));
    before.objects.retain(|o, _| *o == id || !mates.contains(o));
    before.simultaneous_entries = None;
    before.characteristics_arc(id)
}

/// Rules 614.1c / 614.12: the kinds of counter still to choose for the
/// entering permanent's "enters with your choice of" abilities, given those
/// `chosen` so far: none once it has as many as they ask for (each
/// ability's kinds different from the others chosen).
pub(crate) fn counter_choices_left(
    s: &GameState,
    id: ObjectId,
    chosen: &[crate::object::CounterKind],
) -> Vec<crate::object::CounterKind> {
    let mut wanted = 0usize;
    let mut may_repeat = false;
    let mut options: Vec<crate::object::CounterKind> = vec![];
    for a in &entry_abilities(s, id) {
        if let Ability::Static(StaticAbility::EntersWithCounterChoice {
            options: o,
            count,
            repeats,
        }) = a
        {
            let you = s.object(id).map_or(PlayerId(0), |o| o.controller);
            wanted += s.evaluate_amount(count, you, Some(id)).max(0) as usize;
            may_repeat |= repeats;
            for k in o {
                if !options.contains(k) {
                    options.push(k.clone());
                }
            }
        }
    }
    if chosen.len() >= wanted {
        return vec![];
    }
    options.retain(|k| may_repeat || !chosen.contains(k));
    options
}

/// Rule 614.12a: the permanents entering the battlefield make their "as
/// this enters" choices, and have then entered.
pub(crate) fn finish_entering(s: &mut GameState) {
    while !s.entering.is_empty() {
        ask_enter_choice(s);
        if !decide(s) {
            return;
        }
    }
}

/// What the entering (or becoming attached) permanent `id` calls what
/// `player` chooses for it, for the question's words; X is the spell's
/// (rule 107.3m).
pub(crate) fn wanted_for(
    s: &GameState,
    id: ObjectId,
    player: PlayerId,
    filter: &ObjectFilter,
) -> Option<crate::state::Wanted> {
    let mut ctx = crate::state::ResolutionContext::new(player, id);
    ctx.x = s.object(id).map_or(0, |o| o.x);
    ctx.wanted(s, filter, player)
}

/// Rule 614.12a: if a permanent is waiting on an "as this enters" choice,
/// makes that decision pending (or, first, which opponent's hand to look
/// at). Returns whether a decision was set.
fn ask_enter_choice(s: &mut GameState) -> bool {
    let Some(entering) = s.entering.first().cloned() else {
        return false;
    };
    let Some(obj) = s.object(entering.object) else {
        s.entering.remove(0);
        return false;
    };
    let player = obj.controller;
    // Rule 708.11: a permanent being turned face up makes only its "as
    // this is turned face up" choices.
    if let Some(by) = entering.turning_face_up {
        return ask_face_up_choice(s, &entering, by);
    }
    // Rules 614.1c / 707.5-707.6: entering as a copy comes first (616.1c:
    // a replacement effect making it a copy is applied before others), so
    // the copied values' own "as this enters" choices are made afterward.
    if !entering.copy_decided {
        let copy_filter = entering_copy(s, obj).map(|(of, _, _)| of);
        if let Some(of) = copy_filter {
            // Rule 614.12a: chosen as it enters, so not among permanents
            // entering with it.
            let candidates: Vec<ObjectId> = crate::engine::targets::matching_objects(
                s,
                &of,
                Asker::new(player, Some(entering.object)),
            )
            .into_iter()
            .filter(|c| *c != entering.object && !entering.entered_with.contains(c))
            .collect();
            if !candidates.is_empty() {
                s.pending = Some(crate::state::Decision::EnterAsCopy {
                    player,
                    object: entering.object,
                    candidates,
                    wanted: wanted_for(s, entering.object, player, &of),
                });
                return true;
            }
        }
        s.entering[0].copy_decided = true;
    }
    // Rule 303.4f: what the Aura (or what became a copy of one, 707.6)
    // enchants is chosen as it enters. With a single legal choice there is
    // nothing to decide.
    if entering.choose_enchanted {
        if s.object(entering.object)
            .is_some_and(|o| o.card.enchant_player().is_some())
        {
            let players = player_candidates(s, entering.object, player);
            crate::engine::resolve::attach_to_a_player(s, entering.object, player, &players);
            if s.pending.is_some() {
                return true;
            }
        } else {
            let candidates = enchant_candidates(s, entering.object, player, &entering.entered_with);
            match candidates.as_slice() {
                [] => {}
                [only] => attach_entering_aura(s, entering.object, *only),
                _ => {
                    s.pending = Some(crate::state::Decision::ChooseEnchanted {
                        player,
                        object: entering.object,
                        candidates,
                    });
                    return true;
                }
            }
        }
        // Rule 303.4g: with nothing to enchant, a copy of an Aura stays
        // where it was, goes from the stack to the graveyard, or, as a
        // token, isn't created. (Any other Aura was found something before
        // it moved.)
        if entering.copy_decided
            && s.object(entering.object)
                .is_some_and(|o| o.attached_to.is_none() && o.attached_to_player.is_none())
        {
            s.log(msg!("log-doesnt-enter", card = s.name_arg(entering.object)));
            s.entering.remove(0);
            s.pending_triggers.retain(|t| t.source != entering.object);
            never_entered(
                s,
                entering.object,
                &entering.zone_was,
                InsteadOfEntering::Stays,
            );
            return ask_enter_choice(s);
        }
        s.entering[0].choose_enchanted = false;
    }
    // Rule 614.1a: "if this would enter, [do this] instead. If you do, put
    // it onto the battlefield."
    if !entering.may_enter {
        use crate::mechanics::enters_only_if::{Entry, ask};
        match ask(s, &entering) {
            Entry::Asked => return true,
            Entry::TurnedAway => return ask_enter_choice(s),
            Entry::Enters => {}
        }
    }
    let Some(obj) = s.object(entering.object) else {
        return false;
    };
    // Rule 614.12a: "as this enters, choose a [object]".
    if !entering.object_chosen {
        let own = entry_abilities(s, obj.id);
        let filter = own.iter().find_map(|a| match a {
            Ability::Static(StaticAbility::AsEntersChooseObject {
                filter,
                optional,
                count,
                any_number,
                ..
            }) => Some((filter.clone(), *optional, (*count).max(1), *any_number)),
            _ => None,
        });
        if let Some((filter, optional, count, any_number)) = filter {
            // Rule 614.12a: chosen as it enters, so not among permanents
            // entering with it (they aren't on the battlefield yet), but
            // among them where they still are: one entering from the zone
            // the choice is from (Arsenal Thresher's ruling: an artifact
            // entering from your hand with it may be revealed).
            let mut candidates: Vec<ObjectId> = crate::engine::targets::matching_objects(
                s,
                &filter,
                Asker::new(player, Some(entering.object)),
            )
            .into_iter()
            .filter(|c| *c != entering.object && !entering.entered_with.contains(c))
            .collect();
            if filter.zone != crate::target::FilterZone::Battlefield {
                candidates.extend(entering.entered_with.iter().copied().filter(|m| {
                    s.object(*m).is_some_and(|o| {
                        o.entered_from
                            .is_some_and(|z| crate::engine::targets::zone_ok(filter.zone, z))
                    }) && crate::engine::targets::matches_ignoring_zone(
                        s,
                        &filter,
                        *m,
                        Asker::new(player, Some(entering.object)),
                    )
                }));
            }
            // With fewer candidates than it names, none can be chosen;
            // 107.1c: "any number" is up to all of them.
            let count = if any_number {
                candidates.len() as u32
            } else {
                count
            };
            if candidates.len() >= count as usize && count > 0 {
                s.pending = Some(crate::state::Decision::EnterChooseObject {
                    player,
                    object: entering.object,
                    candidates,
                    optional: optional || any_number,
                    count,
                    any_number,
                    becoming_attached: false,
                    wanted: wanted_for(s, entering.object, player, &filter),
                });
                return true;
            }
        }
        s.entering[0].object_chosen = true;
    }
    let Some(obj) = s.object(entering.object) else {
        return false;
    };
    // Rule 614.13: "as this enters, exile any number of [cards]". 614.13a:
    // the permanent itself (already on the battlefield here, as is anything
    // entering with it) can't be chosen.
    if !entering.exile_decided {
        let own = entry_abilities(s, obj.id);
        let exile = own.iter().find_map(|a| match a {
            Ability::Static(StaticAbility::AsEntersExile {
                filter, max, min, ..
            }) => Some((filter.clone(), max.clone(), min.clone())),
            _ => None,
        });
        if let Some((filter, max, min)) = exile {
            // Rule 107.3m: "up to X", X of the spell it was.
            let max =
                max.map(|m| s.evaluate_amount(&m, player, Some(entering.object)).max(0) as u32);
            let candidates: Vec<ObjectId> = crate::engine::targets::matching_objects(
                s,
                &filter,
                Asker::new(player, Some(entering.object)),
            )
            .into_iter()
            .filter(|c| *c != entering.object && !entering.entered_with.contains(c))
            .collect();
            if !candidates.is_empty() && max != Some(0) {
                // Rule 609.3: "exile a card" with fewer there exiles them
                // all.
                let min = min.map_or(0, |m| {
                    (s.evaluate_amount(&m, player, Some(entering.object)).max(0) as u32)
                        .min(candidates.len() as u32)
                });
                s.pending = Some(crate::state::Decision::EnterExiling {
                    player,
                    object: entering.object,
                    candidates,
                    max,
                    min,
                    wanted: wanted_for(s, entering.object, player, &filter),
                });
                return true;
            }
        }
        s.entering[0].exile_decided = true;
    }
    // Rules 614.12 / 701.4a: "you may behold a [quality]; if you don't, it
    // enters tapped". With nothing to behold, it enters tapped.
    let beholds = entry_abilities(s, entering.object).iter().any(|a| {
        matches!(
            a,
            Ability::Static(StaticAbility::BeholdOrEntersTapped { .. })
        )
    });
    if beholds && entering.beheld.is_none() {
        if crate::mechanics::behold::candidates_as_enters(s, entering.object).is_empty() {
            s.object_mut(entering.object).unwrap().tapped = true;
            let card = s.name_arg(entering.object);
            s.log(
                if crate::mechanics::behold::reveals_as_enters(s, entering.object) {
                    msg!("log-nothing-to-reveal-tapped", card = card)
                } else {
                    msg!("log-nothing-to-behold-tapped", card = card)
                },
            );
            s.entering[0].beheld = Some(false);
        } else {
            s.pending = Some(crate::state::Decision::EnterChoice {
                player,
                object: entering.object,
                kind: EnterChoiceKind::BeholdOrEnterTapped,
                looked: vec![],
                options: vec![],
            });
            return true;
        }
    }
    // Rules 614.1c / 614.12a: "you may have this enter tapped".
    if !entering.tapped_decided && may_enter_tapped(s, entering.object).is_some() {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::MayEnterTapped,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    // Rules 702.82a / 702.82c: devour: sacrifice any number as it enters.
    if entering.devoured.is_none() {
        if let Some(candidates) =
            crate::mechanics::devour::candidates(s, entering.object, &entering.entered_with)
            && !candidates.is_empty()
        {
            s.pending = Some(crate::state::Decision::EnterSacrificing {
                player,
                object: entering.object,
                candidates,
                wanted: crate::mechanics::devour::wanted(s, entering.object),
            });
            return true;
        }
        s.entering[0].devoured = Some(0);
    }
    // Rules 702.38a-b: each amplify instance asks.
    if entering.amplified.len() < crate::mechanics::amplify::instances(s, entering.object).len() {
        let candidates = crate::mechanics::amplify::candidates(s, entering.object);
        if candidates.is_empty() {
            s.entering[0].amplified.push(0);
            return ask_enter_choice(s);
        }
        s.pending = Some(crate::state::Decision::EnterRevealing {
            player,
            object: entering.object,
            candidates,
        });
        return true;
    }
    // Rules 702.136a-b: each riot instance asks.
    if (entering.riots.len() as u32) < crate::mechanics::riot::instances(s, entering.object) {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::Riot,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    // Rule 702.104a: each tribute instance asks the chosen opponent (in a
    // two-player game, the only one); with none, tribute isn't paid.
    if let Some(n) = crate::mechanics::tribute::instances(s, entering.object)
        .get(entering.tributes.len())
        .copied()
    {
        let controller = s.object(entering.object).map_or(player, |o| o.controller);
        match s.opponents(controller).first().copied() {
            Some(opponent) => {
                s.pending = Some(crate::state::Decision::EnterChoice {
                    player: opponent,
                    object: entering.object,
                    kind: EnterChoiceKind::Tribute(n),
                    looked: vec![],
                    options: vec![],
                });
                return true;
            }
            None => {
                crate::mechanics::tribute::answer(s, entering.object, None, n, false);
                return ask_enter_choice(s);
            }
        }
    }
    // Rule 702.98a: each unleash instance asks.
    if (entering.unleashes.len() as u32) < crate::mechanics::unleash::instances(s, entering.object)
    {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::Unleash,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    // Rules 614.1c / 614.12: "enters with your choice of [counters]".
    if !counter_choices_left(s, entering.object, &entering.chosen_counters).is_empty() {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::Counter,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    // Rules 310.9a / 310.12a: as a battle enters, its controller chooses its
    // protector among several candidates (one is chosen at once, in
    // `complete_entry_with`).
    let candidates = protector_choice(s, entering.object);
    if candidates.len() > 1 {
        s.pending = Some(crate::state::Decision::ChoosePlayer {
            player,
            candidates,
            object: entering.object,
            chosen_player: false,
            protector: true,
        });
        return true;
    }
    // Rules 702.155b / 715.3b: a Saga with read ahead: "as this Saga
    // enters, choose a number between one and this Saga's final chapter
    // number" (with only one, it's chosen).
    if let Some(max) = crate::mechanics::read_ahead::chapter_choice(s, entering.object) {
        if max <= 1 {
            s.object_mut(entering.object).unwrap().chosen_number = Some(1);
        } else {
            s.pending = Some(crate::state::Decision::EnterChoice {
                player,
                object: entering.object,
                kind: EnterChoiceKind::Number {
                    min: 1,
                    max: Some(max),
                },
                looked: vec![],
                options: vec![],
            });
            return true;
        }
    }
    // Rule 508.4: entering attacking with more than one thing to attack.
    if entering.attack_target.is_none() && attack_choice(s, entering.object).is_some() {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::AttackTarget,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    let Some(obj) = s.object(entering.object) else {
        return false;
    };
    let own = entry_abilities(s, obj.id);
    let choose = own.iter().find_map(|a| match a {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand,
            among,
            among_opponents_hands,
            by_opponent,
            ..
        }) => (enter_choice_unmade(s, obj, *kind, entering.life_paid)
            && !entering.no_choice.contains(kind))
        .then_some((
            *kind,
            *look_at_opponents_hand,
            if *among_opponents_hands {
                vec![]
            } else {
                enter_choice_options(obj, *kind, among)
            },
            *among_opponents_hands,
            *by_opponent,
        )),
        // Rule 205.2a.
        Ability::Static(StaticAbility::AsEntersChooseSharedCardType { of })
            if enter_choice_unmade(s, obj, EnterChoiceKind::CardType, None)
                && !entering.no_choice.contains(&EnterChoiceKind::CardType) =>
        {
            Some((
                EnterChoiceKind::CardType,
                false,
                shared_card_types(s, obj.id, of),
                false,
                false,
            ))
        }
        Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(inner))
            if !entering.becomes_chosen
                && matches!(&**inner, StaticAbility::AsEntersBecomes { .. }) =>
        {
            let StaticAbility::AsEntersBecomes { options, .. } = &**inner else {
                unreachable!()
            };
            Some((
                EnterChoiceKind::Becomes {
                    options: options.len() as u32,
                },
                false,
                vec![],
                false,
                false,
            ))
        }
        // Rules 607.2g / 614.12: the most, as things are before it enters.
        Ability::Static(StaticAbility::AsEntersPayLife { max })
            if obj.life_paid_on_entry.is_none() =>
        {
            let before = before_entering(s, obj.id);
            let max = before
                .as_ref()
                .unwrap_or(s)
                .evaluate_amount(max, obj.controller, Some(obj.id))
                .max(0) as u32;
            Some((
                EnterChoiceKind::PayLifeUpTo { max },
                false,
                vec![],
                false,
                false,
            ))
        }
        Ability::Static(StaticAbility::AsEntersBecomes { options, .. }) => Some((
            EnterChoiceKind::Becomes {
                options: options.len() as u32,
            },
            false,
            vec![],
            false,
            false,
        )),
        _ => None,
    });
    let Some((kind, look, mut options, among_revealed, by_opponent)) = choose else {
        // Every choice is made: finish entering, then go on to the next
        // permanent that entered at the same time (rule 614.12b: its
        // choices are made knowing what the earlier ones cost).
        // Rule 702.82a: a permanent entering with it whose devour choice
        // isn't made yet makes its choices first, so that everything the
        // batch devours is sacrificed at once (rulings).
        if !entering.devouring.is_empty()
            && let Some(i) = crate::mechanics::devour::undecided_batch_mate(s, &entering)
        {
            let mate = s.entering.remove(i);
            s.entering.insert(0, mate);
            return ask_enter_choice(s);
        }
        crate::mechanics::devour::sacrifice_held(s, &entering);
        crate::mechanics::devour::set_power_toughness(s, entering.object);
        let entering = s.entering[0].clone();
        let counters = crate::mechanics::devour::counters(s, entering.object, &entering)
            .into_iter()
            .chain(crate::mechanics::amplify::counters(
                s,
                entering.object,
                &entering,
            ))
            .chain(crate::mechanics::riot::counters(&entering))
            .chain(crate::mechanics::unleash::counters(&entering))
            .chain(entering.chosen_counters.iter().map(|k| (k.clone(), 1)))
            .map(|(kind, n)| (kind, n, None))
            .chain(crate::mechanics::tribute::counters(s, &entering))
            .collect();
        s.entering.remove(0);
        complete_entry_with(
            s,
            entering.object,
            counters,
            entering.attack_target,
            &entering.entered_with,
        );
        return s.pending.is_none() && ask_enter_choice(s);
    };
    // Rules 614.12a / 607.2d: "secretly choose an opponent": with two
    // players there's one to choose, so nobody is asked.
    if kind == EnterChoiceKind::SecretOpponent {
        let chosen = s.opponents(player).first().copied();
        if let Some(o) = s.object_mut(entering.object) {
            o.chosen_player = chosen;
            o.player_chosen_secretly_by = Some(player);
        }
        s.log(msg!(
            "log-secretly-chooses-player",
            player = s.player_arg(player)
        ));
        return chosen.is_some() && ask_enter_choice(s);
    }
    // Rules 614.12a / 607.2d: "choose a player / an opponent" (with only
    // one to choose, it's chosen).
    if matches!(kind, EnterChoiceKind::Player | EnterChoiceKind::Opponent) {
        let candidates = if kind == EnterChoiceKind::Opponent {
            s.opponents(player)
        } else {
            s.apnap_order()
        };
        match candidates.as_slice() {
            [] => {}
            [only] => {
                record_chosen_player(s, entering.object, *only);
                return ask_enter_choice(s);
            }
            _ => {
                s.pending = Some(crate::state::Decision::ChoosePlayer {
                    player,
                    candidates,
                    object: entering.object,
                    chosen_player: true,
                    protector: false,
                });
                return true;
            }
        }
    }
    // Rule 614.12a: "choose a card type shared among two [of these]".
    if own.iter().any(|a| {
        matches!(
            a,
            Ability::Static(StaticAbility::AsEntersChooseSharedCardType { .. })
        )
    }) && kind == EnterChoiceKind::CardType
        && options.len() <= 1
    {
        let only = options.pop();
        if only.is_none() || record_enter_choice(s, entering.object, kind, only, None).is_err() {
            s.entering[0].no_choice.push(kind);
        }
        return ask_enter_choice(s);
    }
    let mut looked = vec![];
    // Rules 701.20a / 614.12a: "each opponent reveals their hand; you
    // choose the name of a [kind] card revealed this way".
    if among_revealed {
        looked = s
            .opponents(player)
            .into_iter()
            .flat_map(|p| s.player(p).hand.clone())
            .collect();
        crate::visibility::show(s, &looked, None, crate::visibility::RevealEnds::Effect);
        options = names_among(s, &looked, kind);
        if options.is_empty() {
            s.log(msg!(
                "log-no-name-can-be-chosen",
                card = s.name_arg(entering.object)
            ));
            s.entering[0].no_choice.push(kind);
            return ask_enter_choice(s);
        }
    }
    if look {
        let opponents = s.opponents(player);
        let at = match (entering.looked_at, opponents.as_slice()) {
            (Some(p), _) => Some(p),
            (None, [only]) => Some(*only),
            (None, []) => None,
            (None, _) => {
                s.pending = Some(crate::state::Decision::ChoosePlayer {
                    player,
                    candidates: opponents,
                    object: entering.object,
                    chosen_player: false,
                    protector: false,
                });
                return true;
            }
        };
        if let Some(p) = at {
            looked = s.player(p).hand.clone();
            // Rule 701.20e: the entering permanent's controller looks at it.
            crate::visibility::show(
                s,
                &looked,
                Some(player),
                crate::visibility::RevealEnds::Effect,
            );
        }
    }
    // Rules 705.1-705.2: "flip a coin; heads it enters as A, tails as B":
    // the coin decides, not the player.
    if let EnterChoiceKind::Becomes { .. } = kind
        && by_coin_flip(s, entering.object)
    {
        let fixed = crate::engine::resolve::coins_come_up_heads(s, player);
        let times = if fixed {
            1
        } else {
            crate::engine::resolve::times_flipped(s, player)
        };
        let heads = (0..times).filter(|_| fixed || s.rng.number(2) == 0).count();
        s.log(msg!("log-coins-flipped", count = times, heads = heads));
        crate::engine::triggers::fire(
            s,
            crate::event::GameEvent::CoinsFlipped {
                player,
                count: 1,
                won: None,
            },
        );
        // Rule 614.1a: of coins that differ, the player chooses which one
        // counts, so what this becomes.
        let settled = heads == 0 || heads == times;
        let option = usize::from(heads == 0);
        if settled && record_enter_choice(s, entering.object, kind, None, Some(option)).is_ok() {
            return ask_enter_choice(s);
        }
    }
    // Rule 614.12a: "an opponent chooses", "each player chooses".
    let player = if kind == EnterChoiceKind::WordOfEachPlayer {
        s.object(entering.object)
            .and_then(|o| next_to_choose_a_word(s, o))
            .unwrap_or(player)
    } else if by_opponent {
        s.opponents(player).first().copied().unwrap_or(player)
    } else {
        player
    };
    s.pending = Some(crate::state::Decision::EnterChoice {
        player,
        object: entering.object,
        kind,
        looked,
        options,
    });
    true
}

/// Whether the object's "it becomes your choice of ..." is decided by a coin
/// flip (`StaticAbility::AsEntersBecomes::by_coin_flip`).
fn by_coin_flip(s: &GameState, object: ObjectId) -> bool {
    s.object(object).is_some_and(|o| {
        o.card.abilities.iter().any(|a| {
            matches!(a, Ability::Static(st)
                if matches!(st.as_enters(), StaticAbility::AsEntersBecomes { by_coin_flip: true, .. }))
        })
    })
}

/// Rule 708.11: the "as this enters or is turned face up" choices
/// (`StaticAbility::AlsoAsTurnedFaceUp`) of the permanent `by` is turning
/// face up (the first `s.entering` record), made while it's being turned:
/// the copy choice first (707.6), then "it becomes your choice of ...".
/// Once made, its turning face up finishes.
fn ask_face_up_choice(s: &mut GameState, entering: &EnteringChoice, by: PlayerId) -> bool {
    let id = entering.object;
    let Some(obj) = s.object(id).filter(|o| o.is_on_battlefield()) else {
        s.entering.remove(0);
        return false;
    };
    let player = obj.controller;
    if !entering.copy_decided {
        if let Some((of, _, _)) = copy_choice(s, obj, true) {
            let candidates: Vec<ObjectId> =
                crate::engine::targets::matching_objects(s, &of, Asker::new(player, Some(id)))
                    .into_iter()
                    .filter(|c| *c != id)
                    .collect();
            if !candidates.is_empty() {
                s.pending = Some(crate::state::Decision::EnterAsCopy {
                    player,
                    object: id,
                    candidates,
                    wanted: wanted_for(s, id, player, &of),
                });
                return true;
            }
        }
        s.entering[0].copy_decided = true;
    }
    if !entering.becomes_chosen
        && let Some(obj) = s.object(id)
    {
        let options = obj.card.abilities.iter().find_map(|a| match a {
            Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(inner)) => match &**inner {
                StaticAbility::AsEntersBecomes { options, .. } => Some(options.len() as u32),
                _ => None,
            },
            _ => None,
        });
        if let Some(options) = options {
            s.pending = Some(crate::state::Decision::EnterChoice {
                player,
                object: id,
                kind: EnterChoiceKind::Becomes { options },
                looked: vec![],
                options: vec![],
            });
            return true;
        }
    }
    s.entering.remove(0);
    crate::mechanics::face_down::finish_turning_face_up(s, by, id);
    s.pending.is_none() && ask_enter_choice(s)
}

/// Rule 708.11: whether the permanent `id`, being turned face up, has an
/// "as this enters or is turned face up" choice to make.
pub(crate) fn has_face_up_choice(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| {
        o.card
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(_))))
    })
}

/// Rule 708.11: the permanent `id` is being turned face up by `by` and
/// waits for its "as this is turned face up" choices, made before
/// anything else happens (`ask_enter_choice`).
pub(crate) fn await_face_up_choice(s: &mut GameState, id: ObjectId, by: PlayerId) {
    s.entering.insert(
        0,
        EnteringChoice {
            object: id,
            looked_at: None,
            life_paid: None,
            copy_decided: false,
            choose_enchanted: false,
            exile_decided: false,
            object_chosen: false,
            beheld: None,
            tapped_decided: false,
            devoured: None,
            devouring: vec![],
            amplified: vec![],
            may_enter: false,
            held_event: None,
            zone_was: vec![],
            riots: vec![],
            tributes: vec![],
            unleashes: vec![],
            chosen_counters: vec![],
            no_choice: vec![],
            entered_with: vec![],
            attack_target: None,
            turning_face_up: Some(by),
            becomes_chosen: false,
        },
    );
}

/// Rule 201.4a: the distinct names of `cards` a choice of `kind` allows,
/// in order.
fn names_among(s: &GameState, cards: &[ObjectId], kind: EnterChoiceKind) -> Vec<String> {
    let mut names: Vec<String> = vec![];
    for id in cards {
        let name = s.name_of(*id);
        if let Ok(n) = chosen_card_name(s, &kind, &name)
            && !names.contains(&n)
        {
            names.push(n);
        }
    }
    names
}

/// Rule 205.2a: the card types at least two of the objects matching `of`
/// have, for the entering permanent `object`.
fn shared_card_types(s: &GameState, object: ObjectId, of: &ObjectFilter) -> Vec<String> {
    let by = s
        .object(object)
        .map_or(crate::ids::PlayerId(0), |o| o.controller);
    let types: Vec<_> =
        crate::engine::targets::matching_objects(s, of, Asker::new(by, Some(object)))
            .into_iter()
            .filter_map(|id| s.characteristics_arc(id))
            .collect();
    CardType::ALL
        .iter()
        .filter(|t| types.iter().filter(|c| c.has_type(**t)).count() >= 2)
        .map(|t| format!("{t:?}"))
        .collect()
}

/// Rule 614.12a: the answers an "as this enters, choose ..." allows, by
/// name, for `object`: those its ability lists, or every card type (205.2a) / basic land
/// type (305.6); empty for a choice of any name of its kind.
fn enter_choice_options(
    object: &crate::object::GameObject,
    kind: EnterChoiceKind,
    among: &[String],
) -> Vec<String> {
    if !among.is_empty() {
        return among.to_vec();
    }
    match kind {
        EnterChoiceKind::CardType => crate::card::CardType::ALL
            .iter()
            .map(|t| format!("{t:?}"))
            .collect(),
        EnterChoiceKind::BasicLandType => ["Plains", "Island", "Swamp", "Mountain", "Forest"]
            .iter()
            .map(|t| t.to_string())
            .collect(),
        // Rule 205.3i.
        EnterChoiceKind::LandType => crate::subtypes::LAND_TYPES
            .iter()
            .map(|t| t.to_string())
            .collect(),
        // "Two basic land types" are two different ones.
        EnterChoiceKind::SecondBasicLandType => crate::subtypes::BASIC_LAND_TYPES
            .iter()
            .filter(|(t, _)| object.chosen_creature_type.as_deref() != Some(*t))
            .map(|(t, _)| t.to_string())
            .collect(),
        // Rule 205.3j.
        EnterChoiceKind::PlaneswalkerType => crate::subtypes::PLANESWALKER_TYPES
            .iter()
            .map(|t| t.to_string())
            .collect(),
        _ => vec![],
    }
}

/// Rules 400.4a / 303.4g: whether the card `id` could be put onto the
/// battlefield from where it is under `player`'s control by an effect that
/// doesn't say what it would be attached to: a permanent card (not an
/// instant or sorcery), and an Aura only with something it could enchant
/// (as `move_object` decides).
pub(crate) fn could_enter_battlefield(s: &GameState, id: ObjectId, player: PlayerId) -> bool {
    let Some(chars) = s.characteristics_arc(id) else {
        return false;
    };
    if chars.has_type(CardType::Instant) || chars.has_type(CardType::Sorcery) {
        return false;
    }
    !has_enchant(s, id) || could_enchant(s, id, player, &[])
}

/// Whether `id` has something to be attached to as it enters: an Aura,
/// enchanting objects or players (rules 303.4a / 702.5d).
fn has_enchant(s: &GameState, id: ObjectId) -> bool {
    crate::engine::targets::enchant_filter_of(s, id).is_some()
        || s.object(id)
            .is_some_and(|o| o.card.enchant_player().is_some())
}

/// Rule 303.4g: whether there's an object or player the Aura `aura`,
/// entering under `player`'s control, could enchant.
fn could_enchant(
    s: &GameState,
    aura: ObjectId,
    player: PlayerId,
    entered_with: &[ObjectId],
) -> bool {
    !enchant_candidates(s, aura, player, entered_with).is_empty()
        || !player_candidates(s, aura, player).is_empty()
}

/// Rules 303.4f / 702.5d: the players the Aura `aura`, controlled by
/// `controller`, can enchant (702.16c: not one with protection from it).
pub(crate) fn player_candidates(
    s: &GameState,
    aura: ObjectId,
    controller: PlayerId,
) -> Vec<PlayerId> {
    let Some(filter) = s.object(aura).and_then(|o| o.card.enchant_player()) else {
        return vec![];
    };
    s.players
        .iter()
        .map(|p| p.id)
        .filter(|p| enchants_player_ok(s, filter, controller, *p))
        .filter(|p| !crate::engine::targets::player_protected_from(s, *p, aura))
        .collect()
}

/// Rule 303.4f: what an Aura (`aura`, entering under `player`'s control)
/// could legally enchant, chosen as it enters: permanents its enchant
/// ability allows, other than itself, a permanent entering at the same time
/// (in the open batch of simultaneous entries, or `entered_with` it) and one
/// with protection from it (702.16c). It doesn't target them, so hexproof
/// and the like don't matter.
fn enchant_candidates(
    s: &GameState,
    aura: ObjectId,
    player: PlayerId,
    entered_with: &[ObjectId],
) -> Vec<ObjectId> {
    // Rule 303.4f: "attached to a [filter] of your choice": among those.
    let among = s
        .object(aura)
        .and_then(|o| o.put_onto_battlefield_enchanting.clone());
    let batch = s.simultaneous_entries.as_deref().unwrap_or_default();
    // Rule 303.4a: "enchant creature card in a graveyard".
    let graveyards = crate::engine::targets::enchant_filter_of(s, aura)
        .is_some_and(|f| f.zone == crate::target::FilterZone::Graveyard)
        .then(|| {
            s.objects
                .values()
                .filter(|o| matches!(o.zone, Zone::Graveyard(_)))
                .map(|o| o.id)
        })
        .into_iter()
        .flatten();
    s.battlefield
        .iter()
        .copied()
        .chain(graveyards)
        .filter(|t| !entered_with.contains(t) && !batch.contains(t))
        .filter(|t| crate::engine::targets::can_enchant(s, aura, *t, player))
        // Rule 702.16c.
        .filter(|t| !crate::engine::targets::protected_from(s, *t, Some(aura)))
        .filter(|t| {
            among.as_ref().is_none_or(|f| {
                crate::engine::targets::object_matches(s, f, *t, Asker::new(player, Some(aura)))
            })
        })
        .collect()
}

fn attach_entering_aura(s: &mut GameState, aura: ObjectId, to: ObjectId) {
    if let Some(o) = s.object_mut(aura) {
        o.put_onto_battlefield_enchanting = None;
    }
    s.log(msg!(
        "log-enters-attached",
        card = s.name_arg(aura),
        to = s.name_arg(to)
    ));
    attach(s, aura, to);
}

/// Answers a `Decision::ChooseEnchanted` (rule 303.4f): the Aura becomes
/// attached to the chosen object, then its entry goes on.
pub(crate) fn answer_choose_enchanted(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
) -> Result<(), InvalidAction> {
    let [to] = chosen else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-aura-choose-one"),
        });
    };
    if !candidates.contains(to) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-aura-cant-enchant", object = to.to_string()),
        });
    }
    attach_entering_aura(s, object, *to);
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.choose_enchanted = false;
    }
    s.pending = None;
    Ok(())
}

/// Answers a `Decision::EnterChoice` (rule 614.12a): records the choice,
/// then play continues (the entry completes when priority is next given).
pub(crate) fn answer_enter_choice(
    s: &mut GameState,
    object: ObjectId,
    kind: EnterChoiceKind,
    name: Option<String>,
    option: Option<usize>,
) -> Result<(), InvalidAction> {
    record_enter_choice(s, object, kind, name, option)?;
    s.pending = None;
    Ok(())
}

/// Answers a `Decision::EnterAsCopy` (rules 614.1c, 707.5): with a chosen
/// object, the entering permanent's copiable values become that object's
/// (707.2, 613.2a) with the exceptions applied (707.9b); what it really is is
/// kept in `original_card`. It keeps everything that isn't a copiable value,
/// such as having been cast (601.2i). "When you do" then triggers (603.12)
/// whose `Objects::Triggering` is the copied object.
pub(crate) fn answer_enter_as_copy(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
) -> Result<(), InvalidAction> {
    let chosen = match chosen {
        [] => None,
        [c] if candidates.contains(c) => Some(*c),
        _ => {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-copy-choose-one"),
            });
        }
    };
    let Some(obj) = s.object(object) else {
        return Err(InvalidAction::NoSuchObject(object));
    };
    let copy = entering_copy(s, obj).map(|(_, except, then)| (except, then));
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.copy_decided = true;
    }
    s.pending = None;
    if let (Some(chosen), Some((except, then))) = (chosen, copy) {
        // Rule 707.9g: a later copy effect means the "when you do" ability
        // linked to an earlier one doesn't trigger.
        s.pending_triggers
            .retain(|t| !(t.source == object && t.ability_index.is_none() && t.text.is_none()));
        // Rule 707.8: the face that's up, not the double-faced card.
        let original = s.object(chosen).map(|o| o.copiable_values().face_copy());
        if let Some(mut card) = original {
            let obj = s.object(object).unwrap();
            let own = obj
                .original_card
                .clone()
                .unwrap_or_else(|| obj.card.clone());
            // Rules 707.9b / 719.3b: exceptions about its own values read
            // them as it enters (prototyped, if it was cast so).
            let own_values = crate::mechanics::prototype::own_values(obj);
            let ctx = entering_context(s, object);
            let except = except.computed(|a| crate::engine::resolve::amount(s, &ctx, a));
            let mut extra = copy_with_exceptions(&mut card, &own_values, &except);
            // Rule 702.128b: "if this creature was embalmed".
            let embalmed = obj.embalmed;
            extra.extend(conditional_exceptions(
                s,
                &mut card,
                &own_values,
                &except,
                (chosen, object, obj.controller),
                embalmed,
            ));
            extra.extend(copied_object_counters(
                s,
                &except,
                chosen,
                object,
                obj.controller,
            ));
            // Rules 707.9e / 614.1c / 107.3m: "except it enters with X
            // additional +1/+1 counters": N computed now, X the value chosen
            // for the spell it was.
            extra.extend(
                except
                    .enters_with
                    .iter()
                    .map(|(k, a)| {
                        (
                            k.clone(),
                            crate::engine::resolve::amount(s, &ctx, a).max(0) as u32,
                        )
                    })
                    .filter(|(_, n)| *n > 0),
            );
            s.log(msg!(
                "log-enters-as-copy",
                card = Arg::name(own.name.clone()),
                copied = s.name_arg(chosen)
            ));
            // Rule 707.9g: copying a card that itself may enter as a copy
            // gives it that replacement too, applied after this one.
            let copies_again = card.abilities.iter().any(|a| {
                matches!(a, Ability::Static(st)
                        if matches!(st.as_enters(), StaticAbility::EntersAsCopy { .. }))
            });
            if copies_again && let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
                e.copy_decided = false;
            }
            // Rules 611.2b / 708.8: "until this creature is turned face
            // down": what it was comes back as it's turned face down. Rule
            // 613.7: over a copy that will end (it became a copy of this as
            // it entered), it's recorded with no duration, so that it still
            // decides then.
            let over_another = s.continuous_effects.iter().any(|e| {
                e.affected.first() == Some(&object)
                    && matches!(e.kind, crate::state::ContinuousEffectKind::CopyEnds { .. })
            });
            if except.until_turned_face_down || over_another {
                let me = s.object(object).unwrap();
                // Any choice it makes as it enters is for what it copied.
                let kind = crate::mechanics::merge::copy_ends(me, Default::default());
                crate::engine::resolve::add_continuous_with(
                    s,
                    kind,
                    vec![object],
                    if except.until_turned_face_down {
                        Duration::UntilTurnedFaceDown(object)
                    } else {
                        Duration::Permanent
                    },
                );
            }
            let obj = s.object_mut(object).unwrap();
            obj.card = card.into();
            obj.original_card = Some(own);
            obj.set_half();
            crate::mechanics::merge::became_a_copy(obj);
            // Rules 303.4f / 707.6: a copy of an Aura needs something to
            // enchant, chosen once what it copies is settled.
            let unattached = obj.attached_to.is_none() && obj.attached_to_player.is_none();
            let chooses = unattached && has_enchant(s, object);
            if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
                e.choose_enchanted = chooses;
            }
            let obj = s.object_mut(object).unwrap();
            // Rules 614.1c / 707.9e: "enter tapped as a copy".
            if except.enters_tapped {
                obj.put_onto_battlefield_tapped = true;
            }
            for ability in &except.until_end_of_turn {
                crate::engine::resolve::add_continuous_with(
                    s,
                    crate::state::ContinuousEffectKind::GainAbility(Box::new(ability.clone())),
                    vec![object],
                    crate::state::Duration::UntilEndOfTurn,
                );
            }
            // Rule 122.6a: counters it enters with are put by its controller.
            let by = s.object(object).unwrap().controller;
            for (counter, n) in extra {
                crate::engine::resolve::put_counters(s, object, &counter, n, by);
            }
            let obj = s.object_mut(object).unwrap();
            if let Some(effect) = then {
                let controller = obj.controller;
                let source_name = obj.card.name.clone();
                // Its own card says so, not the one it's now a copy of.
                let own_card = obj.original_card.clone();
                let mut origin = s.origin_of(object, None);
                if let Some(own) = own_card {
                    origin.name = own.name.clone();
                    origin.oracle_id = own.oracle_id.clone();
                }
                s.log(msg!(
                    "log-reflexive-triggers",
                    source = Arg::name(source_name.clone())
                ));
                s.pending_triggers.push(crate::state::PendingTrigger {
                    doubled_by: vec![],
                    source_found: None,
                    granted_by: None,
                    target_chooser: None,
                    source_transformations: None,
                    controller,
                    source: object,
                    source_name,
                    targets: vec![],
                    effect,
                    triggering: Some(crate::target::Target::Object(chosen)),
                    triggering_player: None,
                    triggering_related: None,
                    triggering_targets: None,
                    event_amount: 0,
                    event_excess: 0,
                    event_mana: vec![],
                    votes: vec![],
                    event_counters: vec![],
                    preset_targets: vec![],
                    outer_roles: Default::default(),
                    ability_index: None,
                    ability_identity: None,
                    text: None,
                    created_by: Some(Box::new(crate::state::CreatedBy {
                        origin,
                        when: crate::state::TriggersWhen::Reflexive,
                    })),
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
        }
    }
    Ok(())
}

/// What each "as this enters, choose a [object]" of the entering permanent
/// does with it, if anything (rules 614.12a, 614.1c).
fn chooses_object(s: &GameState, id: ObjectId) -> Vec<Option<crate::effect::Effect>> {
    entry_abilities(s, id)
        .iter()
        .filter_map(|a| match a {
            Ability::Static(StaticAbility::AsEntersChooseObject { then, .. }) => {
                Some(then.as_deref().cloned())
            }
            _ => None,
        })
        .collect()
}

/// Rules 614.1c / 614.12 / 707.5-6: `id` was made a copy; if it's still entering ("as
/// this enters, ... If you do, it enters as a copy of [that card]"), what
/// it copied says how it goes on entering: its own "as this enters"
/// choices are still to be made. What it exiled before that isn't linked to
/// the copied abilities (607.2a).
pub(crate) fn copied_as_it_enters(s: &mut GameState, id: ObjectId) {
    let Some(e) = s.entering.iter_mut().find(|e| e.object == id) else {
        return;
    };
    e.copy_decided = false;
    e.may_enter = false;
    e.object_chosen = false;
    if let Some(o) = s.object_mut(id) {
        o.exiled_with.clear();
    }
}

/// Answers a `Decision::EnterChooseObject` (rule 614.12a): notes the
/// chosen object's copiable values (707.2c: a copy effect based on them is
/// fixed as it begins).
#[allow(clippy::too_many_arguments)]
pub(crate) fn answer_enter_choose_object(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
    optional: bool,
    count: u32,
    any_number: bool,
) -> Result<(), InvalidAction> {
    // "You may": choosing nothing does nothing.
    if optional && chosen.is_empty() {
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.object_chosen = true;
        }
        s.pending = None;
        return Ok(());
    }
    if count > 1 || any_number {
        return answer_enter_choose_objects(s, object, candidates, chosen, count, any_number);
    }
    let [c] = chosen else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-one-candidate"),
        });
    };
    if !candidates.contains(c) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-cant-be-chosen", object = c.to_string()),
        });
    }
    note_chosen_object(s, object, *c);
    // Rule 614.1c: "as this enters, [do something to] a [filter]": the
    // action on the chosen object, as it enters.
    let own = chooses_object(s, object);
    // The choice is made: `then` may ask something itself, and may make it
    // a copy of a card with such a choice of its own (707.5).
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.object_chosen = true;
    }
    s.pending = None;
    if let Some(then) = own.iter().flatten().next().cloned() {
        follow_enter_choice(s, object, &then, &[*c]);
    }
    // Rule 616.1f: one it has now that `then` changed its text is still to
    // be applied.
    if chooses_object(s, object) != own
        && let Some(e) = s.entering.iter_mut().find(|e| e.object == object)
    {
        e.object_chosen = false;
    }
    Ok(())
}

/// Rule 614.1c: `then`, what an "as this enters, choose a [object]" says to
/// do with the `chosen` (made a copy, it has choices of its own still to
/// make: `copied_as_it_enters`).
fn follow_enter_choice(
    s: &mut GameState,
    object: ObjectId,
    then: &crate::effect::Effect,
    chosen: &[ObjectId],
) {
    let mut ctx = entering_context(s, object);
    ctx.last_chosen = chosen.to_vec();
    ctx.call(Name::CHOSEN, Outcome::of(chosen.to_vec()));
    crate::engine::resolve::execute(s, then, &ctx);
}

/// Answers a `Decision::EnterChooseObject` naming `count` (more than one)
/// objects (rules 614.12a / 614.1c): exactly that many different
/// candidates; `then` follows with them all as `Objects::LastChosen`.
fn answer_enter_choose_objects(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
    count: u32,
    any_number: bool,
) -> Result<(), InvalidAction> {
    for (i, id) in chosen.iter().enumerate() {
        if !candidates.contains(id) || chosen[..i].contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-cant-be-chosen", object = id.to_string()),
            });
        }
    }
    // Rule 107.1c: "any number" is any of the candidates.
    if !any_number && chosen.len() != count as usize {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-exactly", count = count),
        });
    }
    for c in chosen {
        s.log(msg!(
            "log-permanent-chooses",
            card = s.name_arg(object),
            chosen = s.name_arg(*c)
        ));
    }
    let own = chooses_object(s, object);
    // The choice is made: `then` may ask something itself, and may make it
    // a copy of a card with such a choice of its own (707.5).
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.object_chosen = true;
    }
    s.pending = None;
    if let Some(then) = own.iter().flatten().next().cloned() {
        follow_enter_choice(s, object, &then, chosen);
    }
    // Rule 616.1f: one it has now that `then` changed its text is still to
    // be applied.
    if chooses_object(s, object) != own
        && let Some(e) = s.entering.iter_mut().find(|e| e.object == object)
    {
        e.object_chosen = false;
    }
    Ok(())
}

/// Answers a `Decision::EnterExiling` (rule 614.13): the chosen cards are
/// exiled with the entering permanent (607.2a); 614.13a: each at most
/// once (a card already leaving with it can't be chosen again).
pub(crate) fn answer_enter_exiling(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    max: Option<u32>,
    min: u32,
    chosen: &[ObjectId],
) -> Result<(), InvalidAction> {
    for (i, id) in chosen.iter().enumerate() {
        if !candidates.contains(id) || chosen[..i].contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-exile-this-way", object = id.to_string()),
            });
        }
    }
    if let Some(max) = max
        && chosen.len() as u32 > max
    {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-exile-up-to", max = max),
        });
    }
    if (chosen.len() as u32) < min {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-exile-at-least", min = min),
        });
    }
    s.pending = None;
    let mut exiled = vec![];
    for id in chosen {
        s.log(msg!(
            "log-exiles-as-it-enters",
            card = s.name_arg(object),
            exiled = s.name_arg(*id)
        ));
        if let Some(new) = move_object(s, *id, Zone::Exile) {
            exiled.push(new);
            if let Some(o) = s.object_mut(object) {
                o.exiled_with.push(new);
            }
        }
    }
    // Rules 614.1c / 122.6a: what it does as it enters with the cards
    // exiled this way ("it enters with three +1/+1 counters on it for each
    // creature card exiled this way").
    let then = s.object(object).and_then(|o| {
        o.card.abilities.iter().find_map(|a| match a {
            Ability::Static(StaticAbility::AsEntersExile {
                then: Some(then), ..
            }) => Some((**then).clone()),
            _ => None,
        })
    });
    if let Some(then) = then {
        let mut ctx = entering_context(s, object);
        ctx.call(Name::EXILED, Outcome::of(exiled.clone()));
        ctx.last_moved = exiled;
        crate::engine::resolve::execute(s, &then, &ctx);
    }
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.exile_decided = true;
    }
    Ok(())
}

/// Answers a `Decision::ChoosePlayer`: "the chosen player" of an entering
/// permanent (`chosen_player`), or which opponent's hand it looks at before
/// its "as this enters" choice.
pub(crate) fn answer_choose_player(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[PlayerId],
    option: usize,
    chosen_player: bool,
    protector: bool,
) -> Result<(), InvalidAction> {
    let Some(chosen) = candidates.get(option).copied() else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-choose-player-among",
                players = crate::queries::describe::or_list(
                    &candidates.iter().map(|p| p.to_string()).collect::<Vec<_>>()
                )
            ),
        });
    };
    if protector {
        record_protector(s, object, chosen);
    } else if chosen_player {
        record_chosen_player(s, object, chosen);
    } else if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.looked_at = Some(chosen);
    }
    s.pending = None;
    Ok(())
}

/// Rules 310.9a / 310.12a: `player` is the entering battle's protector.
fn record_protector(s: &mut GameState, object: ObjectId, player: PlayerId) {
    if let Some(o) = s.object_mut(object) {
        o.protector = Some(player);
    }
    s.log(msg!(
        "log-protects",
        player = s.player_arg(player),
        card = s.name_arg(object)
    ));
}

/// Rules 310.9a / 310.12a: the players who may become the protector of
/// `id`, a battle entering the battlefield and without one yet (empty for
/// anything else).
fn protector_choice(s: &GameState, id: ObjectId) -> Vec<PlayerId> {
    let Some(obj) = s.object(id).filter(|o| o.protector.is_none()) else {
        return vec![];
    };
    match s.characteristics_arc(id) {
        Some(c) if crate::mechanics::battle::is_battle(&c) => {
            crate::mechanics::battle::protector_candidates(s, &c, obj.controller)
        }
        _ => vec![],
    }
}

/// Rules 614.12a / 607.2d: `player` is the entering permanent's "chosen
/// player".
fn record_chosen_player(s: &mut GameState, object: ObjectId, player: PlayerId) {
    if let Some(o) = s.object_mut(object) {
        o.chosen_player = Some(player);
    }
    s.log(msg!(
        "log-chooses-player-for",
        player = s.player_arg(s.object(object).map_or(player, |o| o.controller)),
        chosen = s.player_arg(player),
        card = s.name_arg(object)
    ));
}

/// Rule 614.12a: records an "as this enters" choice on the permanent.
fn record_enter_choice(
    s: &mut GameState,
    object: ObjectId,
    kind: EnterChoiceKind,
    name: Option<String>,
    option: Option<usize>,
) -> Result<(), InvalidAction> {
    let bad = |reason: crate::i18n::Message| InvalidAction::InvalidChoice { reason };
    // Rule 614.12: "as this enters, you may pay N life; if you don't, it
    // enters tapped" (119.4: only with at least N life).
    if let EnterChoiceKind::PayLifeOrEnterTapped(n) = kind {
        let controller = s
            .object(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .controller;
        let pay = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-pay-life-or-tapped"))),
        };
        if pay && n > 0 && s.player(controller).life < n as i32 {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-need-life", life = n),
            });
        }
        if pay {
            crate::engine::damage::pay_life(s, controller, n as i32);
        } else {
            s.object_mut(object).unwrap().tapped = true;
            s.log(msg!("log-enters-tapped", card = s.name_arg(object)));
        }
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.life_paid = Some(pay);
        }
        return Ok(());
    }
    // Rules 614.12 / 701.4a: "as this enters, you may behold a [quality].
    // If you don't, it enters tapped."
    if kind == EnterChoiceKind::BeholdOrEnterTapped {
        let behold = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-behold-or-tapped"))),
        };
        if behold && crate::mechanics::behold::candidates_as_enters(s, object).is_empty() {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-nothing-to-behold"),
            });
        }
        if behold {
            // Rule 701.20a: or a card revealed from the hand.
            let player = s.player_arg(s.object(object).unwrap().controller);
            let card = s.name_arg(object);
            s.log(if crate::mechanics::behold::reveals_as_enters(s, object) {
                msg!("log-reveals-from-hand-for", player = player, card = card)
            } else {
                msg!("log-beholds-for", player = player, card = card)
            });
        } else {
            s.object_mut(object).unwrap().tapped = true;
            s.log(msg!("log-enters-tapped", card = s.name_arg(object)));
        }
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.beheld = Some(behold);
        }
        return Ok(());
    }
    // Rule 614.1c: "you may have this enter tapped. If you do, [effect]".
    if kind == EnterChoiceKind::MayEnterTapped {
        let tapped = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-may-enter-tapped"))),
        };
        let mut entered_with = vec![];
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.tapped_decided = true;
            entered_with = e.entered_with.clone();
        }
        if tapped && let Some(then) = may_enter_tapped(s, object) {
            s.object_mut(object).unwrap().tapped = true;
            s.log(msg!("log-enters-tapped", card = s.name_arg(object)));
            let ctx = entering_context(s, object);
            before_it_enters(s, object, &entered_with, |s| {
                crate::engine::resolve::execute(s, &then, &ctx);
            });
        }
        return Ok(());
    }
    // Rules 614.1c / 614.12: one more kind of counter it enters with.
    if kind == EnterChoiceKind::Counter {
        let chosen = s
            .entering
            .iter()
            .find(|e| e.object == object)
            .map(|e| e.chosen_counters.clone())
            .unwrap_or_default();
        let left = counter_choices_left(s, object, &chosen);
        let Some(kind) = option.and_then(|i| left.get(i)).cloned() else {
            return Err(bad(crate::i18n::msg!("errors-counter-choice")));
        };
        s.log(msg!(
            "log-enters-with-chosen-counter",
            card = s.name_arg(object),
            counters = crate::engine::log::counters(1, &kind)
        ));
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.chosen_counters.push(kind);
        }
        return Ok(());
    }
    // Rule 508.4: what it attacks as it enters.
    if kind == EnterChoiceKind::AttackTarget {
        let options = attack_choice(s, object).unwrap_or_default();
        let Some(target) = option.and_then(|i| options.get(i)).copied() else {
            return Err(bad(crate::i18n::msg!("errors-attack-target-answer")));
        };
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.attack_target = Some(target);
        }
        return Ok(());
    }
    // Rule 702.104a: tribute, answered by the opponent asked.
    if let EnterChoiceKind::Tribute(n) = kind {
        let paid = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-tribute-answer"))),
        };
        // The opponent the decision asked (the only one, two players).
        let opponent = s
            .object(object)
            .and_then(|o| s.opponents(o.controller).first().copied());
        crate::mechanics::tribute::answer(s, object, opponent, n, paid);
        return Ok(());
    }
    // Rule 702.136a: riot.
    if kind == EnterChoiceKind::Riot {
        let counter = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-riot-answer"))),
        };
        crate::mechanics::riot::answer(s, object, counter);
        return Ok(());
    }
    // Rule 702.98a: unleash.
    if kind == EnterChoiceKind::Unleash {
        let counter = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-unleash-answer"))),
        };
        crate::mechanics::unleash::answer(s, object, counter);
        return Ok(());
    }
    // Rules 614.12a / 607.2d: "choose a number between N and M".
    if let EnterChoiceKind::Number { min, max } = kind {
        let chosen = option
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| *n >= min && max.is_none_or(|max| *n <= max));
        let Some(n) = chosen else {
            return Err(bad(match max {
                Some(max) => {
                    crate::i18n::msg!("errors-choose-number-range", min = min, max = max)
                }
                None => crate::i18n::msg!("errors-number-at-least", min = min),
            }));
        };
        s.object_mut(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .chosen_number = Some(n);
        s.log(msg!(
            "log-chooses-number-for",
            player = s.player_arg(s.object(object).unwrap().controller),
            number = n,
            card = s.name_arg(object)
        ));
        return Ok(());
    }
    // Rules 614.12a / 101.4: "each player chooses [word A] or [word B]".
    if kind == EnterChoiceKind::WordOfEachPlayer {
        let word = option
            .filter(|w| *w <= 1)
            .ok_or_else(|| bad(crate::i18n::msg!("errors-choose-0-or-1")))?;
        let obj = s
            .object(object)
            .ok_or(InvalidAction::NoSuchObject(object))?;
        let Some(player) = next_to_choose_a_word(s, obj) else {
            return Err(InvalidAction::NoDecisionPending);
        };
        if let Some((a, b)) = crate::queries::decision_words::anchor_words(&obj.card) {
            s.log(msg!(
                "log-chooses-word-for",
                player = s.player_arg(player),
                word = Arg::card_text(if word == 0 { &a } else { &b }),
                card = s.name_arg(object)
            ));
        }
        s.object_mut(object)
            .expect("found above")
            .words_chosen
            .push((player, word));
        return Ok(());
    }
    // Rule 614.12a: "choose left or right".
    if kind == EnterChoiceKind::Direction {
        use crate::object::Direction;
        let direction = match option {
            Some(0) => Direction::Left,
            Some(1) => Direction::Right,
            _ => return Err(bad(crate::i18n::msg!("errors-choose-0-or-1"))),
        };
        s.object_mut(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .chosen_direction = Some(direction);
        s.log(msg!(
            "log-chooses-direction-for",
            player = s.player_arg(s.object(object).unwrap().controller),
            direction = direction.key(),
            card = s.name_arg(object)
        ));
        return Ok(());
    }
    // Rule 607.2f: "choose odd or even".
    if kind == EnterChoiceKind::OddOrEven {
        let p = match option {
            Some(0) => 0,
            Some(1) => 1,
            _ => return Err(bad(crate::i18n::msg!("errors-odd-even-answer"))),
        };
        s.object_mut(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .chosen_parity = Some(p);
        s.log(msg!(
            "log-chooses-parity-for",
            player = s.player_arg(s.object(object).unwrap().controller),
            parity = if p == 0 { "even" } else { "odd" },
            card = s.name_arg(object)
        ));
        return Ok(());
    }
    // Rules 607.2g / 119.4: "pay any amount of life", up to your life total.
    if let EnterChoiceKind::PayAnyLife | EnterChoiceKind::PayLifeUpTo { .. } = kind {
        let controller = s
            .object(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .controller;
        let n = option.ok_or_else(|| bad(crate::i18n::msg!("errors-choose-life-amount")))? as i32;
        if n > most_life_to_pay(s, controller, kind) as i32 {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-cant-pay-life", life = n),
            });
        }
        crate::engine::damage::pay_life(s, controller, n);
        s.object_mut(object).unwrap().life_paid_on_entry = Some(n as u32);
        s.log(msg!(
            "log-pays-life",
            player = s.player_arg(controller),
            amount = n
        ));
        return Ok(());
    }
    // Rule 208.2b: the chosen characteristics become the permanent's own
    // (its copiable values, 707.2); the "as this enters" ability is spent.
    if let EnterChoiceKind::Becomes { options } = kind {
        let obj = s
            .object_mut(object)
            .ok_or(InvalidAction::NoSuchObject(object))?;
        let chosen = option.filter(|i| *i < options as usize).and_then(|i| {
            obj.card.abilities.iter().find_map(|a| match a {
                Ability::Static(st) => match st.as_enters() {
                    StaticAbility::AsEntersBecomes { options, .. } => options.get(i).cloned(),
                    _ => None,
                },
                _ => None,
            })
        });
        let Some(c) = chosen else {
            return Err(bad(crate::i18n::msg!(
                "errors-choose-option-range",
                max = options.saturating_sub(1)
            )));
        };
        // Rule 400.7: anywhere else it's the printed card again.
        if obj.original_card.is_none() {
            obj.original_card = Some(obj.card.clone());
        }
        let card = std::sync::Arc::make_mut(&mut obj.card);
        // Rule 708.11: one that also applies as it's turned face up stays,
        // to apply then; this pass has made its choice.
        card.abilities
            .retain(|a| !matches!(a, Ability::Static(StaticAbility::AsEntersBecomes { .. })));
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.becomes_chosen = true;
        }
        let obj = s.object_mut(object).expect("exists");
        let card = std::sync::Arc::make_mut(&mut obj.card);
        if let Some((p, t)) = c.set_base_pt {
            card.power = Some(p);
            card.toughness = Some(t);
        }
        for t in &c.add_types {
            if !card.types.contains(t) {
                card.types.push(*t);
            }
        }
        for st in &c.add_subtypes {
            if !card.subtypes.contains(st) {
                card.subtypes.push(st.clone());
            }
        }
        card.abilities.extend(c.add_abilities.iter().cloned());
        crate::mechanics::merge::became_a_copy(obj);
        s.log(msg!(
            "log-becomes-option",
            card = s.name_arg(object),
            option = option.unwrap_or(0)
        ));
        return Ok(());
    }
    let color = option.and_then(|i| crate::mana::Color::ALL.get(i).copied());
    // Rule 614.12a: a choice among listed answers (or every card type /
    // basic land type) must be one of them.
    let own = entry_abilities(s, object);
    let among = s
        .object(object)
        .map(|o| {
            own.iter().find_map(|a| match a {
                Ability::Static(StaticAbility::AsEntersChoose {
                    kind: k,
                    among,
                    among_opponents_hands,
                    ..
                }) if *k == kind => Some(if *among_opponents_hands {
                    // The cards revealed as it entered, still in the hands.
                    let revealed: Vec<ObjectId> = s
                        .opponents(o.controller)
                        .into_iter()
                        .flat_map(|p| s.player(p).hand.clone())
                        .collect();
                    names_among(s, &revealed, kind)
                } else {
                    enter_choice_options(o, kind, among)
                }),
                Ability::Static(StaticAbility::AsEntersChooseSharedCardType { of })
                    if kind == EnterChoiceKind::CardType =>
                {
                    Some(shared_card_types(s, object, of))
                }
                _ => None,
            })
        })
        .unwrap_or_default()
        .unwrap_or_default();
    let unlisted = match (&name, kind, color) {
        (Some(n), ..) => !among.iter().any(|a| a.eq_ignore_ascii_case(n.trim())),
        (None, EnterChoiceKind::Color, Some(c)) => !c.is_named_among(&among),
        _ => false,
    };
    if !among.is_empty() && unlisted {
        let names: Vec<String> = among
            .iter()
            .map(|a| {
                if matches!(
                    kind,
                    EnterChoiceKind::CardName
                        | EnterChoiceKind::NonlandCardName
                        | EnterChoiceKind::LandCardName
                        | EnterChoiceKind::CreatureCardName
                        | EnterChoiceKind::ArtifactCardName
                        | EnterChoiceKind::NonbasicLandCardName
                        | EnterChoiceKind::NotBasicLandCardName
                        | EnterChoiceKind::SecondCardName
                        | EnterChoiceKind::NonartifactNonlandCardName
                        | EnterChoiceKind::NoncreatureNonlandCardName
                ) {
                    crate::i18n::card_name(a)
                } else {
                    crate::i18n::subtype(a)
                }
            })
            .collect();
        return Err(bad(crate::i18n::msg!(
            "errors-choose-one-of",
            options = crate::queries::describe::or_list(&names)
        )));
    }
    // Rule 201.4: a card name, judged before the object changes.
    let card_name = match (&name, kind.is_card_name()) {
        (Some(n), true) => Some(chosen_card_name(s, &kind, n)?),
        _ => None,
    };
    // Rule 607.2d: "two abilities from among ..." has an option for each
    // combination; an anchor word is one of two (614.12c).
    let options = s
        .object(object)
        .and_then(|o| o.card.abilities_to_choose())
        .map_or(2, <[_]>::len);
    let Some(obj) = s.object_mut(object) else {
        return Err(InvalidAction::NoSuchObject(object));
    };
    match (kind, name, color) {
        // Rule 205.2a: a card type.
        (EnterChoiceKind::CardType, Some(n), _) => {
            let Some(t) = crate::card::CardType::named(&n) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-card-type",
                    name = n.as_str()
                )));
            };
            obj.chosen_card_type = Some(t);
        }
        // Rule 305.6: one of the five basic land types.
        (EnterChoiceKind::BasicLandType, Some(n), _) => {
            let Some(t) = ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                .into_iter()
                .find(|t| t.eq_ignore_ascii_case(n.trim()))
            else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-basic-land-type",
                    name = n.as_str()
                )));
            };
            obj.chosen_creature_type = Some(t.to_string());
        }
        // Rule 205.3i: any land type.
        (EnterChoiceKind::LandType, Some(n), _) => {
            let Some(t) = crate::subtypes::land_type_named(&n) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-land-type",
                    name = n.as_str()
                )));
            };
            obj.chosen_creature_type = Some(t.to_string());
        }
        (EnterChoiceKind::SecondBasicLandType, Some(n), _) => {
            let Some(t) = crate::subtypes::land_type_named(&n).filter(|t| {
                crate::subtypes::basic_land_mana(t).is_some()
                    && obj.chosen_creature_type.as_deref() != Some(*t)
            }) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-other-basic-land-type",
                    name = n.as_str()
                )));
            };
            obj.second_chosen_type = Some(t.to_string());
        }
        // Rule 205.3j: one of the planeswalker types.
        (EnterChoiceKind::PlaneswalkerType, Some(n), _) => {
            let Some(t) = crate::subtypes::planeswalker_type_named(&n) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-planeswalker-type",
                    name = n.as_str()
                )));
            };
            obj.chosen_creature_type = Some(t.to_string());
        }
        // Rule 205.3e: exactly one existing creature type.
        (EnterChoiceKind::CreatureType, Some(n), _) => {
            let Some(t) = crate::subtypes::creature_type_named(&n) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-creature-type-quoted",
                    name = n.as_str()
                )));
            };
            obj.chosen_creature_type = Some(t.to_string());
        }
        (
            EnterChoiceKind::CardName
            | EnterChoiceKind::NonlandCardName
            | EnterChoiceKind::LandCardName
            | EnterChoiceKind::CreatureCardName
            | EnterChoiceKind::ArtifactCardName
            | EnterChoiceKind::NonbasicLandCardName
            | EnterChoiceKind::NotBasicLandCardName
            | EnterChoiceKind::NonartifactNonlandCardName
            | EnterChoiceKind::NoncreatureNonlandCardName,
            Some(_),
            _,
        ) => obj
            .earlier_chosen_names
            .extend(std::mem::replace(&mut obj.chosen_name, card_name)),
        (EnterChoiceKind::SecondCardName, Some(_), _) => obj.second_chosen_name = card_name,
        // Rule 105.4: one of the five colors (an index into `Color::ALL`).
        (EnterChoiceKind::Color, _, Some(c)) => obj.chosen_color = Some(c),
        (EnterChoiceKind::Color, ..) => {
            return Err(bad(crate::i18n::msg!("errors-choose-color-index")));
        }
        // Rule 105.1: "two colors" are two different ones.
        (EnterChoiceKind::SecondColor, _, Some(c)) if obj.chosen_color != Some(c) => {
            obj.second_chosen_color = Some(c)
        }
        (EnterChoiceKind::SecondColor, ..) => {
            return Err(bad(crate::i18n::msg!("errors-choose-another-color")));
        }
        (EnterChoiceKind::AnchorWord, _, _) if option.is_some_and(|i| i < options) => {
            obj.chosen_anchor = option;
        }
        (EnterChoiceKind::AnchorWord, ..) if options != 2 => {
            return Err(bad(crate::i18n::msg!(
                "errors-choose-0-to-max",
                max = options - 1
            )));
        }
        (EnterChoiceKind::AnchorWord, ..) => {
            return Err(bad(crate::i18n::msg!("errors-choose-0-or-1")));
        }
        _ => return Err(bad(crate::i18n::msg!("errors-choose-non-empty-name"))),
    }
    // What was chosen, as `log-chooses-for` selects its words.
    let what = match kind {
        EnterChoiceKind::CreatureType => "creature-type",
        EnterChoiceKind::CardType => "card-type",
        EnterChoiceKind::BasicLandType | EnterChoiceKind::SecondBasicLandType => "basic-land-type",
        EnterChoiceKind::LandType => "land-type",
        EnterChoiceKind::PlaneswalkerType => "planeswalker-type",
        EnterChoiceKind::Color | EnterChoiceKind::SecondColor => "color",
        EnterChoiceKind::CardName => "card-name",
        EnterChoiceKind::NonlandCardName => "nonland-card-name",
        EnterChoiceKind::LandCardName => "land-card-name",
        EnterChoiceKind::CreatureCardName => "creature-card-name",
        EnterChoiceKind::ArtifactCardName => "artifact-card-name",
        EnterChoiceKind::NonbasicLandCardName => "nonbasic-land-card-name",
        EnterChoiceKind::NotBasicLandCardName | EnterChoiceKind::SecondCardName => {
            "not-basic-land-card-name"
        }
        EnterChoiceKind::NonartifactNonlandCardName => "nonartifact-nonland-card-name",
        EnterChoiceKind::NoncreatureNonlandCardName => "noncreature-nonland-card-name",
        EnterChoiceKind::AnchorWord => "mode",
        EnterChoiceKind::PayLifeOrEnterTapped(_)
        | EnterChoiceKind::Becomes { .. }
        | EnterChoiceKind::PayAnyLife
        | EnterChoiceKind::PayLifeUpTo { .. }
        | EnterChoiceKind::BeholdOrEnterTapped
        | EnterChoiceKind::MayEnterTapped
        | EnterChoiceKind::Riot
        | EnterChoiceKind::Tribute(_)
        | EnterChoiceKind::Unleash
        | EnterChoiceKind::AttackTarget
        | EnterChoiceKind::Counter
        | EnterChoiceKind::Player
        | EnterChoiceKind::Opponent
        | EnterChoiceKind::SecretOpponent
        | EnterChoiceKind::Number { .. }
        | EnterChoiceKind::WordOfEachPlayer
        | EnterChoiceKind::OddOrEven
        | EnterChoiceKind::Direction => {
            unreachable!("answered above")
        }
    };
    s.log(msg!(
        "log-chooses-for",
        player = s.player_arg(s.object(object).unwrap().controller),
        what = what,
        card = s.name_arg(object)
    ));
    Ok(())
}

/// Rule 119.4: the most life `player` may pay for this as-enters choice: what
/// they have, and no more than the choice allows.
pub(crate) fn most_life_to_pay(s: &GameState, player: PlayerId, kind: EnterChoiceKind) -> u32 {
    let life = s.player(player).life.max(0) as u32;
    match kind {
        EnterChoiceKind::PayLifeUpTo { max } => life.min(max),
        _ => life,
    }
}

/// Rule 616.1b: the effects changing whose control a creature enters under
/// ("if a creature would enter under an opponent's control, it enters
/// under your control instead") are applied first, before those modifying
/// how it enters, which then see its new controller. Among several, the
/// controller it would have entered under chooses the order (616.1b, then
/// 616.1e's default and override, `replacement::apply_all`); each applies
/// once (614.5), so the last one applied decides.
fn entering_controller(s: &mut GameState, id: ObjectId, controller: PlayerId) -> PlayerId {
    let changes =
        |s: &GameState| -> Vec<(ObjectId, u64, PlayerId, usize, crate::target::ObjectFilter)> {
            replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Enters { .. }))
                .into_iter()
                .filter_map(|(src, index, st)| match st {
                    StaticAbility::Replace {
                        event: ProposedEvent::Enters { what },
                        instead: Instead::EntersUnderYourControl,
                    } => Some((src.id, src.timestamp, src.controller, index, what)),
                    _ => None,
                })
                .collect()
        };
    if changes(s).is_empty() {
        return controller;
    }
    // Rules 614.12 / 111.2: judged as the permanent it would be, under the
    // control it would enter with (a token being created too: "each token
    // that would be created under an opponent's control").
    let entering = |s: &GameState, to: PlayerId| {
        let mut probe = s.clone();
        if let Some(o) = probe.object_mut(id) {
            o.controller = to;
        }
        probe
    };
    let mut to = controller;
    replacement::apply_all(
        s,
        &mut to,
        controller,
        Target::Object(id),
        |s, _| msg!("replacement-event-enters", card = s.name_arg(id)),
        |s, to| {
            let probe = entering(s, *to);
            changes(s)
                .into_iter()
                .filter(|(src, _, p, _, what)| {
                    p != to
                        && crate::engine::targets::matches_ignoring_zone(
                            &probe,
                            what,
                            id,
                            Asker::new(*p, Some(*src)),
                        )
                })
                .map(|(src, timestamp, p, index, _)| {
                    Applicable::new(
                        EffectId::Static(src, index),
                        timestamp,
                        msg!(
                            "replacement-label-enters-under-control",
                            player = s.player_arg(p)
                        ),
                        p,
                    )
                })
                .collect()
        },
        |s, to, p| {
            s.log(msg!(
                "log-enters-under-control",
                card = s.name_arg(id),
                player = s.player_arg(p)
            ));
            *to = p;
        },
    );
    to
}

/// Rules 614.1a / 614.12: where `id`, about to enter the battlefield under
/// `controller`'s control, goes instead by an "if [filter] would enter,
/// [exile it / its owner shuffles it into their library] instead" effect
/// (`Instead::Exile`, `Instead::ShuffleIntoLibrary`), or `None` if it does
/// enter. Which effects apply is judged on the permanent as it would exist
/// on the battlefield (614.12): a copy of the state with it there, under the
/// control it would enter with (616.1b comes first), face down if it would
/// enter face down (708.3), a token if it's a copy of a permanent spell
/// (111.13), with the effects that say it "is" something as it enters
/// (611.2e). Rule 616.1: once one has sent it elsewhere, the others no
/// longer apply. The permanent's own such effect ("if this creature would
/// enter and it wasn't cast, exile it instead") counts if it would have it
/// there.
fn instead_of_entering(
    s: &mut GameState,
    id: ObjectId,
    controller: PlayerId,
) -> Option<(Zone, PlayerId)> {
    goes_instead(s, id, controller, None)
}

/// The same for a permanent that became a copy as it enters: which effects
/// apply is judged again on what it became (rules 614.12, 616.1c). Those of
/// permanents entering with it aren't there yet.
pub(crate) fn copy_goes_instead(
    s: &mut GameState,
    entering: &EnteringChoice,
) -> Option<(Zone, PlayerId)> {
    let controller = s
        .object(entering.object)
        .filter(|o| o.original_card.is_some())
        .map(|o| o.controller)?;
    goes_instead(s, entering.object, controller, Some(&entering.entered_with))
}

/// Where it goes, and who controls the effect that sends it there. `there`:
/// `id` is where it would enter already, with these.
fn goes_instead(
    s: &mut GameState,
    id: ObjectId,
    controller: PlayerId,
    there: Option<&[ObjectId]>,
) -> Option<(Zone, PlayerId)> {
    let owner = s.object(id)?.owner;
    let effects: Vec<(ObjectId, usize, crate::target::ObjectFilter, Zone)> =
        replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Enters { .. }))
            .into_iter()
            .filter_map(|(src, index, st)| {
                let StaticAbility::Replace {
                    event: ProposedEvent::Enters { what },
                    instead,
                } = st
                else {
                    return None;
                };
                // Those of permanents entering with it aren't there yet.
                if there.is_some_and(|with| src.id == id || with.contains(&src.id)) {
                    return None;
                }
                let to = match instead {
                    Instead::Exile => Zone::Exile,
                    Instead::ShuffleIntoLibrary => Zone::Library(owner),
                    _ => return None,
                };
                Some((src.id, index, what, to))
            })
            .collect();
    // Whether the card has one of its own, whatever it would have there.
    let has_own = s.object(id).is_some_and(|o| {
        o.card
            .abilities
            .iter()
            .any(|a| own_entry_exile(a).is_some())
    });
    if effects.is_empty() && !has_own {
        return None;
    }
    let probe = match there {
        Some(_) => s.clone(),
        None => entering_probe(s, id, controller),
    };
    let abilities = has_own.then(|| entry_abilities(&probe, id));
    let own = abilities
        .iter()
        .flatten()
        .enumerate()
        .filter(|(_, ability)| {
            own_entry_exile(ability).is_some_and(|condition| {
                let controller = probe.object(id).map_or(controller, |o| o.controller);
                condition.is_none_or(|c| {
                    crate::engine::resolve::condition_holds(&probe, c, controller, Some(id), false)
                })
            })
        })
        .map(|(index, _)| (id, index, Zone::Exile));
    let applicable: Vec<(ObjectId, usize, Zone)> = effects
        .into_iter()
        .filter(|(src, _, what, _)| {
            let chooser = probe.object(*src).map_or(controller, |o| o.controller);
            crate::engine::targets::object_matches(
                &probe,
                what,
                id,
                Asker::new(chooser, Some(*src)),
            )
        })
        .map(|(src, index, _, to)| (src, index, to))
        .chain(own)
        .collect();
    if applicable.is_empty() {
        return None;
    }
    let mut goes: Option<(Zone, PlayerId)> = None;
    replacement::apply_all(
        s,
        &mut goes,
        controller,
        Target::Object(id),
        |s, _| msg!("replacement-event-would-enter", card = s.name_arg(id)),
        |s, goes| {
            if goes.is_some() {
                return vec![];
            }
            applicable
                .iter()
                .filter_map(|(src, index, to)| {
                    s.object(*src)
                        .map(|o| Applicable::of_static(o, *index, (*to, o.controller)))
                })
                .collect()
        },
        |s, goes, to| {
            let card = s.name_arg(id);
            s.log(match to.0 {
                Zone::Exile => msg!("log-exiled-instead-of-entering", card = card),
                _ => msg!("log-shuffled-instead", card = card),
            });
            *goes = Some(to);
        },
    );
    goes
}

/// Rule 614.12: whether `ability` is a permanent's "if this would enter,
/// exile it instead", which affects only itself; with its "if", if it has
/// one.
fn own_entry_exile(ability: &Ability) -> Option<Option<&crate::effect::Condition>> {
    let exiles = |st: &StaticAbility| {
        matches!(
            st,
            StaticAbility::Replace {
                event: ProposedEvent::Enters { what },
                instead: Instead::Exile,
            } if what.is_only_itself()
        )
    };
    match ability {
        Ability::Static(StaticAbility::Conditional { condition, ability }) if exiles(ability) => {
            Some(Some(condition))
        }
        Ability::Static(st) if exiles(st) => Some(None),
        _ => None,
    }
}

/// A copy of the state with `id` on the battlefield as it would enter it
/// (rule 614.12), for judging which replacement effects apply to its
/// entering.
fn entering_probe(s: &GameState, id: ObjectId, controller: PlayerId) -> GameState {
    let mut p = s.clone();
    let Some(from) = p.object(id).map(|o| o.zone) else {
        return p;
    };
    remove_from_zone_list(&mut p, id, from);
    if let Some(o) = p.object_mut(id) {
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
        o.entered_from = Some(from);
    }
    p.battlefield.push(id);
    if p.is_creature(id) || p.object(id).is_some_and(|o| o.card.is_token) {
        let to = entering_controller(&mut p, id, controller);
        if let Some(o) = p.object_mut(id) {
            o.controller = to;
        }
    }
    let with: Vec<crate::effect::CharacteristicChanges> = p
        .entering_with
        .iter()
        .filter(|(o, _)| *o == id)
        .map(|(_, c)| c.clone())
        .collect();
    for changes in with {
        let timestamp = p.next_timestamp;
        p.next_timestamp += 1;
        p.continuous_effects.push(crate::state::ContinuousEffect {
            origin: p.resolving_origin(),
            kind: ContinuousEffectKind::Characteristics(changes),
            affected: vec![id],
            duration: Duration::Permanent,
            timestamp,
            key: None,
        });
    }
    p
}

/// Rule 111.2 / 111.10: creates a token on the battlefield. An Aura token
/// is attached to what its controller chooses as it enters (303.4f), and
/// isn't created with nothing it could enchant (303.4g).
/// `counters`: the counters it enters with (rule 122.6a).
pub(crate) fn create_token(
    s: &mut GameState,
    token: CardDefinition,
    controller: PlayerId,
    tapped: bool,
    counters: Vec<(CounterKind, u32)>,
) -> Option<ObjectId> {
    create_token_carrying(s, token, controller, None, tapped, counters, None)
}

/// Rules 303.4f / 111.2: creates a token on the battlefield attached to
/// `host` ("create a [Role] token attached to [object]", or a player,
/// 702.5d): the effect names what it enchants, so nobody chooses. Rule
/// 303.4i: an Aura token that can't legally enchant `host` (or with `host`
/// gone from the battlefield) isn't created; an Equipment enters attached
/// if it can equip it (301.5e), unattached otherwise, as anything else does
/// (303.4h).
pub(crate) fn create_token_attached(
    s: &mut GameState,
    token: CardDefinition,
    controller: PlayerId,
    tapped: bool,
    counters: Vec<(CounterKind, u32)>,
    host: Target,
) -> Option<ObjectId> {
    create_token_carrying(s, token, controller, None, tapped, counters, Some(host))
}

/// Creates a token; with `spell`, the token a copy of a permanent spell
/// becomes as it resolves (rule 707.10f), which that copy ceases to be:
/// effects on the spell apply to the permanent (rule 400.7a), from before
/// it enters.
fn create_token_carrying(
    s: &mut GameState,
    token: CardDefinition,
    controller: PlayerId,
    spell: Option<ObjectId>,
    tapped: bool,
    counters: Vec<(CounterKind, u32)>,
    attach: Option<Target>,
) -> Option<ObjectId> {
    // Rule 709.5d: a copy of a Room spell that was itself cast (707.12)
    // enters with the door of the half cast unlocked.
    let unlocked: Vec<_> = spell
        .and_then(|sp| s.object(sp))
        .filter(|o| o.cast)
        .and_then(|o| crate::mechanics::room::cast_half(&o.card))
        .into_iter()
        .collect();
    let from_spell = spell.and_then(|sp| s.object(sp)).cloned();
    let id = s.new_object(token.clone(), controller, Zone::Battlefield);
    // Rule 110.5b: "create a tapped token"; 122.6a: "a token that enters
    // with N counters on it".
    if let Some(o) = s.object_mut(id) {
        o.put_onto_battlefield_tapped = tapped;
        o.put_onto_battlefield_with = counters;
        o.unlocked = unlocked;
        // Rules 608.3f / 111.13: a spell's copy becomes a token as it's put
        // onto the battlefield from the stack; it isn't created.
        o.entered_from = spell.map(|_| Zone::Stack);
        if let Some(old) = &from_spell {
            // Rules 707.10 / 107.3m / 702.33d: the copy's X and the choices
            // for its costs (copied from the original spell, or made as it
            // was cast itself, 707.12) are the permanent's: "enters with X
            // counters", "if it was kicked".
            remember_the_spell(o, old);
            o.kicked = old.kicked;
            o.kicked_with = old.kicked_with;
            // Rules 702.103b-c: a copy of a bestowed Aura spell becomes a
            // bestowed Aura.
            o.bestowed = old.bestowed;
            // Rules 608.3f / 603.6a: the spell became it: it entered from
            // the stack, and wasn't created (111.13).
            o.entered_from = Some(Zone::Stack);
        }
    }
    // Rule 111.5: a token that a rule or effect says can't enter the
    // battlefield (614.17d) isn't created, nor one that would be a copy of
    // an instant or sorcery card (400.4a).
    if !token.is_permanent_card() || s.cant_enter_battlefield(id) {
        s.objects.remove(&id);
        forget_effects_on(s, id);
        if let Some(spell) = spell {
            remove_object(s, spell);
        }
        s.log(msg!("log-cant-enter", card = Arg::name(token.name.clone())));
        return None;
    }
    // Rule 303.4i: an Aura token "attached to" something it can't legally
    // enchant (protection included, 702.16c), or to something no longer on
    // the battlefield, isn't created. Rule 303.4f: one entering without
    // being told what it enchants is attached to what its controller
    // chooses as it enters (`Decision::ChooseEnchanted`); 303.4g: with
    // nothing legal to enchant, it isn't created. Rule 301.5e: an
    // Equipment that can't equip it enters unattached.
    let named = attach.is_some();
    // Rule 702.5d: one that enchants players, to a player.
    let attach_player = match attach {
        Some(Target::Player(p)) => player_candidates(s, id, controller)
            .contains(&p)
            .then_some(p),
        _ => None,
    };
    let attach = match attach {
        Some(Target::Object(host)) => Some(host),
        _ => None,
    };
    let attach =
        attach.filter(|host| *host != id && s.object(*host).is_some_and(|o| o.is_on_battlefield()));
    let is_aura = token.enchant_filter().is_some();
    let attach = if is_aura {
        attach.filter(|host| {
            crate::engine::targets::can_enchant(s, id, *host, controller)
                && !crate::engine::targets::protected_from(s, *host, Some(id))
        })
    } else if spell.is_some() || s.object(id).is_some_and(|o| o.bestowed) {
        // Rules 702.103b-c: a copy of a spell with something to enter
        // attached to was a bestowed Aura, which has enchant creature (a
        // token copy of a bestowed creature isn't one, 303.4h).
        attach.filter(|host| {
            s.is_creature(*host) && !crate::engine::targets::protected_from(s, *host, Some(id))
        })
    } else {
        attach.filter(|host| crate::engine::targets::can_attach(s, id, *host, controller, false))
    };
    let enchants_player = token.enchant_player().is_some();
    // Rule 608.3c: a copy of an Aura spell enchants the player it targeted.
    let choose_enchanted = !named && (is_aura || (enchants_player && spell.is_none()));
    if (named && is_aura && attach.is_none())
        || (named && enchants_player && attach_player.is_none())
        || (choose_enchanted && !could_enchant(s, id, controller, &[]))
    {
        s.objects.remove(&id);
        forget_effects_on(s, id);
        if let Some(spell) = spell {
            remove_object(s, spell);
        }
        s.log(msg!(
            "log-token-nothing-to-enchant",
            card = Arg::name(token.name.clone())
        ));
        return None;
    }
    if let Some(spell) = spell {
        carry_to_permanent(s, spell, id);
        // Rule 110.2b: and so is who controls it without them.
        let base = s.object(spell).and_then(|o| o.base_controller);
        if let Some(o) = s.object_mut(id) {
            o.base_controller = base;
        }
        remove_object(s, spell);
    }
    // Rule 616.1b: "enters / is created under [a player]'s control
    // instead" (a creature, or any token being created).
    {
        let to = entering_controller(s, id, controller);
        s.object_mut(id).unwrap().controller = to;
    }
    // Rules 614.1a / 614.12: "if [filter] would enter, exile it instead":
    // the token is created in exile, where it ceases to exist (111.7), or
    // wherever else it goes instead.
    let entering_as = s.object(id).map_or(controller, |o| o.controller);
    if let Some((to, by)) = instead_of_entering(s, id, entering_as) {
        if let Some(o) = s.object_mut(id) {
            o.zone = to;
            o.controller = o.owner;
        }
        push_to_zone_list(s, id, to, true);
        // Rule 701.24d.
        if let Zone::Library(p) = to {
            shuffle_library_because(s, p, Some(by));
        }
        return Some(id);
    }
    s.battlefield.push(id);
    s.log(msg!(
        "log-creates-token",
        player = s.player_arg(controller),
        token = crate::i18n::token_kind(&token),
        id = id.to_string()
    ));
    if let Some(host) = attach {
        attach_entering_aura(s, id, host);
    }
    if let Some(player) = attach_player {
        attach_to_player(s, id, player);
    }
    enter_battlefield(s, id, choose_enchanted);
    Some(id)
}

/// The replacement effects that would modify `id` being put into a
/// graveyard (`to`), of the optional ones those `chosen`; none once it is
/// headed elsewhere.
type GraveyardReplacement = (Instead, ObjectId, PlayerId);

fn graveyard_replacements(
    s: &GameState,
    id: ObjectId,
    to: Zone,
    chosen: &[EffectId],
) -> Vec<Applicable<GraveyardReplacement>> {
    let Zone::Graveyard(_) = to else {
        return vec![];
    };
    let Some(obj) = s.object(id) else {
        return vec![];
    };
    let mut out = vec![];
    // Rule 122.1h: one or more finality counters create a single
    // replacement effect: "If this permanent would be put into a graveyard
    // from the battlefield, exile it instead."
    let finality = crate::object::CounterKind::finality();
    if obj.is_on_battlefield() && obj.counter(&finality) > 0 {
        out.push(Applicable {
            id: EffectId::Finality(id),
            timestamp: obj.counter_timestamp(&finality),
            label: msg!("replacement-label-finality-counter"),
            kind: (Instead::Exile, id, obj.controller),
            side_effects: false,
        });
    }
    for (src, index, instead) in graveyard_statics(s, id) {
        // Rules 614.1a / 616.1: "you may [...] instead" applies only as its
        // controller chose.
        let instead = match instead {
            Instead::Optional(inner) => {
                if !chosen.contains(&EffectId::Static(src.id, index)) {
                    continue;
                }
                *inner
            }
            other => other,
        };
        // Revealing the card (701.20a) is more than changing the event.
        let reveals = matches!(instead, Instead::Reveal(_));
        out.push(
            Applicable::of_static(src, index, (instead, src.id, src.controller))
                .with_side_effects(reveals),
        );
    }
    out
}

/// The outcome of a zone change headed for a graveyard, as replacement
/// effects make it: where it goes (zone, the bottom of a library, the
/// player whose library is shuffled and the replacement's controller), what
/// it's exiled with (rule 614.14), the counters it's exiled with (122.6).
type ExiledWith = Option<(ObjectId, PlayerId, Option<Box<crate::effect::Effect>>)>;
type GraveyardOutcome = (
    (Zone, bool, Option<(PlayerId, PlayerId)>),
    ExiledWith,
    Vec<(CounterKind, u32)>,
);

/// What follows a permanent going elsewhere than to a graveyard
/// (`Instead::Then`): the effect, its source and controller.
type ThenFollows = Vec<(Box<crate::effect::Effect>, ObjectId, PlayerId)>;

/// Whether `instead` is a replacement of being put into a graveyard this
/// engine follows (`apply_graveyard_instead`).
fn graveyard_instead_supported(instead: &Instead) -> bool {
    match instead {
        Instead::Exile
        | Instead::ExileWithCounters(_)
        | Instead::ShuffleIntoLibrary
        | Instead::PutOnTopOfLibrary
        | Instead::PutOnBottomOfLibrary
        | Instead::ReturnToHand
        | Instead::ExileWithSource(_) => true,
        Instead::Optional(inner) | Instead::Reveal(inner) | Instead::Then(inner, _) => {
            graveyard_instead_supported(inner)
        }
        _ => false,
    }
}

/// The static abilities replacing `id` being put into a graveyard (rule
/// 614.1a): each with its source, its index among the source's abilities
/// and what happens instead. Rules 614.4 / 603.2c: a permanent leaving at
/// the same time as others still has the abilities it had before the
/// first of them left (a granted "if this permanent would be put into a
/// graveyard" whose granting permanent left first, Pulmonic Sliver's
/// ruling).
fn graveyard_statics(s: &GameState, id: ObjectId) -> Vec<(&GameObject, usize, Instead)> {
    let mut statics = replacement::static_replacements(s, Some(id), |e| {
        matches!(e, ProposedEvent::PutIntoGraveyard { .. })
    });
    if let Some(obj) = s.object(id).filter(|o| o.is_on_battlefield())
        && let Some(before) = crate::engine::history::as_before_departures(s, id)
    {
        for (i, a) in before.abilities.iter().enumerate() {
            if let Ability::Static(st @ StaticAbility::Replace { .. }) = a
                && !statics.iter().any(|(src, j, _)| src.id == id && *j == i)
            {
                statics.push((obj, i, st.clone()));
            }
        }
    }
    statics
        .into_iter()
        .filter_map(|(src, index, st)| match st {
            StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard { what },
                instead,
            } if graveyard_instead_supported(&instead)
                // Rules 614.1a / 700.4: judged where the object is, by the
                // filter's zone: "if [a creature] would die" is about a
                // permanent (not a card discarded from a hand); "from
                // anywhere" is a filter of any zone.
                && crate::engine::targets::object_matches(
                    s,
                    &what,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                ) =>
            {
                Some((src, index, instead))
            }
            _ => None,
        })
        .collect()
}

/// Rules 614.1a / 616.1: of the optional replacements ("you may [...]
/// instead") that would apply to `id` being put into a graveyard, those the
/// controller of each (the effect's "you") chooses to apply, asked before
/// the action.
fn optional_replacements_chosen(s: &mut GameState, id: ObjectId) -> Vec<EffectId> {
    let found: Vec<(EffectId, PlayerId, Instead)> = graveyard_statics(s, id)
        .into_iter()
        .filter_map(|(src, index, instead)| match instead {
            Instead::Optional(inner) => {
                Some((EffectId::Static(src.id, index), src.controller, *inner))
            }
            _ => None,
        })
        .collect();
    let mut chosen = vec![];
    for (effect, player, inner) in found {
        let name = s
            .characteristics_arc(id)
            .map_or_else(String::new, |c| c.name.clone());
        let question = Decision::OptionalReplacement {
            player,
            object: id,
            name: name.clone(),
            instead: Box::new(inner),
        };
        let answer = ask(s, question, Shown::BeforeTheAction, |_, answer| {
            crate::engine::ask::yes_or_no(answer)
        });
        let Some(applies) = answer else {
            continue;
        };
        let (player, card) = (s.player_arg(player), crate::i18n::Arg::name(&name));
        s.log(match applies {
            true => msg!(
                "log-optional-replacement-applied",
                player = player,
                card = card
            ),
            false => msg!(
                "log-optional-replacement-declined",
                player = player,
                card = card
            ),
        });
        if applies {
            chosen.push(effect);
        }
    }
    chosen
}

/// Rule 614.1a: `id`, owned by `owner`, would be put into a graveyard;
/// `instead` (from `src`, controlled by `controller`) sends it elsewhere.
fn apply_graveyard_instead(
    s: &mut GameState,
    id: ObjectId,
    owner: PlayerId,
    dest: &mut GraveyardOutcome,
    follows: &mut ThenFollows,
    (instead, src, controller): (Instead, ObjectId, PlayerId),
) {
    match instead {
        Instead::Exile => {
            s.log(msg!("log-exiled-instead", card = s.name_arg(id)));
            *dest = ((Zone::Exile, false, None), None, vec![]);
        }
        // Rule 614.14: exiled "with" the source, for its linked ability.
        Instead::ExileWithSource(then) => {
            s.log(msg!("log-exiled-instead", card = s.name_arg(id)));
            *dest = (
                (Zone::Exile, false, None),
                Some((src, controller, then)),
                vec![],
            );
        }
        // Rules 614.1a / 122.6: exiled with counters on it.
        Instead::ExileWithCounters(counters) => {
            s.log(msg!("log-exiled-instead", card = s.name_arg(id)));
            *dest = ((Zone::Exile, false, None), None, counters);
        }
        Instead::ShuffleIntoLibrary => {
            s.log(msg!("log-shuffled-instead", card = s.name_arg(id)));
            *dest = (
                (Zone::Library(owner), true, Some((owner, controller))),
                None,
                vec![],
            );
        }
        Instead::PutOnTopOfLibrary => {
            s.log(msg!("log-top-of-library-instead", card = s.name_arg(id)));
            *dest = ((Zone::Library(owner), false, None), None, vec![]);
        }
        Instead::PutOnBottomOfLibrary => {
            s.log(msg!("log-bottom-of-library-instead", card = s.name_arg(id)));
            *dest = ((Zone::Library(owner), true, None), None, vec![]);
        }
        Instead::ReturnToHand => {
            s.log(msg!("log-to-hand-instead", card = s.name_arg(id)));
            *dest = ((Zone::Hand(owner), false, None), None, vec![]);
        }
        // Rule 701.20a: revealed to every player where it is, as the
        // replacement applies (the new object it becomes is known to them,
        // 400.7: whoever saw it before it moved).
        Instead::Reveal(inner) => {
            s.log(msg!("log-revealed-instead", card = s.name_arg(id)));
            crate::visibility::show(s, &[id], None, crate::visibility::RevealEnds::Effect);
            apply_graveyard_instead(s, id, owner, dest, follows, (*inner, src, controller));
        }
        Instead::Then(inner, then) => {
            follows.push((then, src, controller));
            apply_graveyard_instead(s, id, owner, dest, follows, (*inner, src, controller));
        }
        // An optional one applies here only once chosen (its inner
        // replacement is what `graveyard_replacements` lists).
        _ => {}
    }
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

/// Rule 701.9a: discards a card from `player`'s hand to their graveyard.
/// `cause` is the controller of the spell or ability making the player
/// discard, for "if an opponent causes you to discard this card, put it
/// onto the battlefield instead" (614.1a).
/// Rule 701.9a: discards a card; returns the object it became.
pub(crate) fn discard(
    s: &mut GameState,
    player: PlayerId,
    id: ObjectId,
    cause: Option<PlayerId>,
) -> Option<ObjectId> {
    // Rule 101.2: "your opponents can't cause you to discard cards".
    if cause
        .or(s.resolving_controller())
        .is_some_and(|c| s.cant_cause(player, c, CausedAction::Discard, None))
    {
        return None;
    }
    s.log(msg!(
        "log-discards",
        player = s.player_arg(player),
        card = s.name_arg(id)
    ));
    // Rule 614.1a: "put it onto the battlefield instead", or another effect
    // instead ("... with two +1/+1 counters on it"), followed for the
    // replacement's controller with its source as "this" and the discarded
    // card as `Objects::Triggering`.
    let instead = replacement::static_replacements(s, Some(id), |e| {
        matches!(e, ProposedEvent::Discarded { .. })
    })
    .into_iter()
    .find_map(|(src, _, st)| match st {
        StaticAbility::Replace {
            event: ProposedEvent::Discarded { what, by_opponent },
            instead: instead @ (Instead::PutOntoBattlefield | Instead::Effect(_)),
        } if (!by_opponent || cause.is_some_and(|c| c != player))
            && crate::engine::targets::matches_ignoring_zone(
                s,
                &what,
                id,
                Asker::new(src.controller, Some(src.id)),
            ) =>
        {
            Some((src.controller, src.id, instead))
        }
        _ => None,
    });
    let new = if let Some((controller, source, instead)) = instead {
        match instead {
            Instead::Effect(effect) => {
                s.log(msg!("log-discard-replaced", card = s.name_arg(id)));
                let mut ctx = crate::state::ResolutionContext::new(controller, source);
                ctx.roles = crate::state::Roles::about(Target::Object(id));
                let ctx = crate::engine::resolve::execute_replacement(s, &effect, &ctx);
                // Rule 701.9a: the card is still discarded; the event
                // names what it became.
                ctx.last_moved.first().copied()
            }
            _ => {
                s.log(msg!("log-onto-battlefield-instead", card = s.name_arg(id)));
                move_to_battlefield(s, id, player, false)
            }
        }
    } else if let Some(new) = crate::mechanics::discarded_instead(s, player, id) {
        // Madness (702.35a): discarded, into exile.
        new
    } else {
        move_object(s, id, Zone::Graveyard(player))
    };
    if let Some(card) = new {
        let cause = cause.or(s.resolving_controller());
        triggers::fire(
            s,
            GameEvent::Discarded {
                player,
                card,
                cause,
            },
        );
    }
    new
}

/// Rule 701.9: `player` discards `id`, which an effect lets them put on top
/// of their library instead of into their graveyard (701.9c: unrevealed).
pub(crate) fn discard_to_library_top(
    s: &mut GameState,
    player: PlayerId,
    id: ObjectId,
) -> Option<ObjectId> {
    s.log(msg!(
        "log-discards-onto-library",
        player = s.player_arg(player)
    ));
    let new = move_object(s, id, Zone::Library(player));
    if let Some(card) = new {
        let cause = s.resolving_controller();
        triggers::fire(
            s,
            GameEvent::Discarded {
                player,
                card,
                cause,
            },
        );
    }
    new
}

/// Rules 707.2 / 707.9: turns `card` (the copied object's copiable values)
/// into the copy's, applying the copy effect's exceptions; `own` is what
/// the copying object really is. Returns the counters it enters or becomes
/// a copy with (707.9e-f). A flip card's other half gets the exceptions
/// too (110.5c's example).
pub(crate) fn copy_with_exceptions(
    card: &mut CardDefinition,
    own: &CardDefinition,
    except: &crate::ability::CopyExceptions,
) -> Vec<(CounterKind, u32)> {
    if let Some(flip) = &mut card.flip {
        half_with_exceptions(&mut flip.other_half, own, except);
        flip.other_half.is_token = false;
    }
    half_with_exceptions(card, own, except)
}

fn half_with_exceptions(
    card: &mut CardDefinition,
    own: &CardDefinition,
    except: &crate::ability::CopyExceptions,
) -> Vec<(CounterKind, u32)> {
    // Rule 707.9b: the exceptions modify the copied values.
    if let Some(name) = &except.name {
        card.name = name.clone();
    }
    let own_power_toughness = except
        .own_power_toughness
        .then(|| own.power.zip(own.toughness))
        .flatten();
    if let Some((p, t)) = except.power_toughness.or(own_power_toughness) {
        card.power = Some(p);
        card.toughness = Some(t);
        // Rule 707.9d: a P/T-defining ability isn't copied.
        card.abilities.retain(|a| {
            !matches!(
                a,
                Ability::Static(StaticAbility::CharacteristicPowerToughness { .. })
            )
        });
    }
    card.abilities.retain(|a| {
        !matches!(a, Ability::Keyword(k) if except.without_keywords.contains(k))
            && !except.without_keyword_abilities.iter().any(|k| k.is(a))
    });
    // Rule 707.9d: nor is an ability that defines a characteristic the
    // exceptions set (changeling, devoid).
    let defines_what_is_set = |subtype: &str| {
        except
            .set_types
            .as_ref()
            .is_some_and(|types| !crate::subtypes::corresponds_to(subtype, types))
            || except
                .set_subtypes
                .iter()
                .flatten()
                .any(|set| crate::subtypes::same_kind(set, subtype))
    };
    let colors_set = except.keep_color || except.set_colors.is_some();
    card.abilities.retain(|a| match a {
        // Every creature type (702.73a).
        Ability::Keyword(Keyword::Changeling) => !defines_what_is_set("Shapeshifter"),
        Ability::Static(StaticAbility::CharacteristicSubtypes(all)) => {
            !all.iter().any(|t| defines_what_is_set(t))
        }
        Ability::Keyword(Keyword::Devoid) => !colors_set,
        _ => true,
    });
    // Rule 205.1a: "it's a [types]" (not "in addition") replaces them.
    if let Some(types) = &except.set_types {
        // The subtypes of a card type it no longer has go with it.
        card.subtypes.retain(|t| {
            crate::subtypes::corresponds_to(t, types)
                || !crate::subtypes::corresponds_to(t, &card.types)
        });
        card.types = types.clone();
    }
    // Rule 205.1a: "it's a Demon" replaces the subtypes of that kind only.
    if let Some(subtypes) = &except.set_subtypes {
        crate::subtypes::set_subtypes(&mut card.subtypes, subtypes);
    }
    for t in &except.add_types {
        if !card.types.contains(t) {
            card.types.push(*t);
        }
    }
    // Rule 205.1a: with a card type go its subtypes, unless a type the
    // copy still has shares them.
    if except.set_types.is_some() {
        card.subtypes
            .retain(|t| crate::subtypes::corresponds_to(t, &card.types));
    }
    // Rule 205.4b: a gained supertype leaves the others.
    for t in &except.add_supertypes {
        if !card.supertypes.contains(t) {
            card.supertypes.push(*t);
        }
    }
    for sub in &except.add_subtypes {
        if !card.subtypes.contains(sub) {
            card.subtypes.push(sub.clone());
        }
    }
    // "And it isn't legendary" (707.9b).
    if except.not_legendary {
        card.supertypes
            .retain(|t| *t != crate::card::Supertype::Legendary);
    }
    // Rule 707.9c: "it doesn't copy that creature's color": the copy keeps
    // its own.
    if except.keep_color {
        card.colors = own.colors.clone();
    }
    // Rule 707.9b: "except that the copy is red".
    if let Some(colors) = &except.set_colors {
        card.colors = colors.clone();
    }
    // Rules 707.9b / 105.3: "red in addition to its other colors".
    for c in &except.add_colors {
        if !card.colors.contains(c) {
            card.colors.push(*c);
        }
    }
    // Rule 707.9b: "it has no mana cost".
    if except.no_mana_cost {
        card.mana_cost = None;
    }
    // Rules 707.9b / 306.5b: "it has starting loyalty N".
    if let Some(n) = except.starting_loyalty {
        card.loyalty = Some(n);
    }
    // Rule 707.9a: abilities the copy gains as part of the copying process
    // become part of its copiable values.
    card.abilities.extend(except.add_abilities.iter().cloned());
    // Rule 707.9f: those it gains only if the copy (without them) has the
    // characteristic.
    let gained: Vec<crate::ability::Ability> = except
        .add_abilities_if
        .iter()
        .filter(|(c, _)| match c {
            CopyCountersIf::CopyIs(t) => card.types.contains(t),
            CopyCountersIf::Always => true,
            CopyCountersIf::Copied(_) | CopyCountersIf::Embalmed => false,
        })
        .map(|(_, a)| a.clone())
        .collect();
    card.abilities.extend(gained);
    // Being a token isn't a copiable value (707.2, 111.1).
    card.is_token = own.is_token;
    // Rules 707.9e-f: additional counters, if the copy has the type (those
    // judged on the copied object: `copied_object_counters`).
    except
        .counters_if
        .iter()
        .filter(|(c, _, _)| match c {
            CopyCountersIf::CopyIs(t) => card.types.contains(t),
            CopyCountersIf::Always => true,
            CopyCountersIf::Copied(_) | CopyCountersIf::Embalmed => false,
        })
        .map(|(_, c, n)| (c.clone(), *n))
        .collect()
}

/// Rule 707.9b: the exceptions of a copy effect that apply only when their
/// condition holds (`CopyExceptions::except_if`), applied to `card` after
/// the others: "if this creature was embalmed" (702.128b) when `embalmed`,
/// "if you control that creature" judged on `copied` for `controller`.
/// Returns the additional counters they give.
pub(crate) fn conditional_exceptions(
    s: &GameState,
    card: &mut CardDefinition,
    own: &CardDefinition,
    except: &crate::ability::CopyExceptions,
    (copied, copy, controller): (ObjectId, ObjectId, PlayerId),
    embalmed: bool,
) -> Vec<(CounterKind, u32)> {
    let mut counters = vec![];
    for (condition, more) in &except.except_if {
        let holds = match condition {
            CopyCountersIf::CopyIs(t) => card.types.contains(t),
            CopyCountersIf::Always => true,
            CopyCountersIf::Embalmed => embalmed,
            CopyCountersIf::Copied(filter) => crate::engine::targets::matches_now_or_last_known(
                s,
                filter,
                copied,
                Asker::new(controller, Some(copy)),
            ),
        };
        if holds {
            counters.extend(copy_with_exceptions(card, own, more));
        }
    }
    counters
}

/// Rule 707.9e: a copy effect's additional counters whose condition is on
/// the copied object ("if you control that creature"), judged for
/// `controller` (the copy's) with the copy as "this".
pub(crate) fn copied_object_counters(
    s: &GameState,
    except: &crate::ability::CopyExceptions,
    copied: ObjectId,
    copy: ObjectId,
    controller: PlayerId,
) -> Vec<(CounterKind, u32)> {
    except
        .counters_if
        .iter()
        .filter(|(c, _, _)| match c {
            CopyCountersIf::Copied(filter) => crate::engine::targets::matches_now_or_last_known(
                s,
                filter,
                copied,
                Asker::new(controller, Some(copy)),
            ),
            CopyCountersIf::CopyIs(_) | CopyCountersIf::Always | CopyCountersIf::Embalmed => false,
        })
        .map(|(_, c, n)| (c.clone(), *n))
        // Rule 707.9e: "additional counters equal to the same number and
        // kinds of counters the copied permanent has on it" (as it is now
        // or, gone, as it last existed, 608.2h).
        .chain(
            except
                .copied_counters
                .then(|| {
                    s.object(copied)
                        .or_else(|| s.last_known.get(&copied).map(|o| &**o))
                        .map(|o| o.counters.clone())
                })
                .flatten()
                .into_iter()
                .flatten()
                .filter(|(_, n)| *n > 0),
        )
        .collect()
}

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
fn note_chosen_object(s: &mut GameState, object: ObjectId, chosen: ObjectId) {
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

/// Rules 114.1-114.3 / 114.2: an emblem is an object in the command zone
/// with the given abilities, owned and controlled by `player`; it never
/// leaves. Rule 114.5: it has no card type and isn't a permanent.
pub(crate) fn create_emblem(
    s: &mut GameState,
    player: PlayerId,
    name: &str,
    abilities: Vec<Ability>,
) -> ObjectId {
    let mut card = CardDefinition::artifact_token(name, &[]);
    card.types = vec![];
    card.abilities = abilities.into();
    // Rule 114.1: an emblem is not a token, so it doesn't cease to exist
    // outside the battlefield (704.5d).
    card.is_token = false;
    let id = s.new_object(card, player, Zone::Command);
    let origin = s.resolving_origin();
    if let Some(o) = s.object_mut(id) {
        o.origin = origin;
    }
    s.command.push(id);
    s.log(msg!(
        "log-gets-emblem",
        player = s.player_arg(player),
        id = id.to_string()
    ));
    id
}

/// Rules 113.1b / 611.2a: `player` has these abilities until end of turn (or
/// as long as what gave them says instead: `ContinuousEffect::duration`).
/// They're kept on an object in the command zone, like an emblem's (114.4),
/// which goes as the effect ends (`end_effects_where`). `about`: the objects
/// they say something of, if any (`SourceRelation::WhatItsAbout`).
pub(crate) fn grant_player_abilities(
    s: &mut GameState,
    player: PlayerId,
    abilities: Vec<Ability>,
    about: Vec<ObjectId>,
) -> ObjectId {
    // Named after what gave them, as their triggers and costs are.
    let origin = s.resolving_origin();
    let name = origin
        .as_ref()
        .map_or(crate::i18n::NAME_PLAYER_EFFECTS, |o| &o.name);
    let mut card = CardDefinition::artifact_token(name, &[]);
    card.types = vec![];
    // Recorded solutions name objects by number: these took none when they
    // were recorded, and an ability a player has did.
    let unnumbered = !about.is_empty()
        || matches!(
            &abilities[..],
            [Ability::Static(
                StaticAbility::AdditionalLand
                    | StaticAbility::ChoosesOpponentsBlocks
                    | StaticAbility::ChoosesOpponentsAttackers
                    | StaticAbility::BlockersInRandomPiles
                    | StaticAbility::CastWhileSearchingLibrary
                    | StaticAbility::AttackingPlayerChoosesBlocks
                    | StaticAbility::DamageCantBePrevented { .. }
                    | StaticAbility::LegendRuleDoesntApply { .. }
                    | StaticAbility::MaximumHandSizeChange(_)
                    | StaticAbility::Replace { .. }
                    | StaticAbility::Restriction { .. }
            )]
        )
        || abilities
            == [Ability::Static(StaticAbility::cant_gain_life(
                crate::ability::Who::Any,
            ))];
    card.abilities = abilities.into();
    card.is_token = false;
    let id = if unnumbered {
        s.new_rule_holder(card, player)
    } else {
        s.new_object(card, player, Zone::Command)
    };
    if let Some(o) = s.object_mut(id) {
        o.gives_player_abilities = true;
        o.origin = origin.clone();
    }
    s.command.push(id);
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    s.continuous_effects.push(crate::state::ContinuousEffect {
        origin,
        kind: ContinuousEffectKind::PlayerAbilities { holder: id },
        affected: about,
        duration: Duration::UntilEndOfTurn,
        timestamp,
        key: None,
    });
    id
}

/// `old`, which has just left the battlefield as `was`, may say that an
/// effect of its static abilities continues until end of turn
/// (`StaticAbility::ContinuesUntilEndOfTurn`): in the order it had (rule
/// 613.7a).
fn effects_continue(s: &mut GameState, old: &GameObject, was: &CardDefinition) {
    let continuing: Vec<Ability> = was
        .abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Static(StaticAbility::ContinuesUntilEndOfTurn { effect }) => {
                Some(Ability::Static((**effect).clone()))
            }
            _ => None,
        })
        .collect();
    if continuing.is_empty() {
        return;
    }
    let origin = crate::state::EffectOrigin {
        source: old.id,
        name: old.display_name().to_string(),
        oracle_id: old.card.oracle_id.clone(),
        text: None,
    };
    let holder = grant_player_abilities(s, old.controller, continuing, vec![]);
    if let Some(o) = s.object_mut(holder) {
        o.timestamp = old.timestamp;
        std::sync::Arc::make_mut(&mut o.card).name = origin.name.clone();
        o.origin = Some(origin.clone());
    }
    for e in &mut s.continuous_effects {
        if e.kind == (ContinuousEffectKind::PlayerAbilities { holder }) {
            e.origin = Some(origin.clone());
        }
    }
}

/// An effect that goes on apart from the one it's a copy of (the objects it
/// affects no longer share its duration) keeps what it gives on a holder of
/// its own, which goes with it (`end_effects_where`).
pub(crate) fn rule_holder_apart(s: &mut GameState, e: &mut crate::state::ContinuousEffect) {
    if let ContinuousEffectKind::PlayerAbilities { holder } = &mut e.kind
        && let Some(o) = s.object(*holder).cloned()
    {
        let id = s.new_rule_holder((*o.card).clone(), o.controller);
        if let Some(apart) = s.object_mut(id) {
            apart.gives_player_abilities = true;
            apart.origin = o.origin;
        }
        s.command.push(id);
        *holder = id;
    }
}

/// `grant_player_abilities` for one rule about one object, `about`
/// (`ObjectFilter::them()` in it), for that long.
pub(crate) fn rule_about(
    s: &mut GameState,
    player: PlayerId,
    rule: StaticAbility,
    about: ObjectId,
    duration: Duration,
) {
    grant_player_abilities(s, player, vec![Ability::Static(rule)], vec![about]);
    if let Some(e) = s.continuous_effects.last_mut() {
        e.duration = duration;
    }
}

/// Whether `id` holds abilities an effect gave a player
/// (`grant_player_abilities`).
fn holder_of_player_abilities(s: &GameState, id: ObjectId) -> bool {
    s.continuous_effects
        .iter()
        .any(|e| e.kind == ContinuousEffectKind::PlayerAbilities { holder: id })
}

/// Rule 611.2a: the abilities an effect gave a player that `holder` stands
/// for end early ("the next time ..." has come). Anything else isn't touched.
pub(crate) fn end_granted_player_abilities(s: &mut GameState, holder: ObjectId) {
    end_effects_where(s, |e| {
        e.kind == ContinuousEffectKind::PlayerAbilities { holder }
    });
}

/// Rule 701.8: destroys a permanent (indestructible permanents survive,
/// rule 702.12b). Rule 701.8b: only `Effect::Destroy` and the lethal
/// damage / deathtouch state-based actions (704.5g-h) call this: `destroy`
/// for the state-based actions (shield counters don't replace those,
/// 122.1c), `destroy_by_effect` for an effect.
pub(crate) fn destroy(s: &mut GameState, id: ObjectId) -> Option<ObjectId> {
    destroy_with(s, id, false)
}

/// Rule 701.8a: an effect destroys a permanent (`Effect::Destroy`): as
/// `destroy`, and shield counters may replace it too (122.1c).
pub(crate) fn destroy_by_effect(s: &mut GameState, id: ObjectId) -> Option<ObjectId> {
    destroy_with(s, id, true)
}

fn destroy_with(s: &mut GameState, id: ObjectId, by_effect: bool) -> Option<ObjectId> {
    let obj = s.object(id)?;
    if !obj.is_on_battlefield() {
        return None;
    }
    if indestructible_as_destroyed(s, id) {
        s.log(msg!("log-indestructible-survives", card = obj.name_arg()));
        return None;
    }
    if destruction_replaced(s, id, by_effect) {
        return None;
    }
    let obj = s.object(id)?;
    let owner = obj.owner;
    let controller = obj.controller;
    s.log(msg!("log-destroyed", card = obj.name_arg()));
    // Rule 603.2: who caused it (an effect's controller; a state-based
    // action has no cause, 701.8b).
    let cause = if by_effect {
        s.resolving_controller()
    } else {
        None
    };
    let new_id = move_object(s, id, Zone::Graveyard(owner))?;
    // Rule 701.8a: it was destroyed wherever a replacement effect put it
    // (614.6); "destroyed this way" looks back at it (603.10a).
    if let Some(last_known) = left_battlefield_as(s, new_id) {
        triggers::fire(
            s,
            GameEvent::Destroyed {
                object: new_id,
                player: controller,
                last_known,
                cause,
            },
        );
    }
    Some(new_id)
}

/// Rule 702.12b: whether `id`, which would be destroyed now, is
/// indestructible. Permanents destroyed (or put into graveyards by
/// state-based actions, 704.3) at once are judged at once, as they were just
/// before the first of them left: one that gives others indestructible still
/// does, and one that has it only without the others doesn't have it yet.
fn indestructible_as_destroyed(s: &GameState, id: ObjectId) -> bool {
    crate::engine::history::as_before_departures(s, id)
        .or_else(|| s.characteristics_arc(id))
        .is_some_and(|c| c.has_printed_keyword(Keyword::Indestructible))
}

/// Rule 701.19c: whether `id`, which would be destroyed now, can't be
/// regenerated: an effect says so, or an ability of a permanent there or of
/// one that left the battlefield at the same time (`replacement::static_effects`).
fn cant_be_regenerated(s: &GameState, id: ObjectId) -> bool {
    replacement::static_effects_like(s, None, |st| {
        matches!(
            st,
            StaticAbility::Restriction {
                restriction: crate::ability::Restriction::CantBeRegenerated,
                ..
            }
        )
    })
    .into_iter()
    .any(|(src, _, st)| match st {
        StaticAbility::Restriction { filter, .. } => crate::engine::targets::object_matches(
            s,
            &filter,
            id,
            Asker::new(src.controller, Some(src.id)),
        ),
        _ => false,
    })
}

/// How the permanent that just left the battlefield, now `new_id`, last
/// existed there (its zone change's record, rule 603.10a).
fn left_battlefield_as(
    s: &GameState,
    new_id: ObjectId,
) -> Option<std::sync::Arc<crate::event::LastKnown>> {
    let moves = crate::event::EventKind::ZoneChange;
    s.history.this_turn.find_last(moves, |e| match e {
        GameEvent::ZoneChange {
            object,
            from: Zone::Battlefield,
            last_known: Some(lk),
            ..
        } if *object == new_id => Some(lk.clone()),
        _ => None,
    })
}

/// One of the replacement effects that may replace a permanent's
/// destruction (rule 614.1a).
enum DestroyReplacement {
    /// The regeneration shield with this timestamp (rules 614.8, 701.19a).
    Regenerate(u64),
    /// A static ability's "regenerate it" (rule 701.19b): no shield.
    RegenerateStatic,
    /// Rule 122.1c: one or more shield counters create a single effect,
    /// "if this permanent would be destroyed as the result of an effect,
    /// instead remove a shield counter from it".
    ShieldCounter,
    /// "If [it] would be destroyed, instead [effect]"
    /// (`ProposedEvent::Destroyed`): the effect, its controller and
    /// source.
    Instead {
        effect: Box<crate::effect::Effect>,
        controller: PlayerId,
        source: ObjectId,
        /// "The next time it would be destroyed" (`Instead::NextTimeOnly`):
        /// used up once applied (611.2a).
        once: bool,
    },
}

/// Rule 616.1: the replacement effects that would replace `id`'s
/// destruction — a regeneration shield (614.8), shield counters (122.1c,
/// only for destruction by an effect), "if [it] would be destroyed,
/// instead ..." (614.1a) — in the order its controller would choose (the
/// earliest timestamp by default). The first one applied replaces the
/// event, so none of the others applies any more (614.6). An indestructible
/// permanent isn't destroyed, so none of them applies to it (702.12b; the
/// caller checks first). Returns whether the destruction was replaced.
fn destruction_replaced(s: &mut GameState, id: ObjectId, by_effect: bool) -> bool {
    let Some(controller) = s.object(id).map(|o| o.controller) else {
        return false;
    };
    let mut replaced = false;
    replacement::apply_all(
        s,
        &mut replaced,
        controller,
        Target::Object(id),
        |s, _| msg!("replacement-event-destroyed", card = s.name_arg(id)),
        |s, replaced| {
            if *replaced {
                return vec![];
            }
            let mut out = vec![];
            // Rules 614.8 / 701.19c: a regeneration shield, unless it can't
            // be regenerated.
            let cant_be_regenerated = cant_be_regenerated(s, id);
            if !cant_be_regenerated {
                // Rule 616.1: any of its shields; which of several alike is
                // used up doesn't matter.
                let mut shields: Vec<&crate::state::ContinuousEffect> = vec![];
                for e in s
                    .continuous_effects
                    .iter()
                    .filter(|e| e.affected.contains(&id) && is_regeneration_shield(&e.kind))
                {
                    if !shields.iter().any(|other| other.kind == e.kind) {
                        shields.push(e);
                    }
                }
                for shield in shields {
                    out.push(
                        Applicable::new(
                            EffectId::Resolved(shield.timestamp),
                            shield.timestamp,
                            msg!("replacement-label-regeneration-shield"),
                            DestroyReplacement::Regenerate(shield.timestamp),
                        )
                        .with_side_effects(true),
                    );
                }
            }
            // Rule 122.1c: shield counters, for destruction by an effect.
            let shield = CounterKind::shield();
            if by_effect
                && let Some(obj) = s.object(id)
                && obj.counter(&shield) > 0
            {
                out.push(
                    Applicable::new(
                        EffectId::ShieldCounters(id),
                        obj.counter_timestamp(&shield),
                        msg!("replacement-label-shield-counter", card = obj.name_arg()),
                        DestroyReplacement::ShieldCounter,
                    )
                    .with_side_effects(true),
                );
            }
            // Rules 701.19b / 701.19c: a static ability's "if [it] would be
            // destroyed, regenerate it", unless it can't be regenerated.
            for (src, index, st) in replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::Destroyed { .. })
            }) {
                if let StaticAbility::Replace {
                    event: ProposedEvent::Destroyed { what },
                    instead: Instead::Regenerate,
                } = st
                    && !cant_be_regenerated
                    && crate::engine::targets::object_matches(
                        s,
                        &what,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    )
                {
                    out.push(
                        Applicable::of_static(src, index, DestroyReplacement::RegenerateStatic)
                            .with_side_effects(true),
                    );
                }
            }
            // Rule 614.1a: "if [it] would be destroyed, instead [effect]".
            for (src, index, st) in replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::Destroyed { .. })
            }) {
                let StaticAbility::Replace {
                    event: ProposedEvent::Destroyed { what },
                    instead,
                } = st
                else {
                    continue;
                };
                let (instead, once) = match instead {
                    Instead::NextTimeOnly(inner) => (*inner, true),
                    other => (other, false),
                };
                if let Instead::Effect(effect) = instead
                    && crate::engine::targets::object_matches(
                        s,
                        &what,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    )
                {
                    out.push(
                        Applicable::of_static(
                            src,
                            index,
                            DestroyReplacement::Instead {
                                effect,
                                controller: src.controller,
                                source: src.id,
                                once,
                            },
                        )
                        .with_side_effects(true),
                    );
                }
            }
            out
        },
        |s, replaced, kind| {
            *replaced = match kind {
                DestroyReplacement::Regenerate(shield) => regenerate(s, id, shield),
                DestroyReplacement::RegenerateStatic => {
                    regenerated(s, id);
                    true
                }
                DestroyReplacement::ShieldCounter => {
                    s.log(msg!("log-shield-counter-removed", card = s.name_arg(id)));
                    crate::engine::resolve::remove_counters(s, id, &CounterKind::shield(), 1, None);
                    true
                }
                DestroyReplacement::Instead {
                    effect,
                    controller,
                    source,
                    once,
                } => {
                    s.log(msg!(
                        "log-not-destroyed-effect-instead",
                        card = s.name_arg(id),
                        source = s.name_arg(source)
                    ));
                    if once {
                        // Rules 611.2a / 614.1a: "the next time" has come.
                        end_granted_player_abilities(s, source);
                    }
                    let mut ctx = crate::state::ResolutionContext::new(controller, source);
                    ctx.roles = crate::state::Roles::about(Target::Object(id));
                    crate::engine::resolve::execute(s, &effect, &ctx);
                    true
                }
            };
        },
    );
    replaced
}

/// Permanents to be destroyed at once, in the order to do it: those with a
/// regeneration shield last, so that what dies is still blocking (or blocked
/// by) one that regenerates and leaves combat at the same time (rules 506.4,
/// 603.10a).
pub(crate) fn regenerating_last(s: &GameState, mut ids: Vec<ObjectId>) -> Vec<ObjectId> {
    ids.sort_by_key(|id| {
        s.continuous_effects
            .iter()
            .any(|e| is_regeneration_shield(&e.kind) && e.affected.contains(id))
    });
    ids
}

/// Whether the effect is a regeneration shield (rule 701.19a).
fn is_regeneration_shield(kind: &ContinuousEffectKind) -> bool {
    matches!(
        kind,
        ContinuousEffectKind::RegenerationShield | ContinuousEffectKind::RegenerationShieldThen(_)
    )
}

/// Rules 614.8 / 701.8c / 701.19a: the regeneration shield with this
/// timestamp replaces the destruction: it's used up, all damage is removed
/// from the permanent, its controller taps it and it's removed from combat,
/// then the shield does what else it does. Returns whether it regenerated.
fn regenerate(s: &mut GameState, id: ObjectId, shield: u64) -> bool {
    let Some(pos) = s
        .continuous_effects
        .iter()
        .position(|e| e.timestamp == shield && e.affected.contains(&id))
    else {
        return false;
    };
    let e = &mut s.continuous_effects[pos];
    let then = match &e.kind {
        ContinuousEffectKind::RegenerationShieldThen(then) => Some(then.clone()),
        _ => None,
    };
    e.affected.retain(|a| *a != id);
    if e.affected.is_empty() {
        s.continuous_effects.remove(pos);
    }
    regenerated(s, id);
    // Rule 614.8: "[...] if it regenerates this way".
    if let Some(then) = then {
        let mut ctx = crate::state::ResolutionContext::new(then.controller, then.source);
        ctx.targets = then.targets;
        ctx.roles = crate::state::Roles::about(Target::Object(id));
        crate::engine::resolve::execute(s, &then.then, &ctx);
    }
    true
}

/// Rules 701.19a-b: "instead remove all damage marked on [it] and its
/// controller taps it. If it's an attacking or blocking creature, remove it
/// from combat."
fn regenerated(s: &mut GameState, id: ObjectId) {
    if let Some(obj) = s.object_mut(id) {
        obj.damage = 0;
        obj.damage_by_source.clear();
        obj.deathtouch_damage = false;
    }
    crate::engine::status::tap(s, id);
    crate::engine::combat::remove_from_combat(s, id);
    s.log(msg!("log-regenerates", card = s.name_arg(id)));
    triggers::fire(s, GameEvent::Regenerated { object: id });
}

/// Rule 701.21: sacrifices a permanent.
pub(crate) fn sacrifice(s: &mut GameState, id: ObjectId) -> Option<ObjectId> {
    sacrifice_paying(s, id, None)
}

/// Sacrifices `id` (rule 701.21a) to pay the alternative cost `paying_for`
/// of a spell being cast (rule 702.119c: emerge's sacrifice), recorded with
/// the `Sacrificed` event; `sacrifice` for any other.
pub(crate) fn sacrifice_paying(
    s: &mut GameState,
    id: ObjectId,
    paying_for: Option<crate::action::AlternativeCost>,
) -> Option<ObjectId> {
    let obj = s.object(id)?;
    if !obj.is_on_battlefield() {
        return None;
    }
    let owner = obj.owner;
    let controller = obj.controller;
    // Rules 701.21a / 101.2: a permanent that can't be sacrificed stays.
    if s.cant_be_sacrificed(id) {
        s.log(msg!("log-cant-be-sacrificed", card = s.name_arg(id)));
        return None;
    }
    s.log(msg!(
        "log-sacrifices",
        player = s.player_arg(controller),
        card = s.name_arg(id)
    ));
    s.sacrificing = Some(id);
    let moved = move_object(s, id, Zone::Graveyard(owner));
    s.sacrificing = None;
    let new_id = moved?;
    // "Whenever you sacrifice [a permanent]" (looks back, rule 603.10a).
    if let Some(last_known) = left_battlefield_as(s, new_id) {
        triggers::fire(
            s,
            GameEvent::Sacrificed {
                object: new_id,
                player: controller,
                last_known,
                paying_for,
            },
        );
    }
    Some(new_id)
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

/// Rule 701.24a: shuffles `player`'s library, as the spell or ability
/// resolving now instructs (`GameEvent::Shuffled::cause`).
pub(crate) fn shuffle_library(s: &mut GameState, player: PlayerId) {
    let cause = s.resolving_controller();
    shuffle_library_because(s, player, cause);
}

/// `shuffle_library`, caused by a spell or ability `cause` controls.
fn shuffle_library_because(s: &mut GameState, player: PlayerId, cause: Option<PlayerId>) {
    // Rule 701.24a: nobody orders the cards put there just before.
    s.arrivals
        .retain(|a| a.owner != player || a.place == ArrivalPlace::Graveyard);
    let revealed_top = s
        .top_card_revealed(player)
        .then(|| s.player(player).library.first().copied())
        .flatten();
    let mut library = std::mem::take(&mut s.player_mut(player).library);
    // Cards just put there came in the order they were gone through.
    let put_there = |e: &GameEvent| matches!(e, GameEvent::ZoneChange { to: Zone::Library(p), .. } if *p == player);
    if s.history.this_turn.unnoted().iter().any(put_there) {
        s.rng.shuffle(&mut library);
    } else {
        s.rng.shuffle_ordered(&mut library);
    }
    s.player_mut(player).library = library;
    // Rule 701.20d: shuffled cards stop being revealed.
    crate::visibility::library_shuffled(s, player);
    // Rules 401.6 / 701.20d: the revealed top card stopped being revealed
    // while the library was shuffled; if it's on top (revealed) again, it's
    // a new object.
    if revealed_top.is_some() && s.player(player).library.first().copied() == revealed_top {
        renew_top_of_library(s, player);
    }
    // Rules 701.24e-f: "whenever [a player] shuffles" triggers for every
    // shuffle, whatever the library holds.
    triggers::fire(s, GameEvent::Shuffled { player, cause });
}

/// Rule 401.6: the top card of `player`'s library becomes a new object
/// without changing zones.
fn renew_top_of_library(s: &mut GameState, player: PlayerId) {
    let Some(old_id) = s.player(player).library.first().copied() else {
        return;
    };
    let Some(old) = s.objects.remove(&old_id) else {
        return;
    };
    let new_id = s.new_object(old.card.clone(), old.owner, old.zone);
    if let Some(obj) = s.object_mut(new_id) {
        obj.previous_id = Some(old_id);
    }
    s.player_mut(player).library[0] = new_id;
    s.log(msg!("log-revealed-top-new-object", id = new_id.to_string()));
}

/// Rule 121.2: an instruction for `player` to draw `n` cards, performed one
/// draw at a time, each replaced draw's effect followed before the next
/// (121.6b, 614.11a); 121.2a: replacement effects that refer to the number
/// of cards apply to the whole instruction first. `already`: the effects
/// already applied to it (614.5). Returns the cards drawn.
pub(crate) fn draw_cards(
    s: &mut GameState,
    player: PlayerId,
    n: u32,
    already: &[EffectId],
) -> Vec<ObjectId> {
    if s.is_finished() {
        return vec![];
    }
    match draw_instruction(s, player, n) {
        Ok(n) => draw_each(s, player, n, already),
        Err((effect, ctx)) => {
            crate::engine::resolve::follow_instead(s, effect, ctx);
            vec![]
        }
    }
}

/// Rules 121.2 / 121.6b / 121.7: `n` draws, one at a time.
fn draw_each(s: &mut GameState, player: PlayerId, n: u32, already: &[EffectId]) -> Vec<ObjectId> {
    let mut drawn = vec![];
    for _ in 0..n {
        if s.is_finished() || stopped(s) {
            break;
        }
        drawn.extend(draw_card(s, player, already));
    }
    drawn
}

/// What a draw replacement does, as it applies.
#[derive(Clone)]
enum DrawInstead {
    Win,
    /// "[Effect] instead", or "you may instead [effect]".
    Effect {
        effect: Box<crate::effect::Effect>,
        optional: bool,
    },
    Count(Instead),
}

/// Rule 121.1: `player` draws a card; the replacement effects in `already`
/// have modified the draw before (rule 614.5: they get no second
/// opportunity). Returns the cards drawn (in the hand): none if the draw was
/// replaced by something else (121.6), which is done, couldn't happen
/// (121.2b), or the library was empty (the player will lose when state-based
/// actions are next checked, rule 704.5b); several if it was replaced by
/// several draws.
pub(crate) fn draw_card(
    s: &mut GameState,
    player: PlayerId,
    already: &[EffectId],
) -> Vec<ObjectId> {
    draw_one(s, player, already).0
}

/// "Draw a card and reveal it" (rules 121.6c, 614.11b): `player` draws a
/// card and reveals it. `None`, and nothing revealed, when the draw was
/// replaced, by one or more draws too: no card drawn for it is "it".
pub(crate) fn draw_and_reveal(
    s: &mut GameState,
    player: PlayerId,
    already: &[EffectId],
) -> Option<ObjectId> {
    if s.is_finished() {
        return None;
    }
    let card = match draw_instruction(s, player, 1) {
        Ok(1) => match draw_one(s, player, already) {
            (drawn, false) => drawn.first().copied(),
            (_, true) => None,
        },
        Ok(n) => {
            draw_each(s, player, n, already);
            None
        }
        Err((effect, ctx)) => {
            crate::engine::resolve::follow_instead(s, effect, ctx);
            None
        }
    }?;
    crate::visibility::show(s, &[card], None, crate::visibility::RevealEnds::Effect);
    s.log(msg!("log-revealed", card = s.name_arg(card)));
    Some(card)
}

/// `draw_card`, and whether the draw was replaced (by something else, or by
/// another number of draws).
fn draw_one(s: &mut GameState, player: PlayerId, already: &[EffectId]) -> (Vec<ObjectId>, bool) {
    // Rule 121.2: cards are drawn one at a time, so what a draw's
    // replacement put into a zone was put there before what the next's does.
    order_arrivals(s);
    // Rule 121.2b: a draw a player can't make doesn't happen (and so isn't
    // replaced, and isn't a draw from an empty library).
    if !s.can_draw(player) {
        s.log(msg!("log-cant-draw-more", player = s.player_arg(player)));
        return (vec![], false);
    }
    // Rules 121.6 / 614.11 / 614.1a: "if you would draw a card [while ...],
    // [instead]"; 121.6a / 614.11: such an effect applies even when the
    // library is empty. Each draw of a sequence is replaced on its own,
    // before the next (121.6b, 614.11a); several apply in the order of
    // rule 616.1. "Draw two cards instead" / "that many plus one" (614.1a)
    // makes the draw several draws, each of which the other effects may
    // still replace (614.5: not the ones already applied, 616.1f).
    #[derive(Clone)]
    struct Replaced {
        effect: crate::effect::Effect,
        optional: bool,
        controller: PlayerId,
        source: ObjectId,
        ability: usize,
        x: u32,
        /// "This" and the targets in the effect: for an effect a spell or
        /// ability created, that one's source and targets.
        this: ObjectId,
        targets: Vec<Option<Target>>,
    }
    #[derive(Clone)]
    struct Draw {
        /// Replaced by winning the game.
        won: bool,
        /// Replaced by an effect, followed below: whether it's optional, its
        /// controller, source and X, and the ability's number.
        replaced: Option<Replaced>,
        count: u32,
        applied: Vec<EffectId>,
    }
    // The same outcome whatever order the effects were applied in (an
    // effect instead is never tried out: it has side effects).
    impl PartialEq for Draw {
        fn eq(&self, other: &Self) -> bool {
            let sorted = |d: &Draw| {
                let mut v = d.applied.clone();
                v.sort();
                v
            };
            self.won == other.won
                && self.replaced.is_some() == other.replaced.is_some()
                && self.count == other.count
                && sorted(self) == sorted(other)
        }
    }
    let mut draw = Draw {
        won: false,
        replaced: None,
        count: 1,
        applied: already.to_vec(),
    };
    replacement::apply_all(
        s,
        &mut draw,
        player,
        Target::Player(player),
        |s, _| msg!("replacement-event-draw", player = s.player_arg(player)),
        |s, draw| {
            if draw.won || draw.replaced.is_some() || draw.count != 1 {
                return vec![];
            }
            replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Draw { .. }))
                .into_iter()
                .filter(|(src, index, _)| !draw.applied.contains(&EffectId::Static(src.id, *index)))
                .filter_map(|(src, index, st)| {
                    let StaticAbility::Replace {
                        event: ProposedEvent::Draw { who, condition, .. },
                        instead,
                    } = st
                    else {
                        return None;
                    };
                    if !GameState::who_ok(who, player, src.controller)
                        || !condition.as_ref().is_none_or(|c| {
                            crate::engine::resolve::condition_holds(
                                s,
                                c,
                                src.controller,
                                Some(src.id),
                                src.kicked,
                            )
                        })
                    {
                        return None;
                    }
                    // "The next time": used up once applied (611.2a).
                    let (instead, once) = match instead {
                        Instead::NextTimeOnly(inner) => (*inner, true),
                        other => (other, false),
                    };
                    let what = match instead.evaluated(s, src.controller, src.id) {
                        Instead::WinTheGame => DrawInstead::Win,
                        Instead::Effect(effect) => DrawInstead::Effect {
                            effect,
                            optional: false,
                        },
                        Instead::Optional(inner) => match *inner {
                            Instead::Effect(effect) => DrawInstead::Effect {
                                effect,
                                optional: true,
                            },
                            _ => return None,
                        },
                        i @ (Instead::Double | Instead::Plus(_)) => DrawInstead::Count(i),
                        _ => return None,
                    };
                    // Winning or an effect instead happens as it applies.
                    let side_effects = once || !matches!(what, DrawInstead::Count(_));
                    Some(
                        Applicable::of_static(
                            src,
                            index,
                            (what, src.controller, src.id, index, once),
                        )
                        .with_side_effects(side_effects),
                    )
                })
                .collect()
        },
        |s, draw, (what, controller, source, ability, once)| {
            draw.applied.push(EffectId::Static(source, ability));
            s.log(msg!("log-draw-replaced", player = s.player_arg(player)));
            let x = s.object(source).map_or(0, |o| o.x);
            let targets = s.object(source).map_or(vec![], |o| o.kept_targets.clone());
            // Rule 609.7a: the source of an effect a spell or ability
            // created is that spell or that ability's source.
            let this = holder_of_player_abilities(s, source)
                .then(|| s.object(source)?.origin.as_ref().map(|o| o.source))
                .flatten()
                .unwrap_or(source);
            if once {
                // Rules 611.2a / 614.1a: "the next time" has come; the
                // abilities granted with it end.
                end_granted_player_abilities(s, source);
            }
            match what {
                DrawInstead::Win => {
                    draw.won = true;
                    crate::engine::sba::win_game(s, controller)
                }
                DrawInstead::Effect { effect, optional } => {
                    draw.replaced = Some(Replaced {
                        effect: *effect,
                        optional,
                        controller,
                        source,
                        ability,
                        x,
                        this,
                        targets,
                    });
                }
                DrawInstead::Count(Instead::Double) => draw.count *= 2,
                DrawInstead::Count(instead) => {
                    draw.count = (draw.count as i32 + instead.plus_n()).max(0) as u32
                }
            }
        },
    );
    if draw.won {
        return (vec![], true);
    }
    if let Some(replaced) = draw.replaced {
        let Replaced {
            effect,
            optional,
            controller,
            source,
            ability,
            x,
            this,
            targets,
        } = replaced;
        // Rule 614.1a: "you may instead": declined, the draw happens, this
        // effect applied to it (614.5).
        if optional {
            match crate::engine::resolve::apply_optional(s, controller, source, ability) {
                Some(0) => return draw_one(s, player, &draw.applied),
                Some(_) => {}
                None => return (vec![], true),
            }
        }
        // Rule 614.1a: the draw doesn't happen; the effect does, for the
        // replacement's controller, "that player" being the one who would
        // have drawn and X the one its source was given (an activated
        // ability's, for "the next time" effects it created).
        let mut ctx = crate::state::ResolutionContext::new(controller, this);
        ctx.that_player = Some(player);
        ctx.x = x;
        ctx.targets = targets;
        ctx.applied_replacements = draw.applied;
        // Rule 614.1a: the source of the ability causing the draw ("the
        // cycled card"), for what happens instead.
        // Rule 400.7: the card as it is now, if it has moved since (a
        // card discarded to pay a cycling cost is in a graveyard).
        ctx.affected = s.resolving.as_ref().filter(|r| !r.spell).map(|r| {
            s.objects
                .values()
                .find(|o| o.came_from(r.source))
                .map_or(r.source, |o| o.id)
        });
        crate::engine::resolve::follow_instead(s, effect, ctx);
        return (vec![], true);
    }
    if draw.count != 1 {
        return (draw_each(s, player, draw.count, &draw.applied), true);
    }
    if s.player(player).library.is_empty() {
        s.player_mut(player).drew_from_empty_library = true;
        s.log(msg!(
            "log-draws-from-empty-library",
            player = s.player_arg(player)
        ));
        return (vec![], false);
    }
    // Rule 121.1: from the top, unless the player draws from the bottom.
    let from_bottom = s.player_has(player, |st| matches!(st, StaticAbility::DrawFromBottom));
    let library = &mut s.player_mut(player).library;
    let next = if from_bottom { library.len() - 1 } else { 0 };
    let next = library.remove(next);
    let card = move_object(s, next, Zone::Hand(player));
    s.log(msg!("log-draws", player = s.player_arg(player)));
    // Rule 701.20a: "[player] reveals each card they draw".
    if let Some(card) = card
        && s.player_has(player, |st| {
            matches!(st, StaticAbility::RevealEachCardDrawn)
        })
    {
        crate::visibility::show(s, &[card], None, crate::visibility::RevealEnds::Effect);
        s.log(msg!(
            "log-reveals",
            player = s.player_arg(player),
            card = s.name_arg(card)
        ));
    }
    // "Whenever you draw a card" / "your second card each turn" triggers.
    triggers::fire(s, GameEvent::Drew { player, card });
    // Keywords that act as a card is drawn (miracle, 702.94a).
    if let Some(card) = card {
        crate::mechanics::drawn(s, player, card);
    }
    let nth = s.cards_drawn_this_turn(player);
    // Rule 603.11: "reveal the first card you draw each turn" statics
    // reveal it as it's drawn; their linked triggers see it.
    if nth == 1
        && let Some(card) = card
    {
        // Those that say it's revealed, and those that say it may be.
        let revealing = |s: &GameState, ability: &StaticAbility| -> Vec<ObjectId> {
            s.permanents()
                .filter(|o| o.controller == player)
                .filter(|o| s.active_statics(o).iter().any(|st| st == ability))
                .map(|o| o.id)
                .collect()
        };
        let must = revealing(s, &StaticAbility::RevealFirstDrawEachTurn);
        let may = revealing(s, &StaticAbility::MayRevealFirstDrawEachTurn);
        for source in must {
            reveal_drawn(s, player, card, source);
        }
        for source in may {
            // Rule 121.9: they look at it before choosing.
            let question = Decision::RevealDrawn {
                player,
                card,
                source,
            };
            if ask(s, question, Shown::Now, |_, answer| yes_or_no(answer)) == Some(true) {
                reveal_drawn(s, player, card, source);
            }
        }
    }
    (card.into_iter().collect(), false)
}

/// Rules 121.9 / 701.20a: `player` reveals `card` as they draw it, as
/// `source` says; its linked triggers see it (603.11).
fn reveal_drawn(s: &mut GameState, player: PlayerId, card: ObjectId, source: ObjectId) {
    crate::visibility::show(s, &[card], None, crate::visibility::RevealEnds::Effect);
    s.log(msg!(
        "log-reveals-for",
        player = s.player_arg(player),
        card = s.name_arg(card),
        source = s.name_arg(source)
    ));
    triggers::fire(
        s,
        GameEvent::RevealedAsDrawn {
            source,
            player,
            card,
        },
    );
}

/// Rule 121.2a: replacement effects that refer to the number of cards drawn
/// ("if an opponent would draw two or more cards") apply to an instruction to
/// draw `n` cards as a whole. Returns how many draws to make, or the effect
/// replacing the whole instruction, with its context.
fn draw_instruction(
    s: &mut GameState,
    player: PlayerId,
    n: u32,
) -> Result<u32, (crate::effect::Effect, crate::state::ResolutionContext)> {
    // Rule 614.1a: "[draw that many cards plus one / twice that many]
    // instead" changes the number; an effect instead replaces the whole
    // instruction.
    type Replaced = Option<(crate::effect::Effect, PlayerId, ObjectId)>;
    let mut event: (Replaced, u32) = (None, n);
    replacement::apply_all(
        s,
        &mut event,
        player,
        Target::Player(player),
        |s, (_, n)| {
            msg!(
                "replacement-event-draws",
                player = s.player_arg(player),
                count = *n
            )
        },
        |s, (instead, n)| {
            if instead.is_some() {
                return vec![];
            }
            replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::DrawsSeveral { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event: ProposedEvent::DrawsSeveral { who, at_least },
                    instead: instead @ (Instead::Effect(_) | Instead::Double | Instead::Plus(_)),
                } if *n >= at_least && GameState::who_ok(who, player, src.controller) => {
                    Some(Applicable::of_static(
                        src,
                        index,
                        (
                            instead.evaluated(s, src.controller, src.id),
                            src.controller,
                            src.id,
                        ),
                    ))
                }
                _ => None,
            })
            .collect()
        },
        |_, (replaced, n), (instead, controller, source)| match instead {
            Instead::Effect(effect) => *replaced = Some((*effect, controller, source)),
            Instead::Double => *n *= 2,
            Instead::Plus(_) => *n = (*n as i32 + instead.plus_n()).max(0) as u32,
            _ => {}
        },
    );
    let (instead, n) = event;
    if let Some((effect, controller, source)) = instead {
        s.log(msg!(
            "log-draws-replaced",
            player = s.player_arg(player),
            count = n
        ));
        // "That player" is the one who would have drawn.
        let mut ctx = crate::state::ResolutionContext::new(controller, source);
        ctx.that_player = Some(player);
        return Err((effect, ctx));
    }
    Ok(n)
}

/// Rule 201.4: the card name a player means by `name` (ignoring case and
/// surrounding spaces): a card's in the game's card table, or else any
/// card's in existence (`registry::card_name`: names aren't definitions,
/// so any card may be named whatever the game holds). A token's name
/// that isn't also a card's isn't one.
fn card_name_meant(s: &GameState, name: &str) -> Option<String> {
    let name = name.trim();
    s.card_table
        .iter()
        .map(|(_, c)| c)
        .filter(|c| !c.is_token)
        .flat_map(|c| c.named_faces().flat_map(|f| f.names()))
        .find(|n| n.eq_ignore_ascii_case(name))
        .map(String::from)
        .or_else(|| crate::registry::card_name(name))
}

/// Rules 201.4 / 201.4a: the card name `name` chosen for "choose a [land /
/// nonland] card name" (`kind`): the name of a card (not just a token)
/// with the stated characteristics. Judging those needs the named card's
/// definition: one the game's card table doesn't have refuses the choice
/// (`InvalidAction::MissingCards`, with its oracle id) until it's added.
pub(crate) fn chosen_card_name(
    s: &GameState,
    kind: &EnterChoiceKind,
    name: &str,
) -> Result<String, InvalidAction> {
    let bad = |reason: crate::i18n::Message| InvalidAction::InvalidChoice { reason };
    let Some(n) = card_name_meant(s, name) else {
        return Err(bad(crate::i18n::msg!("errors-not-card-name", name = name)));
    };
    // Rule 201.4a: the name of a card with the characteristics asked for.
    let (has, what): (fn(&CardDefinition) -> bool, crate::i18n::Message) = match kind {
        EnterChoiceKind::NonlandCardName => {
            (|c| !c.is_land(), crate::i18n::msg!("errors-a-nonland-card"))
        }
        EnterChoiceKind::LandCardName => (|c| c.is_land(), crate::i18n::msg!("errors-a-land-card")),
        EnterChoiceKind::CreatureCardName => (
            |c| c.is_creature(),
            crate::i18n::msg!("errors-a-creature-card"),
        ),
        EnterChoiceKind::ArtifactCardName => (
            |c| c.has_type(crate::card::CardType::Artifact),
            crate::i18n::msg!("errors-a-artifact-card"),
        ),
        EnterChoiceKind::NonbasicLandCardName => (
            |c| c.is_land() && !c.supertypes.contains(&crate::card::Supertype::Basic),
            crate::i18n::msg!("errors-a-nonbasic-land-card"),
        ),
        EnterChoiceKind::NotBasicLandCardName | EnterChoiceKind::SecondCardName => (
            |c| !(c.is_land() && c.supertypes.contains(&crate::card::Supertype::Basic)),
            crate::i18n::msg!("errors-a-not-basic-land-card"),
        ),
        EnterChoiceKind::NonartifactNonlandCardName => (
            |c| !c.is_land() && !c.has_type(crate::card::CardType::Artifact),
            crate::i18n::msg!("errors-a-nonartifact-nonland-card"),
        ),
        EnterChoiceKind::NoncreatureNonlandCardName => (
            |c| !c.is_land() && !c.is_creature(),
            crate::i18n::msg!("errors-a-noncreature-nonland-card"),
        ),
        _ => return Ok(n),
    };
    // Rules 712.16 / 201.4d: the name of either face; that face is what
    // must have the characteristics. Rules 201.4f / 716.5 / 721.5 / 723.5:
    // an adventurer's, omen's or preparation card's alternative name, with
    // the alternative characteristics that go with it.
    let face = s
        .card_table
        .iter()
        .map(|(_, c)| c)
        .filter(|c| !c.is_token)
        .find_map(|c| c.named_faces().find(|f| f.name == n).cloned());
    if face.is_none()
        && let Some(id) = crate::registry::card_named(&n).and_then(|c| c.oracle_id)
    {
        return Err(InvalidAction::MissingCards { cards: vec![id] });
    }
    match face.filter(has) {
        Some(card) => Ok(card.name),
        None => Err(bad(crate::i18n::msg!(
            "errors-not-name-of",
            name = name,
            what = what
        ))),
    }
}

/// Rule 400.11b: the card `player` owns outside the game at `index` of
/// their sideboard, which they're about to play (an effect allowing it,
/// 601.3 / 305.1): it leaves the sideboard and gets an object, owned and
/// controlled by them, in `Zone::Outside`, from where playing it moves it
/// to the stack (601.2a) or onto the battlefield (305.1) like a card in any
/// other zone. One that isn't played goes back (`return_unplayed_outside`).
pub(crate) fn bring_in_to_play(
    s: &mut GameState,
    player: PlayerId,
    index: usize,
) -> Result<ObjectId, InvalidAction> {
    if index >= s.outside_to_choose(player).len() {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-no-card-outside-game"),
        });
    }
    let card = s.player_mut(player).sideboard.remove(index);
    Ok(s.new_object(card, player, Zone::Outside(player)))
}

/// Rule 400.11b: brings in (`bring_in_to_play`) every card `player` owns
/// outside the game matching `filter` (judged by its characteristics,
/// 400.11c, with `source` as "this"), to be played as an effect resolves
/// ("cast any number of [filter] spells from among cards you own outside
/// the game", 608.2g); in sideboard order.
pub(crate) fn bring_in_matching(
    s: &mut GameState,
    filter: &crate::target::ObjectFilter,
    by: Asker,
) -> Vec<ObjectId> {
    let player = by.controller;
    let mut found = vec![];
    let mut index = 0;
    while index < s.outside_to_choose(player).len() {
        let card = &s.player(player).sideboard[index];
        if crate::engine::targets::card_matches(s, filter, card, by) {
            found.extend(bring_in_to_play(s, player, index).ok());
        } else {
            index += 1;
        }
    }
    found
}

/// Rule 400.11: a card brought in to be played from outside the game that
/// wasn't played never came into the game: it goes back to its owner's
/// sideboard. Called after each action; the cards a pending decision
/// still offers ("cast any number of spells from among them", 608.2g, or
/// the spell whose mode an opponent chooses, 700.2e) stay until it's
/// answered.
pub(crate) fn return_unplayed_outside(s: &mut GameState) {
    let offered: Vec<ObjectId> = match &s.pending {
        Some(crate::state::Decision::EffectChoice {
            choice: crate::state::EffectChoice::CastAnyOf { cards, lands, .. },
            ..
        }) => cards.iter().chain(lands).copied().collect(),
        Some(
            crate::state::Decision::ChooseSpellMode { spell, .. }
            | crate::state::Decision::Assist { spell, .. }
            | crate::state::Decision::PayAssisted { spell, .. },
        ) => vec![*spell],
        _ => vec![],
    };
    // Rule 707.13: a copy made there isn't one of the player's cards; it
    // ceases to exist if it isn't cast.
    let unplayed: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| matches!(o.zone, Zone::Outside(_)) && !o.is_copy && !offered.contains(&o.id))
        .map(|o| o.id)
        .collect();
    for id in unplayed {
        if let Some(o) = s.objects.remove(&id) {
            s.play_permissions.retain(|p| p.card != id);
            let card = o.original_card.clone().unwrap_or_else(|| o.card.clone());
            s.player_mut(o.owner).sideboard.push((*card).clone());
        }
    }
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
    for effect in &mut s.continuous_effects {
        effect.affected.retain(|a| *a != id);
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
    end_effects(s, |d| *d == Duration::WhileAttached(id));
    // Rule 611.2b: "for as long as" durations tied to it end.
    end_lapsed_durations(s);
    control::settle(s);
    s.take_spell_entry(id);
}

/// Rule 610.3: cards exiled "until this leaves the battlefield" return
/// under their owners' control (610.3c).
fn return_exiled_with(s: &mut GameState, exiled: &[ObjectId]) {
    s.until_returns.extend(exiled.iter().copied());
}

/// Rule 610.3: `event` was just recorded: the cards exiled until an event
/// like it return (`Effect::ExileUntilEvent`).
pub(crate) fn end_exiles_until(s: &mut GameState, event: &GameEvent) {
    let mut i = 0;
    while i < s.exiled_until.len() {
        let e = &s.exiled_until[i];
        let asker = Asker::new(e.controller, Some(e.source));
        if crate::engine::history::live_hits(s, &e.until, event, asker).is_empty() {
            i += 1;
        } else {
            let e = s.exiled_until.remove(i);
            return_exiled_with(s, &e.cards);
        }
    }
}

/// Rules 610.3 / 610.3c-d: returns the cards whose "until" duration ended.
/// Returns created by simultaneous events (one instruction destroying
/// several such permanents, one batch of state-based actions) are
/// themselves simultaneous: the cards all enter, then their "enters"
/// abilities trigger, each seeing the others enter. Rules 610.4 / 610.4d:
/// permanents phased out "until" then phase in together.
pub(crate) fn return_until_exiled(s: &mut GameState) -> bool {
    if s.until_returns.is_empty() || s.simultaneous_entries.is_some() {
        return false;
    }
    let returns = std::mem::take(&mut s.until_returns);
    let (phased, cards): (Vec<ObjectId>, Vec<ObjectId>) = returns
        .into_iter()
        .partition(|id| s.object(*id).is_some_and(|o| o.phased_out.is_some()));
    crate::mechanics::phasing::until_ended(s, &phased);
    s.simultaneous_entries = Some(vec![]);
    for card in cards {
        let Some((owner, from)) = s
            .object(card)
            .filter(|o| o.zone == Zone::Exile)
            .map(|o| (o.owner, o.entered_from))
        else {
            continue;
        };
        // Rule 610.3: back to its previous zone (a card exiled from a hand
        // returns to its owner's hand); 610.3c: a permanent returns under
        // its owner's control.
        match from {
            Some(Zone::Hand(_)) => {
                move_object(s, card, Zone::Hand(owner));
            }
            Some(Zone::Graveyard(_)) => {
                move_object(s, card, Zone::Graveyard(owner));
            }
            _ => {
                move_to_battlefield(s, card, owner, false);
            }
        }
    }
    finish_simultaneous_entries(s);
    true
}

/// Rules 611.2a-b / 613.1b / 707.2: ends the continuous effects whose
/// duration matches `ends`: a permanent is controlled by whoever the
/// control-changing effects left say, a copy effect's has the values it had
/// without it again, and the rest simply stop applying.
pub(crate) fn end_effects(s: &mut GameState, ends: impl Fn(&Duration) -> bool) {
    end_effects_where(s, |e| ends(&e.duration));
    // Rule 603.7b: and the delayed triggered abilities lasting as long.
    s.delayed_triggers.retain(|d| {
        !matches!(&d.at, crate::state::DelayedAt::WheneverForAsLongAs {
            duration: Some(duration),
            ..
        } if ends(duration))
    });
}

/// Rule 116.2c: the continuous effects named `key` end, as their
/// controller paid to end them.
pub(crate) fn end_keyed_effects(s: &mut GameState, key: u64) {
    end_effects_where(s, |e| e.key == Some(key));
    end_lapsed_durations(s);
    control::settle(s);
}

/// `end_effects` for the effects matching `ends`.
pub(crate) fn end_effects_where(
    s: &mut GameState,
    ends: impl Fn(&crate::state::ContinuousEffect) -> bool,
) {
    if !s.continuous_effects.iter().any(&ends) {
        return;
    }
    // Rule 613.7: an object's copy effects each keep the values it had
    // before them. When one ends under a later one, the later one still
    // decides, and what comes back as that ends is what this one replaced.
    let mut ended = vec![];
    s.continuous_effects.retain(|e| {
        if ends(e) {
            ended.push(e.clone());
        }
        !ends(e)
    });
    for e in ended.into_iter().rev() {
        // Rule 113.1b: a player no longer has the abilities it gave.
        if let ContinuousEffectKind::PlayerAbilities { holder } = e.kind {
            s.command.retain(|c| *c != holder);
            s.objects.remove(&holder);
            continue;
        }
        let ContinuousEffectKind::CopyEnds {
            card,
            original,
            choices,
            components,
        } = e.kind
        else {
            continue;
        };
        let Some(id) = e.affected.first().copied() else {
            continue;
        };
        let later = s.continuous_effects.iter_mut().find(|l| {
            l.timestamp > e.timestamp
                && l.affected.first() == Some(&id)
                && matches!(l.kind, ContinuousEffectKind::CopyEnds { .. })
        });
        if let Some(later) = later {
            later.kind = ContinuousEffectKind::CopyEnds {
                card,
                original,
                choices,
                components,
            };
        } else if let Some(obj) = s.object_mut(id)
            && obj.is_on_battlefield()
        {
            crate::mechanics::merge::copy_ended(
                obj,
                *card,
                original.map(|o| *o),
                components,
                *choices,
            );
        }
    }
    // Rule 613.1b: control goes to whoever the effects left say.
    control::settle(s);
}

/// Rule 611.2b: whether a "for as long as" duration holds now (other
/// durations always do until their end is reached).
pub(crate) fn duration_holds(s: &GameState, d: &Duration) -> bool {
    match d {
        Duration::WhileOnBattlefield(id) => s.object(*id).is_some_and(|o| o.is_on_battlefield()),
        // Rules 611.2b / 708.2: ends as it's turned face down. Rule 702.26f:
        // no "for as long as" duration, so phasing out doesn't end it.
        Duration::UntilTurnedFaceDown(id) => s
            .object(*id)
            .is_some_and(|o| matches!(o.zone, Zone::Battlefield | Zone::PhasedOut) && !o.face_down),
        Duration::WhileControlledBy { object, player } => s
            .object(*object)
            .is_some_and(|o| o.is_on_battlefield() && o.controller == *player),
        Duration::WhileMonarch(player) => s.monarch == Some(*player),
        // Rule 611.2b: judged now, never by last known information (400.7).
        Duration::WhileMatches {
            object,
            filter,
            controller,
            source,
            this_turn: _,
        } => {
            s.object(*object).is_some()
                && crate::engine::targets::object_matches(
                    s,
                    filter,
                    *object,
                    Asker::new(*controller, Some(*source)),
                )
        }
        // Checked between resolutions: once it has begun to resolve it's
        // done, and one that left the stack never will.
        Duration::WhileResolving { spell, began } => {
            s.paused_resolution.is_some() || (!began && s.is_spell_on_stack(*spell))
        }
        _ => true,
    }
}

/// Rule 611.2b: ends the "for as long as" effects and play permissions
/// whose condition no longer holds: their source left the battlefield or
/// changed controller, or (607.2a) exiled another card with it.
pub(crate) fn end_lapsed_durations(s: &mut GameState) {
    // Rule 611.2b: and those of abilities waiting on the stack.
    crate::engine::resolve::end_lapsed_stack_durations(s);
    // Rule 702.95e: soulbond pairings end the same way.
    crate::mechanics::soulbond::end_broken_pairs(s);
    // Rule 611.2b: "it can't phase in for as long as ..." too.
    crate::mechanics::phasing::end_lapsed_holds(s);
    // Rule 701.54a: a Ring-bearer another player gained control of isn't one.
    crate::mechanics::ring::end_lost_bearers(s);
    // Rules 603.7b / 611.2b: a "for as long as" delayed triggered ability
    // whose duration is over is gone.
    let lapsed_delayed: Vec<bool> = s
        .delayed_triggers
        .iter()
        .map(|d| match &d.at {
            crate::state::DelayedAt::WheneverForAsLongAs {
                duration: Some(duration),
                ..
            } => !duration_holds(s, duration),
            _ => false,
        })
        .collect();
    if lapsed_delayed.contains(&true) {
        let mut lapsed = lapsed_delayed.into_iter();
        s.delayed_triggers
            .retain(|_| !lapsed.next().unwrap_or(false));
    }
    let lapsed: Vec<Duration> = s
        .continuous_effects
        .iter()
        .map(|e| &e.duration)
        .filter(|d| !duration_holds(s, d))
        .cloned()
        .collect();
    if !lapsed.is_empty() {
        end_effects(s, |d| lapsed.contains(d));
    }
    let ended: Vec<usize> = s
        .play_permissions
        .iter()
        .enumerate()
        .filter(|(_, p)| match (p.until, p.source) {
            (PlayUntil::WhileYouControlSource, Some(source)) => !duration_holds(
                s,
                &Duration::WhileControlledBy {
                    object: source,
                    player: p.player,
                },
            ),
            // Rule 611.2b: the source left the battlefield.
            (PlayUntil::WhileSourceOnBattlefield, Some(source)) => {
                !duration_holds(s, &Duration::WhileOnBattlefield(source))
            }
            // Another card was exiled with the source after this one.
            (PlayUntil::UntilSourceExilesAnother, Some(source)) => {
                s.object(source).is_some_and(|o| {
                    o.exiled_with
                        .iter()
                        .position(|c| *c == p.card)
                        .is_some_and(|i| i + 1 < o.exiled_with.len())
                })
            }
            _ => false,
        })
        .map(|(i, _)| i)
        .collect();
    for i in ended.into_iter().rev() {
        s.play_permissions.remove(i);
    }
}
