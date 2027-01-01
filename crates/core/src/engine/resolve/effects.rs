//! Executing each instruction of a resolving spell or ability (rules
//! 608.2c, 609.1) and the helpers they share.

mod chance;
mod choosing;
mod combat;
mod counters;
mod damage_and_life;
mod hand_and_library;
mod instructions;
mod keyword_actions;
mod mana;
mod moving;
mod on_the_stack;
mod paying;
mod permanents;
mod playing;
mod tokens;
mod turns_and_game;

use super::Progress;
use super::context::{
    amount, first_object, moved, object_ids, objects_as_known, players, searched_libraries,
};
use crate::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use crate::effect::{
    Amount, CardDestination, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use crate::engine::ask::{Shown, ask, option_of};
use crate::engine::asker::Asker;
use crate::engine::damage::DamageTarget;
use crate::engine::zones::discard;
use crate::engine::{targets, triggers, zones};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::object::CounterKind;
use crate::stack::{StackEntry, StackSource};
use crate::state::{
    ContinuousEffect, ContinuousEffectKind, Decision, Duration, EffectChoice, GameState, Outcome,
    ResolutionContext,
};
use crate::target::{ObjectFilter, Target, Together};
use crate::visibility::RevealEnds;
use crate::zone::Zone;
use std::collections::VecDeque;

/// Rule 608.2h: requirements on objects chosen together, with their amounts
/// computed as the choice is offered.
fn fixed_together(s: &GameState, ctx: &ResolutionContext, together: &[Together]) -> Vec<Together> {
    together
        .iter()
        .map(|t| match t {
            // Rules 205.2a / 608.2h: the card types, found now, each a
            // description a different chosen object matches.
            Together::OnePerCardTypeAmongEvents { .. } => Together::EachMatchesADifferent(
                crate::engine::targets::card_type_filters(s, t, ctx),
            ),
            other => ctx.capture(s, other),
        })
        .collect()
}

/// Rule 500.8: an additional combat phase (with the identity `id`)
/// followed by an additional main phase (505.1a: a postcombat one),
/// directly after the current main phase.
pub(crate) fn add_combat_and_main_phase(s: &mut GameState, id: u64) {
    let step = s.turn.step;
    if s.turn.phases_after.is_empty() {
        let then = step.next().expect("a main phase has a next step");
        s.turn.phases_after.push(then);
    }
    s.turn.phases_after.push(crate::turn::Step::PostcombatMain);
    s.turn
        .phases_after
        .push(crate::turn::Step::BeginningOfCombat);
    s.turn.extra_combat_ids.push(id);
    s.turn.extra_combat_attackers.push(None);
}

/// Rule 505.1: which main phase of this turn the current one is (1 for
/// the first, the precombat main phase), or how many have begun outside a
/// main phase. A main phase a test position starts in, whose beginning
/// wasn't recorded, counts.
pub(crate) fn main_phase_number(s: &GameState) -> u32 {
    let begun = s.history.this_turn.count(
        crate::event::EventKind::StepBegan,
        |e| matches!(e, crate::event::GameEvent::StepBegan { step, .. } if step.is_main()),
    ) as u32;
    if s.turn.step.is_main() {
        begun.max(1)
    } else {
        begun
    }
}

/// Rules 305.1 / 305.9: `p` plays the land `card` as an effect resolves
/// (with the face up it's played by, 712.9): it's put onto the battlefield
/// without using the stack and, 305.2a, counts as one of their land plays.
/// The caller checked that they can (`casting::may_play_land_now`).
pub(crate) fn play_land_by_effect(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    p: PlayerId,
    card: ObjectId,
) {
    let from = s.object(card).map(|o| o.zone).unwrap_or(Zone::Exile);
    s.log(msg!(
        "log-plays",
        player = s.player_arg(p),
        card = s.name_arg(card)
    ));
    let land = zones::play_land_onto_battlefield(s, card, p);
    if let Some(land) = land {
        triggers::fire(
            s,
            crate::event::GameEvent::LandPlayed {
                player: p,
                land,
                from,
                permitted_by: None,
            },
        );
        ctx.last_count = Some(1);
        moved(s, ctx, vec![land]);
    }
}

pub(super) fn add_continuous(
    s: &mut GameState,
    kind: ContinuousEffectKind,
    affected: Vec<ObjectId>,
) {
    add_continuous_with(s, kind, affected, Duration::UntilEndOfTurn);
}

/// Rules 610.5 / 611.2f: a spell gains an ability as it's cast (until end
/// of turn: past its time on the stack).
pub(crate) fn grant_until_end_of_turn(s: &mut GameState, id: ObjectId, ability: Ability) {
    add_continuous(
        s,
        ContinuousEffectKind::GainAbility(Box::new(ability)),
        vec![id],
    );
}

/// Rule 613.1f: an object (a spell or permanent) gains a keyword until end
/// of turn.
pub(crate) fn grant_keyword_until_end_of_turn(
    s: &mut GameState,
    id: ObjectId,
    keyword: crate::ability::Keyword,
) {
    grant_ability_until_end_of_turn(s, id, Ability::Keyword(keyword));
}

/// Rule 613.1f: the object gains the ability until end of turn.
pub(crate) fn grant_ability_until_end_of_turn(s: &mut GameState, id: ObjectId, ability: Ability) {
    add_continuous(
        s,
        ContinuousEffectKind::GainAbility(Box::new(ability)),
        vec![id],
    );
}

/// Rule 611.2: a continuous effect from a resolving spell or ability, with
/// its timestamp (613.7).
pub(crate) fn add_continuous_with(
    s: &mut GameState,
    kind: ContinuousEffectKind,
    affected: Vec<ObjectId>,
    duration: Duration,
) {
    // Objects that already left (rule 400.7) can't be affected.
    let affected: Vec<ObjectId> = affected
        .into_iter()
        .filter(|id| s.objects.contains_key(id))
        .collect();
    if affected.is_empty() {
        return;
    }
    // Rule 113.11: the part of it that would add an ability an object
    // can't have doesn't apply to that object, then or later; its other
    // parts still do.
    let bans: Vec<Vec<crate::ability::Keyword>> = affected
        .iter()
        .map(|id| crate::layers::banned_keywords(s, *id))
        .collect();
    let parts: Vec<(ContinuousEffectKind, Vec<ObjectId>)> = if bans.iter().all(Vec::is_empty) {
        vec![(kind, affected)]
    } else {
        let mut parts: Vec<(ContinuousEffectKind, Vec<ObjectId>)> = vec![];
        for (id, banned) in affected.into_iter().zip(bans) {
            let Some(kind) = without_abilities(&kind, |a| crate::layers::loses_keyword(a, &banned))
            else {
                continue;
            };
            match parts.iter_mut().find(|(k, _)| *k == kind) {
                Some((_, ids)) => ids.push(id),
                None => parts.push((kind, vec![id])),
            }
        }
        parts
    };
    for (kind, affected) in parts {
        let timestamp = s.next_timestamp;
        s.next_timestamp += 1;
        let origin = s.resolving_origin();
        s.continuous_effects.push(ContinuousEffect {
            origin,
            kind,
            affected,
            duration: duration.clone(),
            timestamp,
            key: None,
        });
    }
}

/// `kind` without the abilities it would add that `drop` names; `None`
/// when it would add only those and do nothing else.
fn without_abilities(
    kind: &ContinuousEffectKind,
    drop: impl Fn(&Ability) -> bool,
) -> Option<ContinuousEffectKind> {
    match kind {
        ContinuousEffectKind::GainAbility(a) if drop(a) => None,
        ContinuousEffectKind::Characteristics(c) => {
            let mut c = c.clone();
            c.add_abilities.retain(|a| !drop(a));
            (c != Default::default()).then_some(ContinuousEffectKind::Characteristics(c))
        }
        other => Some(other.clone()),
    }
}

/// Rule 701.24a: shuffle a library, as an effect instructs.
pub(super) fn shuffle_library(s: &mut GameState, player: PlayerId) {
    zones::shuffle_library(s, player);
    s.log(msg!("log-shuffles", player = s.player_arg(player)));
}

/// Moves a chosen card where an effect says; returns the object it became.
/// `cause` is the controller of the resolving spell or ability (a card put
/// from a hand into a graveyard is discarded by it, rule 701.9a).
pub(super) fn put_card(
    s: &mut GameState,
    player: PlayerId,
    id: ObjectId,
    destination: &CardDestination,
    source: ObjectId,
    cause: PlayerId,
) -> Option<ObjectId> {
    let obj = s.object(id)?;
    let owner = obj.owner;
    match destination {
        CardDestination::Hand => {
            if obj.zone != Zone::Hand(owner) {
                zones::move_object(s, id, Zone::Hand(owner))
            } else {
                Some(id)
            }
        }
        CardDestination::Battlefield => zones::move_to_battlefield(s, id, player, false),
        // Rule 110.5b: it enters tapped (as replacement effects allow).
        CardDestination::BattlefieldTapped => {
            s.object_mut(id)?.put_onto_battlefield_tapped = true;
            let entered = zones::move_to_battlefield(s, id, player, false);
            if entered.is_none()
                && let Some(o) = s.object_mut(id)
            {
                o.put_onto_battlefield_tapped = false;
            }
            entered
        }
        CardDestination::Graveyard => {
            if obj.zone == Zone::Hand(owner) {
                // Rules 701.9a / 614.1a: discarded, caused by the resolving
                // spell or ability ("if an opponent causes you to discard").
                discard(s, owner, id, Some(cause))
            } else {
                zones::move_object(s, id, Zone::Graveyard(owner))
            }
        }
        CardDestination::Exile => zones::move_object(s, id, Zone::Exile),
        // Rule 406.3: exiled face down, it has no characteristics there.
        CardDestination::ExileFaceDown => {
            // Rule 406.3: the player who was instructed or allowed to look
            // at the card and exiled it face down may keep looking at it
            // while it remains exiled (not for its being in their hand).
            let looked = s.looked_at_by_instruction(id, player);
            let new = zones::exile_face_down(s, id)?;
            if looked {
                crate::visibility::show(s, &[new], Some(player), RevealEnds::LeavesZone);
            }
            Some(new)
        }
        // Rule 702.75a: face down, with the source, which lets whoever
        // controls it look at the card (406.3: and the player who looked
        // at it keeps looking).
        CardDestination::Hideaway => {
            let new = put_card(
                s,
                player,
                id,
                &CardDestination::ExileFaceDown,
                source,
                cause,
            )?;
            if let Some(o) = s.object_mut(new) {
                o.hidden_away = true;
            }
            if let Some(src) = s.object_mut(source) {
                src.exiled_with.push(new);
            }
            Some(new)
        }
        CardDestination::BattlefieldAttachedToSource => {
            zones::move_to_battlefield_attached(s, id, player, source)
        }
        CardDestination::BattlefieldFaceDown(kind) => {
            crate::mechanics::face_down::put_onto_battlefield(s, id, player, *kind, false)
        }
        CardDestination::TopOfLibrary => zones::move_object(s, id, Zone::Library(owner)),
        // Rule 401.4: one card alone needs no order (several are ordered
        // by their owner before they move, `EffectChoice::OrderCards`).
        CardDestination::BottomOfLibraryAnyOrder => zones::move_to_library_bottom(s, id),
        // Rule 701.20b: revealed, it stays where it is.
        CardDestination::Stay => Some(id),
        // Rule 406.3: a face-down card in exile turned face up stays the
        // same object.
        CardDestination::FaceUp => {
            if obj.zone == Zone::Exile && obj.face_down {
                s.object_mut(id)?.face_down = false;
                s.log(msg!("log-turned-face-up", card = s.name_arg(id)));
            }
            Some(id)
        }
        // Rule 607.2: the card is exiled "with" the source for its linked ability.
        CardDestination::ExileWithSource => {
            let new = zones::move_object(s, id, Zone::Exile)?;
            link_to_source(s, source, |src| src.exiled_with.push(new));
            Some(new)
        }
    }
}

/// Rules 701.23b, 701.23d: whether the text states no quality of the cards
/// looked for: just "a card", or "two cards".
pub(crate) fn is_any_card(filter: &ObjectFilter, together: &[Together]) -> bool {
    use crate::target::Predicate;
    together.is_empty()
        && filter
            .all
            .iter()
            .all(|p| matches!(p, Predicate::Owner(_) | Predicate::Controller(_)))
}

/// Rule 701.20a: every card with a stated quality put into a hidden zone is
/// revealed on the way ("search your library for a creature card, reveal it,
/// then shuffle and put that card on top", "you may reveal an Ally card from
/// among them and put it into your hand"); just "a card" isn't.
fn reveals_chosen(
    destination: &CardDestination,
    filter: &ObjectFilter,
    together: &[Together],
) -> bool {
    matches!(
        destination,
        CardDestination::Hand
            | CardDestination::TopOfLibrary
            | CardDestination::BottomOfLibraryAnyOrder
    ) && !is_any_card(filter, together)
}

/// Rules 303.4f / 701.3a: `chooser` chooses one of these players, whom the
/// Aura `aura` can enchant, and it becomes attached to them.
pub(crate) fn attach_to_a_player(
    s: &mut GameState,
    aura: ObjectId,
    chooser: PlayerId,
    candidates: &[PlayerId],
) -> Option<PlayerId> {
    let player = match candidates {
        [] => return None,
        [only] => *only,
        _ => {
            let question = Decision::ChoosePlayer {
                player: chooser,
                candidates: candidates.to_vec(),
                object: aura,
                chosen_player: true,
                protector: false,
            };
            let options: Vec<usize> = (0..candidates.len()).collect();
            candidates[ask(s, question, Shown::Now, |_, answer| {
                option_of(&options, answer)
            })?]
        }
    };
    if s.object(aura)?.attached_to_player != Some(player) {
        zones::attach_to_player(s, aura, player);
    }
    Some(player)
}

/// Rules 113.6 / 608.2g: "while you're searching your library, you may cast
/// this card from your library": before `search` (the instruction being
/// followed, in which `searcher` looks at their own library's cards
/// `looked`) finds anything, they may cast those among them; the search then
/// starts again without them. Whether it's put off that way.
fn casts_while_searching(
    s: &GameState,
    ctx: &mut ResolutionContext,
    searcher: PlayerId,
    looked: &[ObjectId],
    search: &Effect,
    queue: &mut VecDeque<Effect>,
) -> bool {
    if let Some(last_chosen) = ctx.cast_before_searching.take() {
        ctx.last_chosen = last_chosen;
        return false;
    }
    let castable: Vec<ObjectId> = s
        .player(searcher)
        .library
        .iter()
        .copied()
        .filter(|id| looked.contains(id))
        .filter(|id| {
            s.ability_list(*id).contains(&Ability::Static(
                crate::ability::StaticAbility::CastWhileSearchingLibrary,
            ))
        })
        .collect();
    if castable.is_empty() {
        return false;
    }
    ctx.cast_before_searching = Some(ctx.last_chosen.clone());
    queue.push_front(search.clone());
    queue.push_front(Effect::performed_by(
        PlayerRef::Specific(searcher),
        Effect::CastAnyNumber {
            what: Objects::Matching(
                ObjectFilter::in_zone(crate::target::FilterZone::Any)
                    .with(crate::target::Predicate::ObjectIn(castable)),
            ),
            free: false,
            max: None,
            play_lands: false,
            spells: None,
            max_total_mana_value: None,
            exiled_instead_of_graveyard: false,
        },
    ));
    true
}

/// Rule 701.23a: `searcher` searched `owner`'s library (701.23f: also when
/// the search is replaced with searching part of it).
fn searched_event(s: &mut GameState, searcher: PlayerId, owner: PlayerId) {
    triggers::fire(
        s,
        crate::event::GameEvent::Searched {
            player: searcher,
            owner,
        },
    );
}

/// `put_rest` for a search of several zones (`CardSource::Several`): the
/// libraries searched are shuffled ("if you search your library this way,
/// shuffle", rule 701.23a), and the other unchosen cards stay where they
/// are.
#[must_use]
pub(super) fn put_rest_searched(
    s: &mut GameState,
    libraries: &[PlayerId],
    rest: Vec<ObjectId>,
    destination: RestDestination,
) -> Vec<Effect> {
    match destination {
        RestDestination::ShuffleLibrary => {
            for p in libraries {
                shuffle_library(s, *p);
            }
            vec![]
        }
        other => {
            let owner = libraries.first().copied().unwrap_or(PlayerId(0));
            put_rest(s, owner, rest, other)
        }
    }
}

/// Rules 614.1a / 601.3 / 609.4b: if an effect has `searcher` exile each
/// card they find while searching their library
/// (`StaticAbility::FoundCardsExiled`), exiles `found` and lets the
/// effect's controller play them while they stay exiled. Whether it did.
///
/// Of several such effects, the owner of the cards chooses one (616.1); in
/// a two-player game they're all the other player's, so they do the same.
pub(super) fn exile_found_cards(s: &mut GameState, searcher: PlayerId, found: &[ObjectId]) -> bool {
    let Some((_, by, source)) = s
        .player_statics_with_sources(searcher, |st| {
            matches!(st, crate::ability::StaticAbility::FoundCardsExiled)
        })
        .into_iter()
        .next_back()
    else {
        return false;
    };
    let exiled: Vec<ObjectId> = found
        .iter()
        .filter_map(|id| zones::move_object(s, *id, Zone::Exile))
        .collect();
    let mut ctx = ResolutionContext::new(by, source.unwrap_or(ObjectId(u32::MAX)));
    let may_play = Effect::MayPlay {
        what: Objects::Matching(
            ObjectFilter::in_zone(crate::target::FilterZone::Exile)
                .with(crate::target::Predicate::ObjectIn(exiled)),
        ),
        choose: None,
        until: crate::effect::PlayUntil::WhileExiled,
        free: false,
        cast_only: false,
        terms: crate::effect::PlayTerms {
            any_color: true,
            ..Default::default()
        },
    };
    let _ = step(s, &may_play, &mut ctx, &mut VecDeque::new());
    true
}

/// Rules 701.20a / 701.23a / 608.2d: the cards chosen among those looked
/// at go to `destination`, the others to `rest`; the chosen cards, where
/// they went, are "those cards" for what follows (400.7j).
#[allow(clippy::too_many_arguments)]
pub(super) fn put_chosen_cards(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    player: PlayerId,
    chosen: Vec<ObjectId>,
    looked: Vec<ObjectId>,
    destination: CardDestination,
    rest: RestDestination,
    shuffles: Option<Vec<PlayerId>>,
) -> Vec<Effect> {
    // Rule 701.23a: the search is over once the cards are found.
    let searcher = s.searching.take();
    let source = ctx.source;
    // Whose library was looked at (a search shuffles that one).
    let library_owner = looked
        .first()
        .and_then(|id| s.object(*id))
        .map_or(player, |o| o.owner);
    let unchosen: Vec<ObjectId> = looked
        .into_iter()
        .filter(|id| !chosen.contains(id))
        .collect();
    // Rule 608.2c: "shuffle and put that card on top" — the library
    // is dealt with before the chosen card goes on top, or the
    // shuffle would bury it (701.24g: a shuffled library with the
    // card in its position).
    let rest_first = destination == CardDestination::TopOfLibrary;
    let put_unchosen = |s: &mut GameState, unchosen: Vec<ObjectId>| match &shuffles {
        Some(libraries) => put_rest_searched(s, libraries, unchosen, rest),
        None => put_rest(s, library_owner, unchosen, rest),
    };
    // Rule 614.1a: "they exile each card they find" replaces where the cards
    // would go; what follows can't find them there.
    if searcher.is_some_and(|p| exile_found_cards(s, p, &chosen)) {
        if destination == CardDestination::Stay {
            ctx.last_chosen.clear();
        }
        moved(s, ctx, vec![]);
        let mut follow = put_unchosen(s, unchosen);
        if !follow.is_empty() {
            follow.push(Effect::LastMovedAre(vec![]));
        }
        return follow;
    }
    let mut follow = vec![];
    // Who knew each chosen card before the rest was shuffled under it: they
    // know it where it's put (608.2c "shuffle and put that card on top";
    // 401.2: no longer looked at, still known).
    let knew: Vec<Vec<PlayerId>> = if rest_first {
        chosen
            .iter()
            .map(|id| crate::visibility::knowers(s, *id))
            .collect()
    } else {
        vec![]
    };
    if rest_first {
        follow = put_unchosen(s, unchosen.clone());
    }
    let mut arrived = vec![];
    // Rules 701.9a / 614.1a: a card put from its owner's hand into their
    // graveyard is discarded; when an effect lets the owner put it on top
    // of their library instead, it's discarded once they've chosen, after
    // the rest (`Effect::DiscardChosen`), "the discarded cards" then.
    let mut discards: Vec<(PlayerId, Vec<ObjectId>)> = vec![];
    // Rule 603.6a: cards put onto the battlefield together enter at the same
    // time: each sees the others enter. (A destination in another zone
    // enters nothing: the batch stays empty.)
    let together = chosen.len() > 1 && s.simultaneous_entries.is_none();
    if together {
        s.simultaneous_entries = Some(vec![]);
    }
    // Rule 110.2a: the player told to put the chosen cards onto the
    // battlefield (the chooser) controls them.
    // Rule 401.4: of several cards put on top of a library, the first chosen
    // ends up on top, as everywhere cards are ordered
    // (`EffectChoice::OrderCards`): it goes there last.
    let mut order: Vec<(usize, &ObjectId)> = chosen.iter().enumerate().collect();
    if rest_first {
        order.reverse();
    }
    for (i, id) in order {
        if destination == CardDestination::Graveyard
            && let Some(owner) = s
                .object(*id)
                .filter(|o| o.zone == Zone::Hand(o.owner))
                .map(|o| o.owner)
            && super::choices::may_put_discards_on_library(s, owner, &[*id], ctx.controller)
        {
            match discards.iter_mut().find(|(p, _)| *p == owner) {
                Some((_, cards)) => cards.push(*id),
                None => discards.push((owner, vec![*id])),
            }
            continue;
        }
        let put = put_card(s, player, *id, &destination, source, ctx.controller);
        if let (Some(new), Some(knew)) = (put, knew.get(i)) {
            crate::visibility::learn(s, new, knew);
        }
        arrived.extend(put);
    }
    if together {
        zones::finish_simultaneous_entries(s);
    }
    if rest_first {
        arrived.reverse();
        // Rule 401.4: the order is theirs to know, whoever saw the cards.
        crate::visibility::placed_together(s, &arrived, crate::visibility::Arranged::By(player));
    }
    ctx.last_count = Some(arrived.len() as i32);
    // "The cards revealed this way" (they stayed where they were).
    if destination == CardDestination::Stay {
        ctx.last_chosen = arrived.clone();
    }
    ctx.last_moved = arrived.clone();
    if !rest_first {
        follow = put_unchosen(s, unchosen);
    }
    // Rule 401.4: the rest ordered on the bottom next, then the chosen
    // cards are what this moved again.
    if !follow.is_empty() {
        follow.push(Effect::LastMovedAre(arrived));
    }
    follow.extend(
        discards
            .into_iter()
            .map(|(player, cards)| Effect::DiscardChosen { player, cards }),
    );
    follow
}

/// Queues what `put_rest` left to follow, then makes `keep` the objects
/// the instruction moved again.
fn queue_follow_ups(queue: &mut VecDeque<Effect>, follow: Vec<Effect>, keep: Vec<ObjectId>) {
    if follow.is_empty() {
        return;
    }
    queue.push_front(Effect::LastMovedAre(keep));
    for e in follow.into_iter().rev() {
        queue.push_front(e);
    }
}

/// Puts the looked-at cards that weren't chosen where the effect says;
/// `player` owns the library that was looked at (the one a search
/// shuffles). Returns what's still to follow for it: ordering the cards
/// put on the bottom "in any order" (rule 401.4), a choice, with the
/// objects the instruction moved (`Objects::LastMoved`) kept as they were.
#[must_use]
pub(super) fn put_rest(
    s: &mut GameState,
    player: PlayerId,
    rest: Vec<ObjectId>,
    destination: RestDestination,
) -> Vec<Effect> {
    match destination {
        RestDestination::BottomOfLibraryAnyOrder if rest.len() > 1 => {
            return vec![
                Effect::LastMovedAre(rest),
                Effect::PutIntoLibrary {
                    what: Objects::LastMoved,
                    position: LibraryPosition::BottomInAnyOrder,
                },
            ];
        }
        RestDestination::BottomOfLibraryAnyOrder => {
            for id in rest {
                zones::move_to_library_bottom(s, id);
            }
        }
        RestDestination::ShuffleLibrary => shuffle_library(s, player),
        RestDestination::Stay => {}
        RestDestination::BottomOfLibraryRandomOrder => {
            let mut rest = rest;
            s.rng.shuffle(&mut rest);
            let placed: Vec<ObjectId> = rest
                .into_iter()
                .filter_map(|id| zones::move_to_library_bottom(s, id))
                .collect();
            // Rule 401.4: nobody knows which is where.
            crate::visibility::placed_together(s, &placed, crate::visibility::Arranged::Randomly);
        }
        RestDestination::Graveyard => {
            for id in rest {
                if let Some(owner) = s.object(id).map(|o| o.owner) {
                    zones::move_object(s, id, Zone::Graveyard(owner));
                }
            }
        }
        // Rule 406.1: "exile the rest".
        RestDestination::Exile => {
            for id in rest {
                zones::move_object(s, id, Zone::Exile);
            }
        }
        // Rule 608.2c: "put the rest into your hand".
        RestDestination::Hand => {
            for id in rest {
                if let Some(owner) = s.object(id).map(|o| o.owner) {
                    zones::move_object(s, id, Zone::Hand(owner));
                }
            }
        }
    }
    vec![]
}

/// Rule 701.3a: attaches `what` to `to` if that's legal
/// (`targets::can_attach`). Otherwise it doesn't move: an Aura that can't
/// legally enchant it (303.4j), an Equipment that can't equip it (301.5b).
/// Rule 701.3b: attaching it to what it's already attached to does
/// nothing, and neither does attaching an object that isn't an Aura or
/// Equipment. Returns whether it became attached to `to`.
pub(super) fn attach(s: &mut GameState, what: ObjectId, to: ObjectId, as_creature: bool) -> bool {
    let Some(obj) = s.object(what).filter(|o| o.is_on_battlefield()) else {
        return false;
    };
    if obj.attached_to == Some(to) {
        return false;
    }
    let legal = targets::can_attach(s, what, to, obj.controller, as_creature);
    if legal {
        s.log(msg!(
            "log-attached-to",
            card = s.name_arg(what),
            to = s.name_arg(to)
        ));
        zones::attach(s, what, to);
    }
    legal
}

/// Rule 701.14a: each creature deals damage equal to its power to the other.
/// Rules 120.4a / 120.10: how much of the damage `source` deals `id` (now,
/// before it's dealt) isn't excess: lethal damage to a creature (with the
/// damage already marked; any nonzero amount from a source with
/// deathtouch, 702.2c) or a planeswalker's loyalty, the smaller of those
/// for an object that is both (its excess is the greater). `None`: neither.
fn excess_threshold(s: &GameState, source: ObjectId, id: ObjectId) -> Option<i32> {
    let chars = s.characteristics_arc(id);
    let is = |t| chars.as_ref().is_some_and(|c| c.has_type(t));
    let mut thresholds = vec![];
    if is(crate::card::CardType::Creature) {
        let lethal = crate::engine::damage::lethal_damage_left(
            s,
            id,
            s.object(id).map(|o| o.damage).unwrap_or(0),
        );
        let deathtouch = crate::engine::damage::source_has_deathtouch(s, source);
        thresholds.push(if deathtouch { lethal.min(1) } else { lethal });
    }
    if is(crate::card::CardType::Planeswalker) {
        let loyalty = s
            .object(id)
            .map_or(0, |o| o.counter(&CounterKind::Loyalty) as i32);
        thresholds.push(loyalty);
    }
    // Rule 120.4a: beyond a battle's defense.
    if is(crate::card::CardType::Battle) {
        thresholds.push(crate::mechanics::battle::defense(s, id) as i32);
    }
    thresholds.into_iter().min()
}

/// Rules 120.4 / 120.10: deals the damage `dealt` (source, recipient,
/// amount) all at the same time (as replacement and prevention effects
/// modify it) and returns the excess damage of its last part: of the
/// damage that part's source actually dealt its recipient, what goes beyond
/// what was left of its threshold (`excess_threshold`, judged before the
/// damage) once the damage dealt to it by the parts before was counted;
/// never negative.
fn deal_measuring_excess(s: &mut GameState, dealt: Vec<(ObjectId, DamageTarget, i32)>) -> i32 {
    let last = match dealt.last() {
        Some(&(source, DamageTarget::Object(id), _)) => {
            excess_threshold(s, source, id).map(|t| (source, id, t))
        }
        _ => None,
    };
    let first = s.history.this_turn.len();
    crate::engine::damage::deal_simultaneously(
        s,
        dealt
            .into_iter()
            .map(|(source, target, n)| (source, target, n, false))
            .collect(),
    );
    let Some((source, id, threshold)) = last else {
        return 0;
    };
    let (mut by_source, mut total) = (0, 0);
    for e in s.history.this_turn.since(first) {
        if let crate::event::GameEvent::DamageDealt {
            source: from,
            object: Some(to),
            amount,
            ..
        } = e
            && *to == id
        {
            total += amount;
            if *from == source {
                by_source += amount;
            }
        }
    }
    by_source.min((total - threshold).max(0))
}

/// Rule 701.14a: the two creatures of each pair fight, all at the same
/// time. Returns the excess damage the last pair's second one was dealt
/// (rules 120.4a-b: "if [b] is dealt excess damage this way").
pub(super) fn fight(s: &mut GameState, pairs: &[(ObjectId, ObjectId)]) -> i32 {
    let mut fought = vec![];
    let mut damage = vec![];
    for &(a, b) in pairs {
        // Rule 701.14b: both must still be creatures on the battlefield.
        if !s.is_creature(a) || !s.is_creature(b) {
            continue;
        }
        // Rule 701.14a: each of them fights the other (701.14c: once,
        // fighting itself), whatever damage is dealt.
        fought.push((a, b));
        if a != b {
            fought.push((b, a));
        }
        // Rule 701.14c: a creature fighting itself takes twice its power.
        // Each deals its damage at the same time; the excess is that `b`
        // was dealt.
        damage.push((b, DamageTarget::Object(a), s.power(b).unwrap_or(0)));
        damage.push((a, DamageTarget::Object(b), s.power(a).unwrap_or(0)));
    }
    if damage.is_empty() {
        return 0;
    }
    for (object, other) in fought {
        triggers::fire(s, crate::event::GameEvent::Fought { object, other });
    }
    deal_measuring_excess(s, damage)
}

/// Rules 109.2 / 400.7: whether `id`, found as "this", is still what "put a
/// counter on this creature" means: not a new object the source became since,
/// nor the card it became by leaving the battlefield when that's what the
/// ability triggered on ("whenever a creature dies"), though an effect that
/// moves "this card" finds that one (400.7e). An ability that works in exile
/// does put counters on its card there (suspend).
fn still_what_it_was(s: &GameState, ctx: &ResolutionContext, id: ObjectId) -> bool {
    if id != ctx.source {
        return false;
    }
    let Some(obj) = s.object(id) else {
        return false;
    };
    let by_leaving = || {
        s.last_known
            .get(&id)
            .is_some_and(|was| was.is_on_battlefield())
            && (ctx.roles.object == Some(Target::Object(id))
                || ctx
                    .known(Name::GROUP)
                    .is_some_and(|group| group.objects.contains(&id)))
    };
    obj.is_on_battlefield() || !(matches!(obj.zone, Zone::Graveyard(_)) || by_leaving())
}

/// Rule 122.6: an effect of `by`'s puts counters on an object; replacement
/// effects (614.1a) may multiply the counters put on permanents their
/// controller controls. Returns how many were put.
pub(crate) fn put_counters(
    s: &mut GameState,
    id: ObjectId,
    counter: &crate::object::CounterKind,
    count: u32,
    by: PlayerId,
) -> u32 {
    put_counters_from(s, id, counter, count, by, CountersFrom::Effect)
}

/// What puts counters on something, as "if an effect would put one or more
/// counters" asks (rule 614.16).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CountersFrom {
    /// An effect, or a replacement effect.
    Effect,
    /// A cost being paid (118.1, 606.4), or the game itself: a turn-based
    /// action (703), combat damage among them.
    CostOrGame,
}

/// `put_counters`, by an effect or not.
pub(crate) fn put_counters_from(
    s: &mut GameState,
    id: ObjectId,
    counter: &crate::object::CounterKind,
    count: u32,
    by: PlayerId,
    from: CountersFrom,
) -> u32 {
    // Rule 122.1: counters can be on any object ("exile it with a stash
    // counter on it").
    let Some(obj) = s.object(id) else {
        return 0;
    };
    let controller = obj.controller;
    // Rule 113.6i: "can't have counters put on it".
    if s.cant_have_counters(id, counter) {
        s.log(msg!("log-cant-have-counters", card = s.name_arg(id)));
        return 0;
    }
    let count = doubled_counters(
        s,
        crate::target::Target::Object(id),
        controller,
        by,
        counter,
        count,
        from,
    );
    if count == 0 {
        return 0;
    }
    // Rule 613.7c: the new counters get a timestamp, and so does every
    // counter of that kind already there.
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    let obj = s.object_mut(id).unwrap();
    let total = obj.counters.entry(counter.clone()).or_insert(0);
    *total += count;
    let total = *total;
    obj.counter_timestamps.insert(counter.clone(), timestamp);
    let controller = Some(obj.controller);
    s.log(msg!(
        "log-gets-counters",
        card = s.name_arg(id),
        counters = crate::engine::log::counters(count, counter)
    ));
    // "Whenever one or more counters are put on ..." triggers.
    triggers::fire(
        s,
        crate::event::GameEvent::CountersPut {
            object: id,
            counter: counter.clone(),
            count,
            by,
            total,
            controller,
        },
    );
    count
}

/// Rule 614.1a: "it puts twice that many of those counters on that
/// permanent [or player] instead" / "that many plus one", each such effect
/// applied once (614.5, 616.1); `on` is the permanent or player getting
/// them, `controller` the one who chooses their order (616.1: the
/// affected object's controller, or the affected player), `by` the player
/// putting them (122.6). Rule 614.16: "if an effect would put" them applies
/// whether an effect or another replacement effect ("enters with ...
/// counters") puts the counters, and to no others (`from`).
pub(crate) fn doubled_counters(
    s: &mut GameState,
    on: crate::target::Target,
    controller: PlayerId,
    by: PlayerId,
    counter: &crate::object::CounterKind,
    count: u32,
    from: CountersFrom,
) -> u32 {
    // Rule 614.16: counters another replacement effect puts are an effect's.
    let mut event = (count, from);
    crate::engine::replacement::apply_all(
        s,
        &mut event,
        controller,
        on,
        |s, (count, _)| {
            let name = match on {
                crate::target::Target::Object(id) => s.name_arg(id),
                crate::target::Target::Player(p) => s.player_arg(p),
                crate::target::Target::Unchosen => msg!("list-nothing").into(),
            };
            msg!(
                "replacement-event-counters",
                count = *count,
                counter = crate::engine::log::counter(counter),
                target = name
            )
        },
        |s, (count, from)| {
            if *count == 0 {
                return vec![];
            }
            crate::engine::replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::CountersPut { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event:
                        ProposedEvent::CountersPut {
                            on: filter,
                            counter: kind,
                            by: putter,
                            on_players,
                            by_effect,
                        },
                    instead:
                        instead @ (Instead::Double
                        | Instead::Half { .. }
                        | Instead::Plus(_)
                        | Instead::Exactly { .. }),
                } if kind.as_ref().is_none_or(|k| k == counter)
                    && (!by_effect || *from == CountersFrom::Effect)
                    && GameState::who_ok(putter, by, src.controller)
                    && match on {
                        crate::target::Target::Object(id) => targets::object_matches(
                            s,
                            &filter,
                            id,
                            Asker::new(src.controller, Some(src.id)),
                        ),
                        // Rule 122.6: counters put on a player.
                        crate::target::Target::Player(p) => {
                            on_players.is_some_and(|who| GameState::who_ok(who, p, src.controller))
                        }
                        crate::target::Target::Unchosen => false,
                    } =>
                {
                    let instead = instead.evaluated(s, src.controller, src.id);
                    // An effect that follows happens as it applies.
                    let side_effects = matches!(instead, Instead::Exactly { then: Some(_), .. });
                    Some(
                        crate::engine::replacement::Applicable::of_static(
                            src,
                            index,
                            (instead, src.controller, src.id),
                        )
                        .with_side_effects(side_effects),
                    )
                }
                _ => None,
            })
            .collect()
        },
        |s, (count, from), (instead, controller, source)| {
            *count = modified_counter_count(*count, &instead);
            *from = CountersFrom::Effect;
            // Rule 614.1a: "instead [that many], and [effect]": the effect
            // is part of what replaces the event, followed for the
            // replacement's controller ("you can't get additional poison
            // counters this turn"), "that player" being the one getting
            // the counters.
            if let Instead::Exactly {
                then: Some(effect), ..
            } = instead
            {
                let mut ctx = crate::state::ResolutionContext::new(controller, source);
                if let crate::target::Target::Player(p) = on {
                    ctx.that_player = Some(p);
                }
                crate::engine::resolve::execute(s, &effect, &ctx);
            }
        },
    );
    event.0
}

/// Rule 614.1a: the number of counters (or cards milled) a "twice that
/// many" or "that many plus N" replacement makes it instead.
pub(crate) fn modified_counter_count(count: u32, instead: &Instead) -> u32 {
    match instead {
        Instead::Double => count * 2,
        // Rule 107.1a: rounded as the effect says.
        Instead::Half { round_up } => count / 2 + u32::from(*round_up && count % 2 == 1),
        Instead::Plus(_) => (count as i32 + instead.plus_n()).max(0) as u32,
        Instead::Exactly {
            count: Amount::Fixed(n),
            ..
        } => (*n).max(0) as u32,
        _ => count,
    }
}

/// The "twice that many ... instead" / "that many plus N instead"
/// replacement effects (614.1a) that apply to an event, N evaluated for
/// each effect's controller with its source as "this".
fn count_modifying_effects(
    s: &GameState,
    applies: impl Fn(&ProposedEvent, &crate::object::GameObject) -> bool,
) -> Vec<crate::engine::replacement::Applicable<Instead>> {
    let _layers = s.layer_session();
    crate::engine::replacement::static_effects(s, None)
        .into_iter()
        .filter_map(|(src, index, st)| match st {
            StaticAbility::Replace {
                event,
                instead: instead @ (Instead::Double | Instead::Plus(_)),
            } if applies(&event, src) => Some(crate::engine::replacement::Applicable::of_static(
                src,
                index,
                instead.evaluated(s, src.controller, src.id),
            )),
            _ => None,
        })
        .collect()
}

/// Rule 101.4: an instruction that has each of `who` choose and then
/// `action` (several players) gathers their choices first
/// (`ResolutionContext::simultaneous`); a single player acts at once.
fn begin_simultaneous(
    s: &GameState,
    ctx: &mut ResolutionContext,
    who: PlayerRef,
    action: crate::state::SimultaneousAction,
) {
    if matches!(who, PlayerRef::Specific(_)) {
        return;
    }
    let choosing = players(s, ctx, who).len() as u32;
    ctx.simultaneous = (choosing > 1).then(|| crate::state::SimultaneousBatch {
        action,
        players_left: choosing,
        chosen: vec![],
        to_library: vec![],
    });
}

/// The chosen objects (with who acts on each) and the cards to put on a
/// library instead, once they're all chosen.
type Gathered = (Vec<(PlayerId, ObjectId)>, Vec<ObjectId>);

/// Rule 101.4: `player` chose `chosen` for the simultaneous `action` being
/// gathered: they wait for the players after them, and all of them are
/// returned once the last has chosen (with the cards to put on a library
/// instead). Outside such a batch, `player`'s own at once.
fn gather_simultaneous(
    ctx: &mut ResolutionContext,
    action: crate::state::SimultaneousAction,
    player: PlayerId,
    chosen: Vec<ObjectId>,
    to_library: Vec<ObjectId>,
) -> Option<Gathered> {
    match ctx.simultaneous.as_mut().filter(|b| b.action == action) {
        Some(batch) => {
            batch
                .chosen
                .extend(chosen.into_iter().map(|id| (player, id)));
            batch.to_library.extend(to_library);
            batch.players_left = batch.players_left.saturating_sub(1);
            if batch.players_left > 0 {
                return None;
            }
            ctx.simultaneous.take().map(|b| (b.chosen, b.to_library))
        }
        None => Some((
            chosen.into_iter().map(|id| (player, id)).collect(),
            to_library,
        )),
    }
}

/// Rule 701.9a: `player` discards the cards they chose (those in
/// `to_library` onto the top of their library instead, 614.1a). Rule
/// 101.4: within "each player discards" (`ResolutionContext::simultaneous`)
/// they wait for the players after them, then all are discarded at once,
/// "the discarded cards" (400.7j) being every player's. Rule 701.9c: a card
/// put into a hidden zone unrevealed has no defined characteristics, so
/// it's no card anything can ask about, but it was discarded.
pub(super) fn player_discards(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    player: PlayerId,
    chosen: Vec<ObjectId>,
    to_library: Vec<ObjectId>,
) {
    let Some((chosen, to_library)) = gather_simultaneous(
        ctx,
        crate::state::SimultaneousAction::Discard,
        player,
        chosen,
        to_library,
    ) else {
        return;
    };
    let mut count = 0;
    let mut gone = vec![];
    for (p, id) in chosen {
        // Rule 701.21a: a permanent among them (`Effect::SacrificeOrDiscard`)
        // is sacrificed.
        if s.object(id).is_some_and(|o| o.is_on_battlefield()) {
            if let Some(new) = zones::sacrifice(s, id) {
                ctx.record_sacrifice(s, p, new);
                gone.push(new);
            }
        } else if to_library.contains(&id) {
            // Rule 701.20a: "you may reveal that card and put it on top of
            // your library instead": shown to every player as it goes,
            // so they know it on top (`visibility::learn`).
            let reveal = super::choices::discards_to_library_revealed(s, p, &[id], ctx.controller);
            if reveal {
                s.log(msg!(
                    "log-reveals",
                    player = s.player_arg(p),
                    card = s.name_arg(id)
                ));
                crate::visibility::show(s, &[id], None, RevealEnds::Effect);
            }
            if let Some(new) = zones::discard_to_library_top(s, p, id) {
                count += 1;
                if reveal {
                    let everyone: Vec<PlayerId> = s.players.iter().map(|pl| pl.id).collect();
                    crate::visibility::learn(s, new, &everyone);
                }
            }
        } else if let Some(new) = discard(s, p, id, Some(ctx.controller)) {
            count += 1;
            gone.push(new);
        }
    }
    ctx.last_count = Some(count);
    ctx.last_moved = gone;
}

/// Rule 701.21a: `player` sacrifices the permanents they chose. Rule 101.4:
/// within "each player sacrifices" (`ResolutionContext::simultaneous`)
/// they wait for the players after them, then all go at once.
/// Rules 607.2a / 607.2c: records on `source` what its ability exiled or
/// made, for its linked ability. If the source has left the battlefield, on
/// how it last existed there (603.10a): its "when this leaves" ability, still
/// waiting on the stack or triggered by this very move, finds it; the new
/// object the source became doesn't (400.7).
fn link_to_source(
    s: &mut GameState,
    source: ObjectId,
    mut link: impl FnMut(&mut crate::object::GameObject),
) {
    // Rule 114.2: an emblem it created refers to them too.
    for id in s.command.clone() {
        if let Some(emblem) = s.object_mut(id)
            && emblem.emblem_from == Some(source)
        {
            link(emblem);
        }
    }
    if let Some(o) = s.object_mut(source) {
        link(o);
        return;
    }
    let now = s.current_id(source);
    for id in std::iter::once(source).chain(now) {
        if let Some(old) = s.last_known.get_mut(&id) {
            link(old);
        }
    }
}

pub(super) fn player_sacrifices(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    player: PlayerId,
    chosen: Vec<ObjectId>,
) {
    let Some((chosen, _)) = gather_simultaneous(
        ctx,
        crate::state::SimultaneousAction::Sacrifice,
        player,
        chosen,
        vec![],
    ) else {
        return;
    };
    // Rule 608.2c: "that creature" is what this instruction sacrifices, not
    // an earlier one, even when this one sacrifices nothing.
    ctx.last_sacrificed = None;
    let mut gone = vec![];
    for (p, id) in chosen {
        if let Some(new) = zones::sacrifice(s, id) {
            ctx.record_sacrifice(s, p, new);
            gone.push(new);
        }
    }
    moved(s, ctx, gone);
}

/// Rule 707.2: the objects "a copy of [these]" copies, each with whether it's
/// copied as it last existed on the battlefield (rule 608.2h).
fn originals_to_copy(
    s: &GameState,
    ctx: &ResolutionContext,
    of: &Objects,
) -> Vec<(ObjectId, bool)> {
    match of {
        // "A copy of it" (this permanent) is a copy of it as it is or, once
        // it has left the battlefield, as it last existed there, not of the
        // new object it became (400.7). Likewise the object of the
        // triggering event ("whenever you sacrifice an artifact, ... a copy
        // of that artifact", 603.10a), not the card it became.
        Objects::This if !ctx.spell && s.last_known.contains_key(&ctx.source) => {
            vec![(ctx.source, true)]
        }
        // Rules 603.10a / 400.7: "that creature" is the permanent the event
        // was about, even after the card it became moved again ("exile it.
        // If you do, create a token that's a copy of that creature").
        what if names_event_object(ctx, what) => object_ids(s, ctx, of)
            .into_iter()
            .map(|id| (as_event_was_about(s, id), true))
            .collect(),
        // "Destroy [it] ... create a token that's a copy of it": a permanent
        // that just left the battlefield is copied as it last existed there
        // (its last known information is kept under the card it became).
        what => {
            let look_back = match what {
                Objects::LastMoved => true,
                Objects::Called(n) => ctx.known(*n).is_some_and(|o| o.moved),
                _ => false,
            };
            let ids = object_ids(s, ctx, of).into_iter();
            ids.map(|id| (id, look_back)).collect()
        }
    }
}

/// Rule 608.2k: whether `what` is an object the triggering event was about,
/// rather than one the ability chose or acted on.
fn names_event_object(ctx: &ResolutionContext, what: &Objects) -> bool {
    match what {
        Objects::Triggering | Objects::TriggeringOther => true,
        Objects::Target(i) => *i >= ctx.chosen_targets().len(),
        _ => false,
    }
}

/// The object a triggering event was about, followed back from the card it
/// became if that card moved again without last known information of its
/// own (rules 603.10a, 400.7): Kinzu's "exile it ... a copy of that
/// creature" after the dying creature's card was exiled from the graveyard.
fn as_event_was_about(s: &GameState, id: ObjectId) -> ObjectId {
    let mut at = id;
    while let Some(o) = s.object(at)
        && !o.is_on_battlefield()
        && !s.last_known.contains_key(&at)
        && let Some(prev) = o.former_id()
        && s.last_known.contains_key(&prev)
    {
        at = prev;
    }
    at
}

/// Rule 614.1a: what the optional replacement effect of `source`'s ability
/// number `ability` would do instead (the `Instead` inside its
/// `Instead::Optional`), as `EffectChoice::ApplyReplacement` asks about it;
/// `None` when that ability is no such effect.
pub(crate) fn optional_replacement(
    s: &GameState,
    source: ObjectId,
    ability: usize,
) -> Option<Instead> {
    crate::engine::replacement::static_effects(s, None)
        .into_iter()
        .filter(|(src, index, _)| src.id == source && *index == ability)
        .find_map(|(_, _, st)| match st {
            StaticAbility::Replace {
                instead: Instead::Optional(inner),
                ..
            } => Some(*inner),
            _ => None,
        })
}

/// Rule 614.1a: asks `player` whether to apply that optional replacement
/// effect to the event about to happen: 0 for not applying it, else 1, or
/// the way chosen of several (numbered from 1). `None` when that's still to
/// be answered. Where nobody can be asked (`ask::trial`), it isn't applied.
pub(crate) fn apply_optional(
    s: &mut GameState,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
) -> Option<usize> {
    if s.asking.supposing {
        return Some(0);
    }
    let ways = match optional_replacement(s, source, ability) {
        Some(Instead::OneOf(ways)) => ways.len(),
        _ => 1,
    };
    let question = Decision::EffectChoice {
        player,
        choice: EffectChoice::ApplyReplacement { source, ability },
    };
    let options: Vec<usize> = (0..=ways).collect();
    let answer = ask(s, question, Shown::Now, |_, answer| {
        option_of(&options, answer)
    })?;
    let log = if answer > 0 {
        msg!(
            "log-applies-replacement",
            player = s.player_arg(player),
            source = s.name_arg(source)
        )
    } else {
        msg!(
            "log-declines-replacement",
            player = s.player_arg(player),
            source = s.name_arg(source)
        )
    };
    s.log(log);
    Some(answer)
}

pub(super) fn log_mana(s: &mut GameState, player: PlayerId) {
    s.log(msg!(
        "log-adds-mana",
        player = s.player_arg(player),
        pool = {
            let pool = &s.player(player).mana_pool;
            if pool.is_empty() {
                crate::i18n::Arg::Message(msg!("mana-pool-empty"))
            } else {
                crate::i18n::Arg::Text(pool.to_string())
            }
        }
    ));
}

/// The color a resolving effect means by "that color" / "the chosen
/// color": the color of the mana it added, if it added colored mana ("add
/// one mana of any color; this becomes that color"), otherwise the one its
/// source chose last (`Effect::ChooseColor`, rule 608.2d).
pub(super) fn chosen_color(s: &GameState, ctx: &ResolutionContext) -> Option<crate::mana::Color> {
    ctx.mana_choice
        .and_then(|m| m.color())
        .or_else(|| s.last_known_object(ctx.source).and_then(|o| o.chosen_color))
}

/// "This ability" (rules 113.7, 707.9a): the resolving one, as its source
/// has it. If the source has become a copy of something else since, that's
/// the one with its text, wherever it is there now, or among those the
/// source really has.
fn this_ability(s: &GameState, ctx: &ResolutionContext) -> Option<Ability> {
    let index = ctx.ability_index?;
    let me = s.object(ctx.source)?;
    let now = &me.card.abilities;
    let really = me.original_card.iter().flat_map(|c| &c.abilities);
    let is_it = |a: &&Ability| crate::queries::abilities::english_text(a) == ctx.text.as_deref();
    now.get(index)
        .filter(is_it)
        .or_else(|| now.iter().chain(really).find(is_it))
        .or_else(|| now.get(index))
        .cloned()
}

/// The type chosen as this resolved, or the source's (as it last was, rule
/// 608.2h, if it's gone).
pub(super) fn chosen_type(s: &GameState, ctx: &ResolutionContext) -> Option<String> {
    ctx.chosen_creature_type.clone().or_else(|| {
        s.last_known_object(ctx.source)
            .and_then(|o| o.chosen_creature_type.clone())
    })
}

/// The activated ability of the source that's resolving, which the source
/// may have lost since it was activated (its other abilities then have other
/// indices): the one with its text, among those it has now and then those
/// it has of its own.
fn resolving_ability(s: &GameState, ctx: &ResolutionContext) -> Option<Ability> {
    let index = ctx.ability_index?;
    let is_it = |a: &&Ability| matches!(a, Ability::Activated(x) if x.text == ctx.text);
    let own = &s.last_known_object(ctx.source)?.card.abilities;
    let now = s.ability_list(ctx.source);
    [now.get(index), own.get(index)]
        .into_iter()
        .flatten()
        .find(is_it)
        .or_else(|| now.iter().chain(own).find(is_it))
        .cloned()
}

/// Rule 611.2: the objects `what` denotes get a continuous effect.
pub(super) fn continuous_on(
    s: &mut GameState,
    ctx: &ResolutionContext,
    what: &Objects,
    kind: ContinuousEffectKind,
    until_end_of_turn: bool,
) {
    let affected = object_ids(s, ctx, what);
    let kind = match kind {
        // Rules 105.3 / 611.2c: "becomes that color" is fixed now, and so
        // is "that color" in an ability it gains.
        ContinuousEffectKind::Characteristics(mut c) => {
            if c.set_chosen_color {
                c.set_chosen_color = false;
                if !ctx.chosen_colors.is_empty() {
                    c.set_colors = Some(ctx.chosen_colors.clone());
                } else if let Some(color) = chosen_color(s, ctx) {
                    c.set_colors = Some(vec![color]);
                }
            }
            if c.add_chosen_color {
                c.add_chosen_color = false;
                if !ctx.chosen_colors.is_empty() {
                    c.add_colors.extend(ctx.chosen_colors.iter().copied());
                } else if let Some(color) = chosen_color(s, ctx) {
                    c.add_colors.push(color);
                }
            }
            // Rules 305.7 / 611.2c: "becomes the basic land type of your
            // choice" is fixed now.
            if c.set_chosen_type {
                c.set_chosen_type = false;
                let chosen = ctx.chosen_creature_type.clone().or_else(|| {
                    s.last_known_object(ctx.source)
                        .and_then(|o| o.chosen_creature_type.clone())
                });
                if let Some(t) = chosen {
                    c.set_subtypes = Some(vec![t]);
                }
            }
            if c.set_second_chosen_type {
                c.set_second_chosen_type = false;
                c.set_subtypes = s
                    .last_known_object(ctx.source)
                    .and_then(|o| o.second_chosen_type.clone())
                    .map(|t| vec![t]);
            }
            // Rules 205.1a / 611.2c: "becomes the [type] of your choice in
            // addition to its other types" is fixed now too (a basic land
            // type keeps the land's other types and abilities, 305.7).
            if c.add_chosen_type {
                let chosen = ctx.chosen_creature_type.clone().or_else(|| {
                    s.last_known_object(ctx.source)
                        .and_then(|o| o.chosen_creature_type.clone())
                });
                if let Some(t) = chosen {
                    c.add_chosen_type = false;
                    if !c.add_subtypes.contains(&t) {
                        c.add_subtypes.push(t);
                    }
                }
            }
            // Rules 612.8 / 611.2c.
            if c.set_chosen_name {
                c.set_chosen_name = false;
                c.set_name = ctx.name_chosen().cloned().or_else(|| {
                    s.last_known_object(ctx.source)
                        .and_then(|o| o.chosen_name.clone())
                });
            }
            for a in &mut c.add_abilities {
                *a = ctx.capture_live(s, a);
                ctx.bind_caster(s, a);
            }
            // Rule 113.10b: "loses this ability", the resolving one.
            if c.lose_this_ability {
                c.lose_this_ability = false;
                c.lose_abilities.extend(resolving_ability(s, ctx));
            }
            // Rules 608.2h / 702.14a: a landwalk for each land type.
            if let Some(lands) = c.add_landwalk_of.take() {
                let mut types: Vec<String> = vec![];
                for id in object_ids(s, ctx, &lands) {
                    let had = s
                        .characteristics(id)
                        .or_else(|| s.last_known.get(&id).map(|o| (*o.card).clone()));
                    for t in had.iter().flat_map(|c| &c.subtypes) {
                        if crate::subtypes::is_land_type(t) && !types.contains(t) {
                            types.push(t.clone());
                        }
                    }
                }
                c.add_abilities
                    .extend(types.iter().map(|t| Ability::landwalk_of_type(t)));
            }
            // Rules 611.2c / 613.1f: "gain [keyword] if [an object] has
            // it": the abilities those objects have now.
            if let Some(of) = c.add_abilities_of.take() {
                for a in abilities_of_now(s, ctx, &of) {
                    if !c.add_abilities.contains(&a) {
                        c.add_abilities.push(a);
                    }
                }
            }
            ContinuousEffectKind::Characteristics(c)
        }
        ContinuousEffectKind::GainAbility(mut a) => {
            // "Hexproof from that color": a later choice by the same
            // source doesn't change it.
            *a = ctx.capture_live(s, &*a);
            ctx.bind_caster(s, &mut a);
            // Rules 602.1b / 608.2h: "only you may activate this ability":
            // whoever controls the granting spell or ability.
            if let Ability::Activated(act) = &mut *a
                && let crate::ability::Activator::Player(PlayerRef::ControllerOfGranter) =
                    act.activator
            {
                act.activator =
                    crate::ability::Activator::Player(PlayerRef::Specific(ctx.controller));
            }
            ContinuousEffectKind::GainAbility(a)
        }
        other => other,
    };
    let duration = if until_end_of_turn {
        Duration::UntilEndOfTurn
    } else {
        Duration::Permanent
    };
    // Rules 611.2d / 608.2h: "becomes an X/X creature, where X is ...",
    // "with power and toughness each equal to its mana value": read once,
    // now, for each object it applies to.
    if let ContinuousEffectKind::Characteristics(c) = &kind
        && let Some((power, toughness)) = &c.set_base_pt_amounts
    {
        let mut ctx = ctx.clone();
        for id in affected {
            ctx.affected = Some(id);
            let mut fixed = c.clone();
            fixed.set_base_pt_amounts = None;
            fixed.set_base_pt = Some((amount(s, &ctx, power), amount(s, &ctx, toughness)));
            add_continuous_with(
                s,
                ContinuousEffectKind::Characteristics(fixed),
                vec![id],
                duration.clone(),
            );
        }
        return;
    }
    // Rules 608.2h / 614.1c: "that creature enters with a counter for each
    // ..." is a replacement effect this resolving ability creates, so its
    // number is determined now, once, for each object it applies to (as
    // "this", for "the colors of mana spent to cast it"), not as the
    // object enters.
    if let ContinuousEffectKind::GainAbility(a) = &kind
        && let Ability::Static(StaticAbility::EntersWithCounters { count, .. }) = &**a
        && !matches!(count, Amount::Fixed(_))
    {
        for id in affected {
            let n = s.evaluate_amount(count, ctx.controller, Some(id));
            let mut fixed = a.clone();
            if let Ability::Static(StaticAbility::EntersWithCounters { count, .. }) = &mut *fixed {
                *count = Amount::Fixed(n);
            }
            add_continuous_with(
                s,
                ContinuousEffectKind::GainAbility(fixed),
                vec![id],
                duration.clone(),
            );
        }
        return;
    }
    add_continuous_with(s, kind, affected, duration);
}

/// Rules 107.3 / 107.3i: the X of a spell or ability on the stack becomes
/// `to` of what it was: for its instructions and, for a spell, on its object
/// (its mana value, the permanent it becomes). Nothing more is paid. Does
/// nothing if `id` isn't on the stack.
fn change_x(s: &mut GameState, id: ObjectId, to: impl FnOnce(u32) -> u32) {
    let is_it = |e: &&mut crate::stack::StackEntry| {
        e.ability_id == Some(id) || matches!(e.source, StackSource::Spell(spell) if spell == id)
    };
    let Some(entry) = s.stack.iter_mut().find(is_it) else {
        return;
    };
    let x = to(entry.x);
    entry.x = x;
    let entry = entry.clone();
    if let StackSource::Spell(spell) = entry.source
        && let Some(o) = s.object_mut(spell)
    {
        o.x = x;
    }
    s.log(msg!(
        "log-x-becomes",
        item = s.entry_name(&entry),
        value = x
    ));
}

pub(super) fn step(
    s: &mut GameState,
    effect: &Effect,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    // Rule 508.4: "put [it] onto the battlefield tapped and attacking" is
    // written as the instruction that puts it there followed by its
    // attacking (on `Objects::LastMoved`); the two are one event, so the
    // creatures enter attacking (`GameState::entering_attacking`, read as
    // each enters; the attacking instruction then ends it).
    let (name, next) = match queue.front() {
        Some(Effect::Name(name)) => (Some(*name), queue.get(1)),
        next => (None, next),
    };
    if let Some(entering) = next.and_then(|next| entering_attacking(s, ctx, next, name)) {
        s.entering_attacking = Some(entering);
    }
    match effect {
        Effect::RollDie(..)
        | Effect::KeepResult { .. }
        | Effect::RerollStoredResults
        | Effect::RollAgain
        | Effect::FlipCoins { .. }
        | Effect::FlipCoinsUntilLost { .. }
        | Effect::FlipCoinForEach(..)
        | Effect::EachFlipsCoin { .. }
        | Effect::FlipCoin { .. }
        | Effect::KeepCoin { .. } => chance::follow(s, effect, ctx, queue),
        Effect::RememberChosen
        | Effect::Remember(..)
        | Effect::ChooseColor
        | Effect::ChooseDirection
        | Effect::DirectionChosen(..)
        | Effect::ChooseCardType
        | Effect::ChoosePermanentType
        | Effect::ChooseCardTypeAmong(..)
        | Effect::ChooseFriendOrFoe { .. }
        | Effect::ChooseColors
        | Effect::NoteNumber(..)
        | Effect::NoteCreatureTypeOf(..)
        | Effect::ChooseNumberAtRandom { .. }
        | Effect::ChooseNumber { .. }
        | Effect::SecretlyChooseNumbers { .. }
        | Effect::SecretlyChooseObjects { .. }
        | Effect::BidLife { .. }
        | Effect::ChooseBasicLandType
        | Effect::ChooseLandType
        | Effect::ChoosePlaneswalkerType
        | Effect::ChooseNonbasicLandType
        | Effect::ChooseSecondBasicLandType
        | Effect::ChooseAtRandom { .. }
        | Effect::NoteCreatureType { .. }
        | Effect::ChooseCards { .. }
        | Effect::SeparatePiles { .. }
        | Effect::ChoosePile { .. }
        | Effect::ChooseObjects { .. }
        | Effect::ChooseOneOf(..)
        | Effect::ChooseCardName(..)
        | Effect::ChooseCreatureType
        | Effect::ChooseCreatureTypeOtherThan(..)
        | Effect::ChooseCreatureTypeAmong { .. }
        | Effect::ChooseOpponent { .. }
        | Effect::RemembersPlayer { .. }
        | Effect::NoteManaSpent => choosing::follow(s, effect, ctx, queue),
        Effect::PutIntoCombatAttacking(..)
        | Effect::PutIntoCombatAttackingPlayerOrPlaneswalker { .. }
        | Effect::PutIntoCombatBlocking { .. }
        | Effect::ReselectAttacked(..)
        | Effect::ReselectAttackedPlayer(..)
        | Effect::RemoveFromCombat(..)
        | Effect::RemoveFromCombatAndUnblock(..)
        | Effect::BlockCreature { .. }
        | Effect::BecomeBlocked(..)
        | Effect::PutIntoCombatAttackingAs { .. }
        | Effect::PutIntoCombatAttackingPlayer { .. }
        | Effect::NowAttackingPlayer { .. }
        | Effect::PutIntoCombatAttackingSameAsOneOf { .. }
        | Effect::ExchangeBlocks(..)
        | Effect::NoLongerGoaded(..) => combat::follow(s, effect, ctx),
        Effect::DistributeCounters { .. }
        | Effect::PutCounters { .. }
        | Effect::PutThoseCounters { .. }
        | Effect::PutItsCounters { .. }
        | Effect::MoveCounters { .. }
        | Effect::MoveAllCounters { .. }
        | Effect::MoveAnyCounters { .. }
        | Effect::MoveCounterOfEachNewKind { .. }
        | Effect::MoveChosenCounters { .. }
        | Effect::PutCountersOfThoseKinds { .. }
        | Effect::RemoveCounters { .. }
        | Effect::RemoveUpToCounters { .. }
        | Effect::RemoveCountersFromAmong { .. }
        | Effect::RemoveCountersFromAmongNext { .. }
        | Effect::RemoveCountersOfAnyKind { .. }
        | Effect::RemoveAllCounters(..)
        | Effect::DoubleCounters { .. }
        | Effect::CounterOfEachKindAmong { .. }
        | Effect::MayCounterForEachKindAmong { .. }
        | Effect::CounterOfChosenKind { .. }
        | Effect::CounterWhereLacking { .. }
        | Effect::CounterOnOneOf { .. }
        | Effect::ChooseForCounter { .. }
        | Effect::Proliferate
        | Effect::ProliferateOnce
        | Effect::AnotherCounterOfChosenKind { .. }
        | Effect::AnotherCounterOfEachKind { .. }
        | Effect::PlayerCounters { .. }
        | Effect::RemovePlayerCounters { .. }
        | Effect::DoublePlayerCounters { .. }
        | Effect::LoseAllCounters(..) => counters::follow(s, effect, ctx, queue),
        Effect::DivideDamage { .. }
        | Effect::DealDamageToPlayerOrPlaneswalker { .. }
        | Effect::DealDamage { .. }
        | Effect::DealDamageAtOnce { .. }
        | Effect::DealDamageWithExcessTo { .. }
        | Effect::Fight { .. }
        | Effect::FightDifferentOnes { .. }
        | Effect::GainLife { .. }
        | Effect::GainLifeEach { .. }
        | Effect::LoseLife { .. }
        | Effect::RemoveMarkedDamage(..)
        | Effect::DamageShield(..)
        | Effect::DamageCantBePrevented
        | Effect::ExchangeLifeTotals { .. }
        | Effect::ExchangeLifeWithPowerToughness { .. }
        | Effect::RegenerateThen { .. }
        | Effect::SetLifeTotal { .. } => damage_and_life::follow(s, effect, ctx, queue),
        Effect::ArrangeGraveyard(..)
        | Effect::ReorderGraveyardAtRandom(..)
        | Effect::DrawCards { .. }
        | Effect::DrawAndReveal { .. }
        | Effect::Discard { .. }
        | Effect::DiscardAnyNumber { .. }
        | Effect::DiscardAtRandom { .. }
        | Effect::DiscardMatchingAtRandom { .. }
        | Effect::DiscardChosen { .. }
        | Effect::FromOutsideGame { .. }
        | Effect::Learn
        | Effect::RevealFromOutsideGame { .. }
        | Effect::SearchLibraryAndOutsideGame { .. }
        | Effect::Reveal(..)
        | Effect::MayLookWhileExiled { .. }
        | Effect::LookAt { .. }
        | Effect::PutIntoLibrary { .. }
        | Effect::PutIntoLibrariesAsChosen { .. }
        | Effect::Scry(..)
        | Effect::Fateseal { .. }
        | Effect::Surveil(..)
        | Effect::Mill { .. }
        | Effect::Search { .. }
        | Effect::RevealUntil { .. }
        | Effect::Shuffle { .. }
        | Effect::ExchangeZones { .. }
        | Effect::DiscardObjects(..)
        | Effect::SacrificeOrDiscard(..) => hand_and_library::follow(s, effect, ctx, queue),
        Effect::Sequence(..)
        | Effect::If { .. }
        | Effect::ChoiceOf(..)
        | Effect::Optional { .. }
        | Effect::ForEachPlayer { .. }
        | Effect::EachPlayerMay { .. }
        | Effect::BindPlayer(..)
        | Effect::OnceAllHaveChosen(..)
        | Effect::WhatTheyChose(..)
        | Effect::Vote { .. }
        | Effect::ForEachVote { .. }
        | Effect::ForEachObject { .. }
        | Effect::BindAffected(..)
        | Effect::ChosenBy { .. }
        | Effect::BindChooser(..)
        | Effect::ChooseKind { .. }
        | Effect::Guess { .. }
        | Effect::PerformedBy { .. }
        | Effect::BindPerformer(..)
        | Effect::BindPerformers(..)
        | Effect::Repeat { .. }
        | Effect::RepeatWhile { .. }
        | Effect::Process(..)
        | Effect::RepeatProcess
        | Effect::MayRepeat { .. }
        | Effect::StartNaming
        | Effect::Name(..)
        | Effect::JoinName(..)
        | Effect::Call { .. }
        | Effect::CallAmount { .. }
        | Effect::Known(..)
        | Effect::LastMovedAre(..)
        | Effect::LastChosenAre(..)
        | Effect::TrackedAre(..)
        | Effect::PaidForCostAre(..)
        | Effect::LastSacrificedIs(..)
        | Effect::TargetWindow(..)
        | Effect::InContext { .. }
        | Effect::RestoreContext(..)
        | Effect::TrackObjects(..)
        | Effect::AtRandom(..)
        | Effect::Delayed { .. }
        | Effect::ReflexiveTrigger { .. }
        | Effect::ReflexiveModalTrigger { .. }
        | Effect::Worded { .. }
        | Effect::VillainousChoice { .. }
        | Effect::VillainousChoiceOnce { .. }
        | Effect::SetX(..)
        | Effect::SetXOf { .. }
        | Effect::UntilYourNextTurn(..)
        | Effect::UntilNextTurnOf { .. }
        | Effect::UntilEndOfYourNextTurn(..)
        | Effect::ForAsLongAs { .. }
        | Effect::UntilCast { .. }
        | Effect::UntilEndOfCombat(..)
        | Effect::LinkLastMoved
        | Effect::Link(..)
        | Effect::DoneOnceThisTurn
        | Effect::OneByOne { .. } => instructions::follow(s, effect, ctx, queue),
        Effect::Endure { .. }
        | Effect::Exploited
        | Effect::Train(..)
        | Effect::Evolve(..)
        | Effect::Mentor(..)
        | Effect::Ascend
        | Effect::Adapt(..)
        | Effect::NextAdaptIgnoresCounters(..)
        | Effect::Blight { .. }
        | Effect::BecomesCrewed
        | Effect::Venture
        | Effect::VentureIntoUndercity
        | Effect::BecomeMonarch(..)
        | Effect::TakeInitiative(..)
        | Effect::Connive { .. }
        | Effect::ConniveOne { .. }
        | Effect::ConniveFinish { .. }
        | Effect::Explore { .. }
        | Effect::ExploreEach(..)
        | Effect::ExploreOne { .. }
        | Effect::ExploreReveal { .. }
        | Effect::ExploreFinish { .. }
        | Effect::Clash
        | Effect::ClashPlace { .. }
        | Effect::ClashFinish { .. }
        | Effect::Suspect { .. }
        | Effect::Harness(..)
        | Effect::BecomeRenowned(..)
        | Effect::Monstrosity { .. }
        | Effect::BecomeSolved(..)
        | Effect::BecomeSaddled(..)
        | Effect::Bent(..)
        | Effect::Foraged { .. }
        | Effect::Investigated { .. }
        | Effect::GaveGift
        | Effect::ChangeSpeed { .. }
        | Effect::RingTempts { .. }
        | Effect::Radiation
        | Effect::BecomePrepared(..)
        | Effect::ClassLevelBecomes(..)
        | Effect::Unprepare(..) => keyword_actions::follow(s, effect, ctx, queue),
        Effect::ProduceMana { .. }
        | Effect::LoseUnspentMana(..)
        | Effect::AddManaLostThisWay
        | Effect::ActivateManaAbilityOfEach { .. }
        | Effect::DoubleMana => mana::follow(s, effect, ctx),
        Effect::PlayerSacrifices { .. }
        | Effect::Sacrifice { .. }
        | Effect::Destroy(..)
        | Effect::Exile { .. }
        | Effect::ExileUntilLeaves { .. }
        | Effect::ExileUntilEvent { .. }
        | Effect::ExileFaceDown(..)
        | Effect::ExileFaceDownWithSource(..)
        | Effect::ShufflePile(..)
        | Effect::PutIntoGraveyard(..)
        | Effect::ExileWithSource(..)
        | Effect::AsOthersEnter { .. }
        | Effect::FinishEntering
        | Effect::ReturnToHand(..)
        | Effect::PutIntoCommandZone(..)
        | Effect::PutOntoBattlefield { .. }
        | Effect::PutOntoBattlefieldFaceDown { .. }
        | Effect::ManifestDread { .. }
        | Effect::ManifestingDread { .. }
        | Effect::PutOntoBattlefieldTransformed(..)
        | Effect::PutOntoBattlefieldTransformedUnder { .. }
        | Effect::UsedToCraft { .. }
        | Effect::ExiledWith { .. }
        | Effect::PutOntoBattlefieldFlipped(..)
        | Effect::PutOntoBattlefieldAttachedToPlayer { .. }
        | Effect::AuraSwap { .. }
        | Effect::EntersWithCounters { .. }
        | Effect::EntersWithPowerToughness { .. }
        | Effect::EntersWithCountersOf { .. }
        | Effect::EntersWith { .. }
        | Effect::ExileHaunting { .. }
        | Effect::Championed(..)
        | Effect::Airbend(..)
        | Effect::ExileRememberingSpell(..)
        | Effect::WarpExile(..) => moving::follow(s, effect, ctx, queue),
        Effect::Counter { .. }
        | Effect::CounterInstead { .. }
        | Effect::ChangeATargetTo { .. }
        | Effect::ReselectTargetAtRandom { .. }
        | Effect::SetTargetOf { .. }
        | Effect::CounterAll { .. }
        | Effect::MarkUnpaid(..)
        | Effect::CounterUnpaid
        | Effect::ExileAsItResolves { .. }
        | Effect::NextSpellThisTurn { .. }
        | Effect::CopyAbility { .. }
        | Effect::DoubleX(..)
        | Effect::CopySpellForEachOtherTarget { .. }
        | Effect::CopySpell { .. }
        | Effect::CopySpellBy { .. }
        | Effect::ChangeTheTargetsOfTarget { .. }
        | Effect::ChangeTargetOfTarget { .. }
        | Effect::ChangeAnyTargetsOfTarget { .. }
        | Effect::PutOnStackAsRememberedSpell { .. } => on_the_stack::follow(s, effect, ctx, queue),
        Effect::AnyPlayerMayPay { .. }
        | Effect::PayOrElse { .. }
        | Effect::GrantSpecialAction { .. }
        | Effect::MayPayToStopDelayedTrigger { .. }
        | Effect::MayPayToEnd { .. }
        | Effect::CumulativeUpkeepPaid
        | Effect::CumulativeUpkeepUnpaid
        | Effect::EchoPaid => paying::follow(s, effect, ctx, queue),
        Effect::AttachToPlayer(..)
        | Effect::AttachToThatPlayer { .. }
        | Effect::Tap(..)
        | Effect::Untap(..)
        | Effect::TapAndUntap { .. }
        | Effect::ChangeDoor { .. }
        | Effect::UntapUpTo { .. }
        | Effect::TurnFaceUp(..)
        | Effect::TurnFaceDown(..)
        | Effect::TurnFaceDownAs { .. }
        | Effect::Meld { .. }
        | Effect::Transform(..)
        | Effect::Convert(..)
        | Effect::Flip(..)
        | Effect::FinishTransforming(..)
        | Effect::Pump { .. }
        | Effect::Continuous { .. }
        | Effect::GainControl { .. }
        | Effect::Attach { .. }
        | Effect::Unattach(..)
        | Effect::Pair { .. }
        | Effect::ChangeTextWords { .. }
        | Effect::ChangeCreatureTypeText { .. }
        | Effect::BecomeCopy { .. }
        | Effect::ExchangeControl { .. }
        | Effect::ExchangeTextBoxes { .. }
        | Effect::GrantPlayerAbilities { .. }
        | Effect::GainActivatedAbilities { .. }
        | Effect::PhaseOut { .. }
        | Effect::PhaseOutUntilSourceLeaves { .. }
        | Effect::PhaseInAndOut { .. }
        | Effect::SetBasePowerToughness { .. }
        | Effect::TapAnyNumber { .. } => permanents::follow(s, effect, ctx, queue),
        Effect::AsYouCascade
        | Effect::BecomePlotted(..)
        | Effect::BecomeForetold(..)
        | Effect::GiveForetellCost { .. }
        | Effect::GainSuspend(..)
        | Effect::GainFlashbackForManaCost { .. }
        | Effect::MayPlay { .. }
        | Effect::Discover { .. }
        | Effect::DiscoverHit { .. }
        | Effect::DiscoverFinish { .. }
        | Effect::CastIfAble { .. }
        | Effect::PlayIfAble { .. }
        | Effect::CastCopiesIfAble { .. }
        | Effect::Encode { .. }
        | Effect::PlayLand(..)
        | Effect::CastCopyOf { .. }
        | Effect::CastCopyOfCardNotYetChosen { .. }
        | Effect::CastCopyInExile(..)
        | Effect::CastCopyOfNotedCard
        | Effect::CastCopyOfCard { .. }
        | Effect::CastCopiesWithTotalManaValue { .. }
        | Effect::CastCopiesUpTo { .. }
        | Effect::ExileFromTopUntil { .. }
        | Effect::CastAnyNumber { .. } => playing::follow(s, effect, ctx, queue),
        Effect::CreateNamedToken { .. }
        | Effect::CreateTokens { .. }
        | Effect::CreateSizedTokens { .. }
        | Effect::CreateTokenCopies { .. }
        | Effect::CreateTogether(..)
        | Effect::CreateTokenWithTriggeredAbilitiesOf { .. }
        | Effect::CreateEmblem { .. } => tokens::follow(s, effect, ctx, queue),
        Effect::SkipTurns { .. }
        | Effect::SkipNextStep { .. }
        | Effect::EndTheCombatPhase
        | Effect::EndTheTurn
        | Effect::AdditionalStep(..)
        | Effect::AdditionalStepsAfterPhase { .. }
        | Effect::SkipNextCombatPhase(..)
        | Effect::AdditionalCombatPhase { .. }
        | Effect::AdditionalBeginningPhase
        | Effect::AdditionalCombatAndMainPhase { .. }
        | Effect::ExtraTurn { .. }
        | Effect::ExtraTurnAfterNextTurn(..)
        | Effect::LoseGame { .. }
        | Effect::WinGame { .. }
        | Effect::DrawGame
        | Effect::RestartGame { .. }
        | Effect::SetDayNight(..) => turns_and_game::follow(s, effect, ctx, queue),
    }
}

/// The duration a "for as long as" (rule 611.2b) or other stated duration
/// (611.2a) of `ForAsLongAs` is, fixed as it resolves; `None` when it can't
/// start (no such object or player).
fn for_as_long_as(
    s: &GameState,
    ctx: &ResolutionContext,
    condition: &crate::effect::ForAsLongAs,
) -> Option<Duration> {
    use crate::effect::ForAsLongAs as F;
    let player = |s: &GameState, who: &Option<crate::effect::PlayerRef>| {
        who.and_then(|who| players(s, ctx, who).first().copied())
    };
    Some(match condition {
        F::SourceRemainsOnBattlefield => Duration::WhileOnBattlefield(ctx.source),
        F::YouControlSource => Duration::WhileControlledBy {
            object: ctx.source,
            player: ctx.controller,
        },
        F::IsMonarch(who) => Duration::WhileMonarch(players(s, ctx, *who).first().copied()?),
        F::Matches { what, filter } | F::MatchesThisTurn { what, filter } => {
            let object =
                first_object(ctx, what).or_else(|| object_ids(s, ctx, what).first().copied());
            let Some(object) = object else {
                // Rule 611.2b: no such object: it never starts.
                return None;
            };
            Duration::WhileMatches {
                object,
                filter: ctx.capture(s, filter),
                controller: ctx.controller,
                source: ctx.source,
                this_turn: matches!(condition, F::MatchesThisTurn { .. }),
            }
        }
        F::ThroughNextUntapStep(who) => Duration::ThroughNextUntapStep(player(s, who)),
        F::ThroughNextUntapSteps { whose, steps } => match steps {
            0 | 1 => Duration::ThroughNextUntapStep(player(s, whose)),
            _ => Duration::ThroughNextUntapSteps {
                player: player(s, whose),
                steps: *steps,
            },
        },
        F::UntilNextUntapStep(who) => Duration::UntilNextUntapStep(player(s, who)),
        F::UntilYourNextUpkeep => Duration::UntilNextUpkeep(ctx.controller),
        F::UntilTheEndOfYourNextUpkeep => Duration::ThroughNextUpkeep {
            player: ctx.controller,
            began: false,
        },
        F::UntilTheEndOfNextTurnOf(who) => Duration::UntilEndOfYourNextTurn {
            player: player(s, &Some(*who))?,
            turn: s.turn.number,
        },
        F::ThisTurnAndNextTurn => Duration::UntilEndOfNextTurn {
            turn: s.turn.number,
        },
        F::UntilAPlayerCasts(spells) => Duration::UntilASpellIsCast {
            spells: ctx.capture(s, spells),
            controller: ctx.controller,
            source: ctx.source,
        },
        // Rule 611.2a: until the game ends.
        F::TheRestOfTheGame => Duration::Permanent,
        // Rules 611.2a / 513.1: until the next end step begins.
        F::UntilTheNextEndStep => Duration::UntilNextEndStep,
        F::DuringNextTurn(who) => Duration::DuringNextTurn {
            player: player(s, &Some(*who))?,
            turn: s.turn.number,
        },
        F::DuringNextCombatPhase(who) => Duration::ThroughNextCombatPhase {
            player: player(s, &Some(*who))?,
            began: false,
        },
        // Rule 500.8: the combat phase added last.
        F::DuringAddedCombatPhase => Duration::ThroughAddedCombatPhase {
            id: last_added_combat(s)?,
            began: false,
        },
        F::ThisResolution => Duration::UntilResolved,
        // No such spell (a land was played, say): it never starts.
        F::WhileItResolves(what) => Duration::WhileResolving {
            spell: object_ids(s, ctx, what)
                .into_iter()
                .find(|id| s.is_spell_on_stack(*id))?,
            began: false,
        },
    })
}

/// Rule 500.8: the identity of the additional combat phase created last, if
/// one waits this turn.
fn last_added_combat(s: &GameState) -> Option<u64> {
    let after_main = s.turn.phases_after_main_phase.iter().map(|(_, id)| *id);
    s.turn
        .extra_combat_ids
        .iter()
        .copied()
        .chain(after_main)
        .max()
}

/// Rule 611.2b: a "for as long as" duration an ability names begins as the
/// ability is put on the stack, not as it resolves (Seasinger's ruling: "If,
/// before the ability resolves, there's any point at which you don't control
/// Seasinger or it isn't tapped, the ability has no effect — even if you
/// control Seasinger again by the time the ability resolves"; The Wretched's
/// likewise). Checked with the other durations (`zones::end_lapsed_durations`)
/// and as the ability is put on the stack: a duration whose condition holds
/// has begun (`StackEntry::durations_begun`); once a begun one ends while its
/// ability waits on the stack, the instruction that would last that long is
/// replaced with nothing, so it does nothing when the ability resolves. One
/// that hasn't begun hasn't ended either: its condition may come to hold as
/// an earlier instruction of the ability resolves ("put a flood counter on
/// target land ... for as long as it has a flood counter on it"). Only the
/// instructions the ability itself follows in its own context count (not
/// one for each player or object, nor a delayed or reflexive trigger it
/// creates, a new ability whose duration starts with it), and only durations
/// it can tell now (an object it finds as it resolves can't end one yet).
pub(crate) fn end_lapsed_stack_durations(s: &mut GameState) {
    for i in 0..s.stack.len() {
        let entry = &s.stack[i];
        let StackSource::Ability { effect, .. } = &entry.source else {
            continue;
        };
        if !names_for_as_long_as(effect) {
            continue;
        }
        let ctx = stack_entry_context(entry);
        let mut effect = (**effect).clone();
        let mut walk = DurationWalk {
            begun: &entry.durations_begun,
            position: 0,
            new_position: 0,
            now_begun: Vec::new(),
            lapsed: false,
        };
        lapse_for_as_long_as(s, &ctx, &mut effect, &mut walk);
        let (lapsed, now_begun) = (walk.lapsed, walk.now_begun);
        let entry = &mut s.stack[i];
        entry.durations_begun = now_begun;
        if lapsed && let StackSource::Ability { effect: e, .. } = &mut entry.source {
            **e = effect;
        }
    }
}

/// `lapse_for_as_long_as`'s progress through an ability's "for as long as"
/// instructions: their positions before and after this check (a lapsed one
/// is gone), and which have begun.
struct DurationWalk<'a> {
    begun: &'a [u32],
    position: u32,
    new_position: u32,
    now_begun: Vec<u32>,
    lapsed: bool,
}

/// The context `entry` would resolve with if its targets were all still
/// legal.
fn stack_entry_context(entry: &StackEntry) -> ResolutionContext {
    let specs = &entry.target_specs;
    let slots = if specs.last().is_some_and(|spec| spec.any_number) {
        specs.len().max(entry.targets.len())
    } else {
        specs.len()
    };
    let targets = (0..slots)
        .map(|i| entry.targets.get(i).copied())
        .chain(entry.extra_targets.iter().map(|t| Some(*t)))
        .collect();
    ResolutionContext::for_entry(entry, entry.source_object(), targets)
}

/// `Effect::BidLife`, once the high bid stands: the high bidder loses that
/// much life, and what follows is about them ("that player"), `previous`
/// being whom that named before.
pub(super) fn bidding_over(
    previous: Option<PlayerId>,
    high_bidder: PlayerId,
    high: u32,
    then: &Effect,
) -> Vec<Effect> {
    vec![
        Effect::LoseLife {
            player: PlayerRef::Specific(high_bidder),
            amount: Amount::Fixed(high as i32),
        },
        Effect::BindPlayer(Some(high_bidder)),
        then.clone(),
        Effect::BindPlayer(previous),
    ]
}

/// The instructions `effect` follows in its own context, one after another
/// or as it chooses (not the ones a delayed or reflexive trigger it creates
/// follows, nor ones followed for each player or object).
fn own_instructions(effect: &mut Effect) -> Vec<&mut Effect> {
    match effect {
        Effect::Sequence(effects) | Effect::ChoiceOf(effects) => effects.iter_mut().collect(),
        Effect::If {
            then, otherwise, ..
        } => std::iter::once(&mut **then)
            .chain(otherwise.as_deref_mut())
            .collect(),
        Effect::Optional { effect } | Effect::Process(effect) | Effect::Worded { effect, .. } => {
            vec![&mut **effect]
        }
        Effect::PayOrElse {
            then, otherwise, ..
        }
        | Effect::AnyPlayerMayPay {
            then, otherwise, ..
        } => then
            .as_deref_mut()
            .into_iter()
            .chain(otherwise.as_deref_mut())
            .collect(),
        Effect::FlipCoin { won, lost, .. } => won
            .as_deref_mut()
            .into_iter()
            .chain(lost.as_deref_mut())
            .collect(),
        _ => vec![],
    }
}

/// Whether `effect` follows a "for as long as" (rule 611.2b) instruction
/// among its own (`own_instructions`).
fn names_for_as_long_as(effect: &Effect) -> bool {
    use crate::effect::ForAsLongAs as F;
    match effect {
        Effect::ForAsLongAs {
            condition:
                F::SourceRemainsOnBattlefield
                | F::YouControlSource
                | F::IsMonarch(_)
                | F::Matches { .. }
                | F::MatchesThisTurn { .. },
            ..
        } => true,
        Effect::Sequence(effects) | Effect::ChoiceOf(effects) => {
            effects.iter().any(names_for_as_long_as)
        }
        Effect::If {
            then, otherwise, ..
        } => std::iter::once(&**then)
            .chain(otherwise.as_deref())
            .any(names_for_as_long_as),
        Effect::Optional { effect } | Effect::Process(effect) | Effect::Worded { effect, .. } => {
            names_for_as_long_as(effect)
        }
        Effect::PayOrElse {
            then, otherwise, ..
        }
        | Effect::AnyPlayerMayPay {
            then, otherwise, ..
        } => then
            .as_deref()
            .into_iter()
            .chain(otherwise.as_deref())
            .any(names_for_as_long_as),
        Effect::FlipCoin { won, lost, .. } => won
            .as_deref()
            .into_iter()
            .chain(lost.as_deref())
            .any(names_for_as_long_as),
        _ => false,
    }
}

/// Replaces each "for as long as" instruction of `effect` (rule 611.2b)
/// whose duration had begun and has ended with nothing, and notes the ones
/// that have begun (`walk`).
fn lapse_for_as_long_as(
    s: &GameState,
    ctx: &ResolutionContext,
    effect: &mut Effect,
    walk: &mut DurationWalk,
) {
    use crate::effect::ForAsLongAs as F;
    if let Effect::ForAsLongAs { condition, .. } = effect {
        if !matches!(
            condition,
            F::SourceRemainsOnBattlefield
                | F::YouControlSource
                | F::IsMonarch(_)
                | F::Matches { .. }
                | F::MatchesThisTurn { .. }
        ) {
            return;
        }
        let was_begun = walk.begun.contains(&walk.position);
        walk.position += 1;
        let holds =
            for_as_long_as(s, ctx, condition).map(|duration| zones::duration_holds(s, &duration));
        if was_begun && holds == Some(false) {
            *effect = Effect::Sequence(vec![]);
            walk.lapsed = true;
            return;
        }
        if was_begun || holds == Some(true) {
            walk.now_begun.push(walk.new_position);
        }
        walk.new_position += 1;
        return;
    }
    for e in own_instructions(effect) {
        lapse_for_as_long_as(s, ctx, e, walk);
    }
}

/// Rule 101.2: whether "can't be countered" stops the spell or ability
/// resolving with `ctx` from countering the spell `spell`: its own ability,
/// or a static ability of a permanent or of an effect in the command zone
/// ("spells you control can't be countered [by blue or black spells] this
/// turn", `Effect::GrantPlayerAbilities`).
pub(super) fn cant_be_countered(s: &GameState, spell: ObjectId, ctx: &ResolutionContext) -> bool {
    if s.object(spell).is_none() {
        return false;
    }
    let forbids = |event: &ProposedEvent, by: Asker, own: bool| match event {
        ProposedEvent::SpellCountered {
            by: who,
            what,
            by_spell,
        } => {
            GameState::who_ok(*who, ctx.controller, by.controller)
                // A spell's own is about "this spell" (604.5); one about
                // other spells functions on the battlefield only (113.6).
                && (!own || what.all.contains(&crate::target::Predicate::Source(
                    crate::target::SourceRelation::Itself,
                )))
                && targets::object_matches(s, what, spell, by)
                && by_spell.as_ref().is_none_or(|f| {
                    ctx.spell && targets::matches_ignoring_zone(s, f, ctx.source, by)
                })
        }
        _ => false,
    };
    // Its own ability, printed or gained (611.2f: "the next spell you cast
    // can't be countered"), while it functions (604.1: "spell mastery — if
    // there are two or more instant and/or sorcery cards in your graveyard,
    // this spell can't be countered").
    let own = s.object(spell).is_some_and(|o| {
        let by = Asker::new(o.controller, Some(spell));
        s.active_statics(o).iter().any(|st| {
            matches!(st, StaticAbility::Cant(events) if events.iter().any(|e| forbids(e, by, true)))
        })
    });
    own || s
        .cant_happen(|event, src| forbids(event, Asker::new(src.controller, Some(src.id)), false))
}

/// Rules 701.68a / 701.68c: `player` blights `counters` on `creature`,
/// which becomes the blighted creature (`Objects::LastChosen`).
pub(super) fn blight(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    player: PlayerId,
    creature: ObjectId,
    counters: u32,
) {
    s.log(msg!(
        "log-blights",
        player = s.player_arg(player),
        count = counters,
        card = s.name_arg(creature)
    ));
    put_counters(
        s,
        creature,
        &crate::object::CounterKind::MinusOneMinusOne,
        counters,
        player,
    );
    ctx.last_chosen = vec![creature];
    ctx.call(Name::BLIGHTED, Outcome::of(vec![creature]));
}

/// Rule 508.4: what an attacking creature put into combat can attack: an
/// opponent of its controller, a planeswalker they control, or a battle
/// they protect (310.9b: its controller's own Siege included).
/// Rule 508.4: what a creature `controller` puts into combat attacking
/// can attack: each opponent, the planeswalkers they control and the
/// battles `controller` can attack.
pub(crate) fn attack_options(
    s: &GameState,
    controller: PlayerId,
) -> Vec<crate::object::AttackTarget> {
    use crate::object::AttackTarget;
    let mut options = vec![];
    for p in s.opponents(controller) {
        options.push(AttackTarget::Player(p));
        for pw in s.permanents_controlled_by(p) {
            if s.characteristics_arc(pw)
                .is_some_and(|c| c.has_type(crate::card::CardType::Planeswalker))
            {
                options.push(AttackTarget::Planeswalker(pw));
            }
        }
    }
    options.extend(
        s.permanents()
            .filter(|o| crate::mechanics::battle::attackable_by(s, o.id, controller))
            .map(|o| AttackTarget::Battle(o.id)),
    );
    options
}

/// As `attack_options`; with `of`, only that player and the planeswalkers
/// they control ("attacking that player or a planeswalker they control").
pub(crate) fn attack_options_of(
    s: &GameState,
    controller: PlayerId,
    of: Option<PlayerId>,
) -> Vec<crate::object::AttackTarget> {
    use crate::object::AttackTarget;
    let mut options = attack_options(s, controller);
    if let Some(player) = of {
        options.retain(|option| match option {
            AttackTarget::Player(p) => *p == player,
            AttackTarget::Planeswalker(id) => s.object(*id).is_some_and(|o| o.controller == player),
            AttackTarget::Battle(_) | AttackTarget::Nothing { .. } => false,
        });
    }
    options
}

/// Rule 508.4: the attacking that `next`, the instruction after the one
/// being followed, gives the creatures that one puts onto the battlefield
/// (`Objects::LastMoved`, or the `name` it gives them): `None` if `next` isn't about them, or says they
/// attack something no longer there (508.4a-b: they enter, not attacking).
fn entering_attacking(
    s: &GameState,
    ctx: &ResolutionContext,
    next: &Effect,
    name: Option<Name>,
) -> Option<crate::state::EnteringAttacking> {
    let them = |what: &Objects| match what {
        Objects::LastMoved => true,
        Objects::Called(n) => Some(*n) == name,
        _ => false,
    };
    let mut of = None;
    let target = match next {
        Effect::PutIntoCombatAttacking(what) if them(what) => None,
        Effect::PutIntoCombatAttackingPlayerOrPlaneswalker { what, player } if them(what) => {
            of = Some(players(s, ctx, *player).first().copied()?);
            None
        }
        Effect::PutIntoCombatAttackingAs { what, like } if them(what) => Some(
            objects_as_known(s, ctx, like)
                .first()
                .and_then(|id| s.last_known_object(*id))
                .and_then(|o| o.attacking)?,
        ),
        Effect::PutIntoCombatAttackingPlayer { what, player } if them(what) => Some(
            crate::object::AttackTarget::Player(players(s, ctx, *player).first().copied()?),
        ),
        _ => return None,
    };
    Some(crate::state::EnteringAttacking {
        target,
        of,
        to_choose: vec![],
    })
}

/// Rule 508.4: makes each of `creatures` an attacking creature. With only
/// one thing to attack there is nothing to choose; otherwise the creature's
/// controller chooses, one creature at a time (the returned choice, and who
/// makes it). Rules 508.4d / 506.3d: a creature put into combat after blockers were
/// declared is simply unblocked, since nothing blocks it. `of`: as
/// `attack_options_of`.
pub(super) fn attack_into_combat(
    s: &mut GameState,
    mut creatures: Vec<ObjectId>,
    of: Option<PlayerId>,
) -> Option<(PlayerId, EffectChoice)> {
    while let Some(&creature) = creatures.first() {
        let controller = s.object(creature)?.controller;
        let options = attack_options_of(s, controller, of);
        match options.len() {
            0 => {}
            1 => set_attacking(s, creature, options[0]),
            _ => {
                return Some((
                    controller,
                    EffectChoice::AttackTarget {
                        creatures,
                        options,
                        of,
                    },
                ));
            }
        }
        creatures.remove(0);
    }
    None
}

/// Rule 508.4: the creature is attacking, but never "attacked", so nothing
/// triggers on it (508.3a) and it isn't "declared" (508.4c).
pub(super) fn set_attacking(
    s: &mut GameState,
    creature: ObjectId,
    target: crate::object::AttackTarget,
) {
    if let Some(o) = s.object_mut(creature) {
        // Rule 508.7a: one that was already attacking stays in combat, so
        // it stays blocked if it was (509.1h).
        if !o.is_attacking() {
            o.blocked = false;
        }
        o.attacking = Some(target);
    }
    s.turn.had_attackers = true;
    s.log(msg!("log-is-attacking", card = s.name_arg(creature)));
}

/// Rule 614.5: how many coins `player` flips for each they'd flip: twice as
/// many for each effect that has them flip two and ignore one.
pub(crate) fn times_flipped(s: &GameState, player: PlayerId) -> usize {
    let twice = crate::engine::replacement::static_effects(s, None)
        .into_iter()
        .filter(|(src, _, st)| {
            matches!(st, StaticAbility::CoinsFlippedTwice { who }
                if GameState::who_ok(*who, player, src.controller))
        })
        .count();
    1 << twice.min(8)
}

/// Rule 705.3: whether a static ability says the coins `player` flips now
/// come up heads and they win those flips (`StaticAbility::CoinsComeUpHeads`).
pub(crate) fn coins_come_up_heads(s: &GameState, player: PlayerId) -> bool {
    crate::engine::replacement::static_effects(s, None)
        .into_iter()
        .any(|(src, _, st)| {
            matches!(st, StaticAbility::CoinsComeUpHeads { who }
                if GameState::who_ok(who, player, src.controller))
        })
}

/// Answers an `EffectChoice::OrderTimestamps` (rule 613.7m): the objects get
/// their group's timestamps in the chosen order.
pub(super) fn order_timestamps(s: &mut GameState, group: &[ObjectId], order: &[ObjectId]) -> bool {
    if order.len() != group.len() || !group.iter().all(|g| order.contains(g)) {
        return false;
    }
    let mut stamps: Vec<u64> = group
        .iter()
        .filter_map(|id| s.object(*id).map(|o| o.timestamp))
        .collect();
    stamps.sort_unstable();
    for (id, t) in order.iter().zip(stamps) {
        if let Some(o) = s.object_mut(*id) {
            o.timestamp = t;
        }
    }
    true
}

/// Rule 122.1: removes up to `count` counters of `kind` from a permanent
/// (firing "whenever counters are removed" triggers) or a player (poison,
/// energy, ...); the number removed.
pub(crate) fn remove_counters_from(
    s: &mut GameState,
    from: Target,
    kind: &CounterKind,
    count: u32,
    by: Option<PlayerId>,
) -> u32 {
    match from {
        Target::Object(id) => remove_counters(s, id, kind, count, by),
        Target::Player(p) => {
            let has = s.player(p).counter(kind);
            let removed = has.min(count);
            if removed > 0 {
                s.player_mut(p).set_counter(kind.clone(), has - removed);
                s.log(msg!(
                    "log-counters-removed",
                    counters = crate::engine::log::counters(removed, kind),
                    card = s.player_arg(p)
                ));
                triggers::fire(
                    s,
                    crate::event::GameEvent::PlayerCountersRemoved {
                        player: p,
                        counter: kind.clone(),
                        count: removed,
                        remaining: has - removed,
                        by,
                    },
                );
            }
            removed
        }
        _ => 0,
    }
}

/// Rule 122.5: `by` moves these counters, all that were chosen, from one
/// object to another; how many moved.
pub(super) fn move_chosen_counters(
    s: &mut GameState,
    from: ObjectId,
    to: ObjectId,
    counters: &[(CounterKind, u32)],
    by: PlayerId,
) -> u32 {
    counters
        .iter()
        .map(|(kind, n)| move_counters(s, from, to, kind, *n, by))
        .sum()
}

/// Rule 122.1: removes up to `count` counters of `kind` from an object, or
/// none if they can't be removed (101.2); the number removed.
pub(crate) fn remove_counters(
    s: &mut GameState,
    id: ObjectId,
    kind: &CounterKind,
    count: u32,
    by: Option<PlayerId>,
) -> u32 {
    let removed = s.object(id).map_or(0, |o| o.counter(kind)).min(count);
    if removed == 0 || s.cant_lose_counters(id, kind) {
        return 0;
    }
    s.log(msg!(
        "log-counters-removed",
        counters = crate::engine::log::counters(removed, kind),
        card = s.name_arg(id)
    ));
    take_counters(s, id, kind, removed, by);
    removed
}

/// Takes `count` counters of `kind`, which are there and can be removed, off
/// an object ("whenever counters are removed" triggers).
fn take_counters(
    s: &mut GameState,
    id: ObjectId,
    kind: &CounterKind,
    count: u32,
    by: Option<PlayerId>,
) {
    let Some(obj) = s.object_mut(id) else {
        return;
    };
    let remaining = obj.counter(kind) - count;
    if remaining == 0 {
        obj.counters.remove(kind);
    } else {
        obj.counters.insert(kind.clone(), remaining);
    }
    triggers::fire(
        s,
        crate::event::GameEvent::CountersRemoved {
            object: id,
            counter: kind.clone(),
            count,
            remaining,
            by,
        },
    );
}

/// Rule 122.5: `by` moves `count` counters of `kind`, which are on `from`,
/// onto `to`: they're removed from the one and put on the other. A counter
/// that can't be removed, or can't be put there (the object it's on, or one
/// that can't have counters put on it), doesn't move.
fn move_counters(
    s: &mut GameState,
    from: ObjectId,
    to: ObjectId,
    kind: &CounterKind,
    count: u32,
    by: PlayerId,
) -> u32 {
    if from == to
        || count == 0
        || s.cant_lose_counters(from, kind)
        || s.cant_have_counters(to, kind)
    {
        return 0;
    }
    s.log(msg!(
        "log-counters-moved",
        counters = crate::engine::log::counters(count, kind),
        from = s.name_arg(from),
        to = s.name_arg(to)
    ));
    take_counters(s, from, kind, count, Some(by));
    put_counters(s, to, kind, count, by);
    count
}

/// `player` had something chosen at random (`GameEvent::ChoseAtRandom`).
pub(crate) fn chose_at_random(
    s: &mut GameState,
    player: PlayerId,
    what: crate::event::RandomChoice,
) {
    triggers::fire(s, crate::event::GameEvent::ChoseAtRandom { player, what });
}

/// Rules 700.3 / 608.2d: the resolving spell or ability had `player` guess
/// or group cards or permanents into piles; recorded once for it, however
/// many times it does.
pub(crate) fn guessed_or_made_piles(s: &mut GameState, ctx: &ResolutionContext, player: PlayerId) {
    let began = ctx.events_from.unwrap_or(0) as usize;
    let recorded = |e: &crate::event::GameEvent| {
        matches!(e, crate::event::GameEvent::GuessedOrMadePiles { .. })
    };
    let since = s.history.this_turn.since(began);
    if !since.iter().any(recorded) {
        let source = ctx.source;
        triggers::fire(
            s,
            crate::event::GameEvent::GuessedOrMadePiles { player, source },
        );
    }
}

/// Rule 122.1: the object `from` names, or the player it does ("target
/// permanent or player" has counters too: poison, energy, ...), and the
/// counters there.
fn counters_held(
    s: &GameState,
    ctx: &ResolutionContext,
    from: &Objects,
) -> Option<(Target, Vec<(CounterKind, u32)>)> {
    let holder = match (object_ids(s, ctx, from).first().copied(), from) {
        (Some(id), _) => Target::Object(id),
        (None, Objects::Target(i)) => ctx.target(*i).filter(|t| matches!(t, Target::Player(_)))?,
        (None, Objects::Triggering) => Target::Player(ctx.triggering_player()?),
        _ => return None,
    };
    let kinds = match holder {
        Target::Object(id) => s.removable_counters(id),
        Target::Player(p) => {
            let counters = s.player(p).counters.iter().filter(|(_, n)| **n > 0);
            counters.map(|(k, n)| (k.clone(), *n)).collect()
        }
        Target::Unchosen => vec![],
    };
    Some((holder, kinds))
}

/// Rules 701.17a-b: `p` mills `count` cards (as many as the library holds),
/// after replacement effects on the milling (614.1a); returns the cards
/// milled, where they went (701.17c). The caller fires their events
/// (`fire_milled`) once every card milled at the same time has moved.
pub(crate) fn mill(s: &mut GameState, p: PlayerId, count: u32) -> Vec<ObjectId> {
    let mut milled = vec![];
    // Rule 614.1a: "they mill twice that many cards instead",
    // "that many cards plus N instead".
    let mut count = count;
    crate::engine::replacement::apply_all(
        s,
        &mut count,
        p,
        crate::target::Target::Player(p),
        |s, count| {
            msg!(
                "replacement-event-mill",
                player = s.player_arg(p),
                count = *count
            )
        },
        |s, count| {
            if *count == 0 {
                return vec![];
            }
            count_modifying_effects(
                s,
                |event, src| matches!(event, ProposedEvent::Mill { who } if GameState::who_ok(*who, p, src.controller)),
            )
        },
        |_, count, instead| *count = modified_counter_count(*count, &instead),
    );
    // Rule 701.17a: top cards to the graveyard; 701.17b: never
    // more than the library holds. 701.17c: "the milled cards"
    // are found where they went (`moved` below); 701.17d: an
    // effect asking about "the milled card" gets every card
    // milled.
    let top: Vec<ObjectId> = s
        .player(p)
        .library
        .iter()
        .take(count as usize)
        .copied()
        .collect();
    for id in top {
        if let Some(new) = zones::move_object(s, id, Zone::Graveyard(p)) {
            milled.push(new);
        }
    }
    s.log(msg!("log-mills", player = s.player_arg(p), count = count));
    milled
}

/// Rules 701.17a / 603.2c: the events of the cards players milled at the same
/// time, all of them there already. Returns the cards.
pub(crate) fn fire_milled(s: &mut GameState, milled: Vec<(PlayerId, ObjectId)>) -> Vec<ObjectId> {
    for &(player, card) in &milled {
        triggers::fire(s, crate::event::GameEvent::Milled { player, card });
    }
    // "A player mills one or more cards": each player's, together.
    for of_player in milled.chunk_by(|a, b| a.0 == b.0) {
        let player = of_player[0].0;
        let cards = of_player.iter().map(|&(_, card)| card).collect();
        triggers::fire(
            s,
            crate::event::GameEvent::FinishedMilling { player, cards },
        );
    }
    milled.into_iter().map(|(_, card)| card).collect()
}

/// Rules 608.2d / 101.4: `player` secretly chose this number
/// (`Effect::SecretlyChooseNumbers`): only they know it until it's revealed.
pub(super) fn secretly_chosen(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    player: PlayerId,
    number: u32,
) {
    s.log(msg!(
        "log-secretly-chooses-number",
        player = s.player_arg(player)
    ));
    ctx.secret_numbers.push(crate::state::SecretNumber {
        player,
        number,
        revealed: false,
    });
}

/// Rule 608.2d: `player` guessed that it's this number (`NumberGuess`).
pub(super) fn guessed(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    player: PlayerId,
    number: u32,
) {
    s.log(msg!(
        "log-guesses-number",
        player = s.player_arg(player),
        number = number
    ));
    ctx.guessed_number = Some(number);
}

/// Rule 608.2d: whether a player can't choose to do `effect` ("you may
/// [effect]"), alone or followed by "if you do, ...", because it can't be
/// done.
fn impossible(s: &GameState, ctx: &ResolutionContext, effect: &Effect) -> bool {
    let searcher = ctx.that_player.unwrap_or(ctx.controller);
    let number = |n: &Amount| amount(s, ctx, n).max(0) as u32;
    match effect {
        Effect::Sequence(effects) => effects
            .iter()
            .find(|e| !matches!(e, Effect::StartNaming))
            .is_some_and(|e| impossible(s, ctx, e)),
        // Rule 101.4: chosen now, done once all have chosen.
        Effect::OnceAllHaveChosen(later) => impossible(s, ctx, later),
        Effect::Worded { effect, .. } => impossible(s, ctx, effect),
        // Impossible for every one of them.
        Effect::ForEachPlayer {
            players: each,
            effect,
        } => {
            let each = players(s, ctx, *each);
            !each.is_empty()
                && each.into_iter().all(|p| {
                    let ctx = ResolutionContext {
                        that_player: Some(p),
                        ..ctx.clone()
                    };
                    impossible(s, &ctx, effect)
                })
        }
        // Rules 121.2b / 121.3 / 121.3a: a player who can't draw that many
        // cards; an empty library doesn't matter.
        Effect::DrawCards { player, count } => players(s, ctx, *player)
            .into_iter()
            .any(|p| !s.can_draw_cards(p, number(count))),
        // Rules 701.23 / 101.2: a search of libraries its searcher can't
        // search at all (Leonin Arbiter's rulings: nor is anything shuffled).
        Effect::Search { .. } => s.cant_search(searcher, searcher, ctx.controller),
        Effect::ChooseCards { chooser, from, .. } if from.searches_library() => {
            let Some(chooser) = players(s, ctx, *chooser).first().copied() else {
                return false;
            };
            let libraries = searched_libraries(s, ctx, chooser, from);
            !libraries.is_empty()
                && libraries
                    .iter()
                    .all(|owner| s.cant_search(chooser, *owner, ctx.controller))
                && !matches!(from, crate::effect::CardSource::Several(_))
        }
        // Rule 701.17b: more cards than the library holds can't be milled
        // ("you may mill two cards" with one).
        Effect::Mill { player, count } => players(s, ctx, *player)
            .into_iter()
            .any(|p| (s.player(p).library.len() as u32) < number(count)),
        // Rule 122.1: nor more counters removed than any of the objects has
        // now; one that has left the battlefield has none, whatever it had.
        Effect::RemoveCounters {
            from,
            counter,
            count,
        } => {
            let least = number(count);
            !object_ids(s, ctx, from)
                .into_iter()
                .filter_map(|id| s.object(id))
                .any(|o| o.counter(counter) >= least)
        }
        Effect::RemoveCountersOfAnyKind { from, count } => counters_held(s, ctx, from)
            .is_none_or(|(_, kinds)| kinds.iter().map(|(_, n)| n).sum::<u32>() < number(count)),
        _ => false,
    }
}

/// Rules 611.2c / 613.1f: the listed abilities (`AbilitiesOf`) the objects
/// matching its filter have now, each once.
fn abilities_of_now(
    s: &GameState,
    ctx: &ResolutionContext,
    of: &crate::effect::AbilitiesOf,
) -> Vec<Ability> {
    let mut out: Vec<Ability> = vec![];
    for id in targets::matching_objects(s, &of.from, Asker::of(ctx)) {
        let Some(chars) = s.characteristics_arc(id) else {
            continue;
        };
        for a in chars.abilities.iter() {
            let listed = match a {
                // Rule 702.16a: a protection ability.
                Ability::ProtectionFrom(_)
                | Ability::ProtectionKeepingAuras { .. }
                | Ability::ProtectionKeepingAttached { .. } => of.protection,
                // Rule 702.14c: every landwalk ability.
                Ability::Landwalk(_) => of.landwalk,
                // Rule 702.11e: "hexproof from [quality]" is a hexproof
                // ability.
                Ability::HexproofFrom(_) | Ability::HexproofFromAbilities => {
                    of.keywords.contains(&crate::ability::Keyword::Hexproof)
                }
                Ability::Keyword(k) => {
                    of.keywords.contains(k) || (k.landwalk_type().is_some() && of.landwalk)
                }
                _ => false,
            };
            if listed && !out.contains(a) {
                out.push(a.clone());
            }
        }
    }
    out
}
