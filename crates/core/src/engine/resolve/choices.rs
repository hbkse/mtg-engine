//! Rule 608.2d: continuing a resolution after a player answers the choice
//! it paused on.

use super::effects::{put_card, shuffle_library};
use crate::action::{AdditionalCost, Payment};
use crate::engine::asker::Asker;
use crate::engine::damage::pay_life;
use crate::engine::{status, targets, turn, zones};
use crate::error::InvalidAction;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::state::{Decision, EffectChoice, FoundCard, GameState, PlayPermission};
use crate::target::Target;
use crate::zone::Zone;

/// Continues a paused resolution after the player chose objects.
pub(crate) fn answer_objects(
    s: &mut GameState,
    player: PlayerId,
    objects: Vec<ObjectId>,
) -> Result<(), InvalidAction> {
    let Some(Decision::EffectChoice { choice, .. }) = s.pending.clone() else {
        return Err(InvalidAction::NoDecisionPending);
    };
    let unique = |objects: &[ObjectId]| {
        objects
            .iter()
            .enumerate()
            .all(|(i, o)| !objects[..i].contains(o))
    };
    let subset = |objects: &[ObjectId], of: &[ObjectId]| objects.iter().all(|o| of.contains(o));
    let bad = |reason: crate::i18n::Message| InvalidAction::InvalidChoice { reason };
    match &choice {
        EffectChoice::Discard {
            count,
            optional,
            up_to,
            ..
        } => {
            if *up_to {
                // "Any number": up to `count` of their cards (701.9b).
                let hand = &s.player(player).hand;
                if !unique(&objects) || objects.len() > *count || !subset(&objects, hand) {
                    return Err(bad(crate::i18n::msg!("errors-choose-any-in-hand")));
                }
            } else if !(*optional && objects.is_empty()) {
                turn::check_cards_in_hand(s, player, *count, &objects)?;
            }
        }
        EffectChoice::DiscardToLibrary { discarded, .. } => {
            if !unique(&objects) || !subset(&objects, discarded) {
                return Err(bad(crate::i18n::msg!("errors-choose-among-discarded")));
            }
        }
        EffectChoice::OrderTimestamps { objects: group, .. } => {
            if !unique(&objects) || objects.len() != group.len() || !subset(&objects, group) {
                return Err(bad(crate::i18n::msg!("errors-order-all-permanents")));
            }
        }
        EffectChoice::OrderCards { cards, .. } | EffectChoice::ArrangeGraveyard { cards } => {
            if !unique(&objects) || objects.len() != cards.len() || !subset(&objects, cards) {
                return Err(bad(crate::i18n::msg!("errors-order-all-cards")));
            }
        }
        EffectChoice::LibraryPositions { cards, top, .. } => {
            let all = top.is_some();
            if !unique(&objects)
                || !subset(&objects, cards)
                || (all && objects.len() != cards.len())
            {
                return Err(bad(if all {
                    crate::i18n::msg!("errors-order-all-cards")
                } else {
                    crate::i18n::msg!("errors-choose-top-in-order")
                }));
            }
        }
        EffectChoice::SacrificeOrDiscard { candidates, .. } => {
            if objects.len() > 1 || !subset(&objects, candidates) {
                return Err(bad(crate::i18n::msg!("errors-choose-one-or-none")));
            }
        }
        EffectChoice::Behold { candidates, .. } => {
            if objects.len() > 1 || !subset(&objects, candidates) {
                return Err(bad(crate::i18n::msg!("errors-behold-one-or-none")));
            }
        }
        EffectChoice::Blight {
            candidates,
            optional,
            ..
        } => {
            let declined = *optional && objects.is_empty();
            if !declined && (objects.len() != 1 || !subset(&objects, candidates)) {
                return Err(bad(crate::i18n::msg!("errors-choose-blight")));
            }
        }
        EffectChoice::Sacrifice {
            count,
            candidates,
            optional,
            ..
        } => {
            let declined = *optional && objects.is_empty();
            if !declined
                && (objects.len() != *count || !unique(&objects) || !subset(&objects, candidates))
            {
                return Err(bad(crate::i18n::msg!(
                    "errors-choose-exactly-candidates",
                    count = *count
                )));
            }
        }
        EffectChoice::Scry { looked }
        | EffectChoice::Fateseal { looked }
        | EffectChoice::Surveil { looked } => {
            if !unique(&objects) || !subset(&objects, looked) {
                return Err(bad(crate::i18n::msg!("errors-choose-among-looked-at")));
            }
        }
        EffectChoice::TapAnyNumber { candidates, .. } => {
            if !unique(&objects) || !subset(&objects, candidates) {
                return Err(bad(crate::i18n::msg!("errors-choose-any-candidates")));
            }
        }
        EffectChoice::ChooseCards {
            min,
            max,
            candidates,
            together,
            ..
        } => {
            // Rule 608.2d: requirements on the chosen cards as a whole
            // ("with different names", rule 201.2c; "with total mana value
            // N or less").
            together_ok(s, player, together, &objects)?;
            // Rule 701.23b: a search for cards with a stated quality may
            // find fewer (it's hidden information); 701.23d: one for just a
            // number of cards must find as many as there are, up to that.
            // Rule 608.2d: "a [card] and a [card]": as many as can be
            // chosen, each a different one of the descriptions.
            let ctx = crate::state::ResolutionContext::new(player, ObjectId(u32::MAX));
            let min = (*min).min(targets::most_chosen_together(s, together, candidates, &ctx));
            if objects.len() < min
                || objects.len() > *max
                || !unique(&objects)
                || !subset(&objects, candidates)
            {
                return Err(bad(crate::i18n::msg!(
                    "errors-choose-between-candidates",
                    min = min,
                    max = *max
                )));
            }
        }
        EffectChoice::Untap {
            candidates, max, ..
        } => {
            if objects.len() > *max || !unique(&objects) || !subset(&objects, candidates) {
                return Err(bad(crate::i18n::msg!(
                    "errors-choose-up-to-candidates",
                    max = *max
                )));
            }
        }
        EffectChoice::GrantPlay {
            candidates, max, ..
        } => {
            let min = 1.min(candidates.len());
            if objects.len() < min
                || objects.len() > *max
                || !unique(&objects)
                || !subset(&objects, candidates)
            {
                return Err(bad(crate::i18n::msg!(
                    "errors-choose-between-exiled",
                    min = min,
                    max = *max
                )));
            }
        }
        EffectChoice::SeparatePiles { cards, .. } => {
            if !unique(&objects) || !subset(&objects, cards) {
                return Err(bad(crate::i18n::msg!("errors-choose-among-looked-at")));
            }
        }
        EffectChoice::ChooseObjects {
            candidates,
            count,
            per_type,
            up_to,
            together,
            ..
        } => {
            if !unique(&objects) || !subset(&objects, candidates) {
                return Err(bad(crate::i18n::msg!("errors-choose-among-candidates")));
            }
            together_ok(s, player, together, &objects)?;
            if *up_to {
                if objects.len() > *count {
                    return Err(bad(crate::i18n::msg!(
                        "errors-choose-up-to-candidates",
                        max = *count
                    )));
                }
            } else if *per_type {
                // `count` of each permanent type present (or all of that
                // type, if fewer): one with several types may be chosen for
                // any of them or for all, so there may be more of a type,
                // but each is chosen for one that has room for it.
                let types = crate::card::CardType::PERMANENT_TYPES;
                let of_types: Vec<Vec<usize>> = (objects.iter())
                    .map(|id| {
                        let what = s.characteristics_arc(*id);
                        (0..types.len())
                            .filter(|t| what.as_ref().is_some_and(|c| c.has_type(types[*t])))
                            .collect()
                    })
                    .collect();
                let places: Vec<Vec<usize>> = (of_types.iter())
                    .map(|of| {
                        (of.iter())
                            .flat_map(|t| t * count..(t + 1) * count)
                            .collect()
                    })
                    .collect();
                let fits = crate::engine::targets::assign_distinct(&places, &mut vec![]);
                for (t, ty) in types.into_iter().enumerate() {
                    let has_type = |id: &&ObjectId| {
                        s.characteristics_arc(**id).is_some_and(|c| c.has_type(ty))
                    };
                    let present = candidates.iter().filter(has_type).count();
                    let chosen = of_types.iter().filter(|of| of.contains(&t)).count();
                    if chosen < present.min(*count) || !fits && chosen > *count {
                        return Err(bad(crate::i18n::msg!(
                            "errors-choose-exactly-of-type",
                            count = *count,
                            kind = crate::queries::describe::card_type_name(ty, *count as u32)
                        )));
                    }
                }
            } else if objects.len() != (*count).min(candidates.len()) {
                return Err(bad(crate::i18n::msg!(
                    "errors-choose-exactly-candidates",
                    count = *count
                )));
            }
        }
        // Rule 608.2d: each point of damage to one of the candidates, all
        // of it divided.
        EffectChoice::DivideDamage {
            candidates, amount, ..
        } => {
            if objects.len() != *amount as usize || !subset(&objects, candidates) {
                return Err(bad(crate::i18n::msg!(
                    "errors-divide-damage",
                    amount = *amount
                )));
            }
        }
        // Rule 608.2d: each counter to one of the candidates, all of them
        // given out (each object listed gets at least one by being listed).
        EffectChoice::DistributeCounters {
            candidates, count, ..
        } => {
            if objects.len() != *count as usize || !subset(&objects, candidates) {
                return Err(bad(crate::i18n::msg!(
                    "errors-distribute-counters",
                    count = *count
                )));
            }
        }
        EffectChoice::Optional { .. }
        | EffectChoice::ApplyReplacement { .. }
        | EffectChoice::AssignItsDamageYourself { .. }
        | EffectChoice::ChoiceOf { .. }
        | EffectChoice::HybridMana { .. }
        | EffectChoice::PayCost { .. }
        | EffectChoice::ChooseCost { .. }
        | EffectChoice::TopOrBottom { .. }
        | EffectChoice::MutateOver { .. }
        | EffectChoice::ChoosePile { .. }
        | EffectChoice::FromOutsideGame { .. }
        | EffectChoice::RevealFromOutsideGame { .. }
        | EffectChoice::ChooseRevealedFromOutsideGame { .. }
        | EffectChoice::SearchWithOutsideGame { .. }
        | EffectChoice::ChooseFoundCards { .. }
        | EffectChoice::RemoveCounters { .. }
        | EffectChoice::CounterKind { .. }
        | EffectChoice::AttackTarget { .. }
        | EffectChoice::Fight { .. }
        | EffectChoice::DamageRecipient { .. }
        | EffectChoice::ChangeText { .. }
        | EffectChoice::ChangeCreatureType { .. }
        | EffectChoice::CreatureType
        | EffectChoice::CreatureTypeAmong { .. }
        | EffectChoice::CreatureTypeOtherThan { .. }
        | EffectChoice::CardName { .. }
        | EffectChoice::Color
        | EffectChoice::CardType
        | EffectChoice::PermanentType
        | EffectChoice::CardTypeAmong { .. }
        | EffectChoice::FriendOrFoe { .. }
        | EffectChoice::Colors
        | EffectChoice::Number { .. }
        | EffectChoice::NumberAmong { .. }
        | EffectChoice::Vote { .. }
        | EffectChoice::BidLife { .. }
        | EffectChoice::ActivateManaAbilities { .. }
        | EffectChoice::ChooseDungeon { .. }
        | EffectChoice::ChooseRoom { .. }
        | EffectChoice::BasicLandType
        | EffectChoice::LandType
        | EffectChoice::PlaneswalkerType
        | EffectChoice::NonbasicLandType
        | EffectChoice::SecondBasicLandType
        | EffectChoice::NewTargets { .. }
        | EffectChoice::CastCopy { .. }
        | EffectChoice::CastIfAble { .. }
        | EffectChoice::CastOneOfCopies { .. }
        | EffectChoice::CastAnyOf { .. }
        | EffectChoice::Proliferate { .. } => {
            return Err(InvalidAction::DecisionPending {
                decision: Box::new(s.pending.clone().unwrap()),
            });
        }
    }
    let mut paused = s
        .paused_resolution
        .take()
        .ok_or(InvalidAction::NoDecisionPending)?;
    s.pending = None;
    match choice {
        // Rules 120.3 / 608.2d: the damage is dealt all at once.
        EffectChoice::DivideDamage { source, .. } => {
            let mut got: Vec<ObjectId> = vec![];
            for id in &objects {
                if !got.contains(id) {
                    got.push(*id);
                }
            }
            let first_event = s.history.this_turn.len();
            let events = got
                .iter()
                .map(|id| {
                    let n = objects.iter().filter(|o| *o == id).count() as i32;
                    let to = crate::engine::damage::DamageTarget::Object(*id);
                    (source, to, n, false)
                })
                .collect();
            crate::engine::damage::deal_simultaneously(s, events);
            crate::engine::damage::dealt_at_once(s, first_event);
        }
        EffectChoice::DistributeCounters { counter, .. } => {
            let mut got: Vec<ObjectId> = vec![];
            for id in &objects {
                if !got.contains(id) {
                    got.push(*id);
                }
            }
            for id in &got {
                let n = objects.iter().filter(|o| *o == id).count() as u32;
                crate::engine::resolve::put_counters(s, *id, &counter, n, player);
            }
            paused.ctx.last_chosen = got;
        }
        EffectChoice::SeparatePiles {
            cards,
            chooser,
            chosen,
            other,
            face_down_pile,
            all_face_down,
            piles,
            mut made,
            at_random,
            add_to_chosen,
            choose_later,
        } => {
            let rest: Vec<ObjectId> = cards.into_iter().filter(|c| !objects.contains(c)).collect();
            made.push(objects);
            // Rule 700.3: more piles to make, from the cards not yet in one.
            if (made.len() as u32) + 1 < piles {
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::SeparatePiles {
                        cards: rest,
                        chooser,
                        chosen,
                        other,
                        face_down_pile,
                        all_face_down,
                        piles,
                        made,
                        at_random,
                        add_to_chosen,
                        choose_later,
                    },
                });
                return Ok(());
            }
            // The rest form the last pile (rule 700.3a).
            made.push(rest);
            crate::engine::resolve::guessed_or_made_piles(s, &paused.ctx, player);
            // Rule 406.3: the face-up pile is seen by every player; the
            // face-down one only by the player who separated them.
            if face_down_pile {
                crate::visibility::show(s, &made[1], None, crate::visibility::RevealEnds::Effect);
            }
            if let [first, second] = made.as_slice() {
                s.log(msg!(
                    "log-separates-piles",
                    player = s.player_arg(player),
                    first = first.len(),
                    second = second.len()
                ));
            } else {
                s.log(msg!(
                    "log-separates-into-piles",
                    player = s.player_arg(player),
                    count = made.len()
                ));
            }
            if choose_later {
                // Rules 101.4 / 608.2c: chosen by a later instruction.
                paused.ctx.tracked.extend(made.swap_remove(0));
            } else if at_random {
                // Each pile equally likely, empty ones included (700.3d).
                let pick = s.rng.below(made.len() as u64) as usize;
                s.log(msg!(
                    "log-pile-chosen-at-random",
                    player = s.player_arg(player)
                ));
                if let Some(order) =
                    put_piles(s, &mut paused, made, pick, chosen, other, add_to_chosen)
                {
                    s.paused_resolution = Some(paused);
                    s.pending = Some(Decision::EffectChoice {
                        player: order.0,
                        choice: order.1,
                    });
                    return Ok(());
                }
            } else {
                // The piles are made; the chooser picks one (rule 608.2d).
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player: chooser,
                    choice: EffectChoice::ChoosePile {
                        piles: made,
                        chosen,
                        other,
                        add_to_chosen,
                    },
                });
                return Ok(());
            }
        }
        EffectChoice::Discard {
            then, otherwise, ..
        } => {
            // "You may put it on top of your library instead": which ones
            // is asked first.
            if !objects.is_empty()
                && may_put_discards_on_library(s, player, &objects, paused.ctx.controller)
            {
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player,
                    choice: EffectChoice::DiscardToLibrary {
                        discarded: objects,
                        then,
                        otherwise,
                    },
                });
                return Ok(());
            }
            finish_discard(s, &mut paused, player, objects, vec![], then, otherwise);
        }
        // Rule 401.4: the owner's cards for the top, in order, then the
        // order of the rest on the bottom (asked only for two or more).
        EffectChoice::LibraryPositions { cards, top, then } => {
            let (on_top, on_bottom) = match top {
                Some(on_top) => (on_top, objects),
                None => {
                    let rest: Vec<ObjectId> = cards
                        .iter()
                        .copied()
                        .filter(|id| !objects.contains(id))
                        .collect();
                    if rest.len() > 1 {
                        s.paused_resolution = Some(paused);
                        s.pending = Some(Decision::EffectChoice {
                            player,
                            choice: EffectChoice::LibraryPositions {
                                cards: rest,
                                top: Some(objects),
                                then,
                            },
                        });
                        return Ok(());
                    }
                    (objects, rest)
                }
            };
            let next = match *then {
                crate::effect::Effect::PutIntoLibrariesAsChosen {
                    ask,
                    mut top,
                    mut bottom,
                } => {
                    top.extend(on_top);
                    bottom.extend(on_bottom);
                    crate::effect::Effect::PutIntoLibrariesAsChosen { ask, top, bottom }
                }
                other => other,
            };
            paused.remaining.insert(0, next);
        }
        // Rule 404.2: the first named ends up on top (the graveyard's last).
        EffectChoice::ArrangeGraveyard { .. } => {
            s.player_mut(player).graveyard = objects.iter().rev().copied().collect();
            s.log(msg!(
                "log-arranges-graveyard",
                player = s.player_arg(player)
            ));
        }
        // Rule 401.4: the first named ends up on top (of the cards put on
        // top, or of those put on the bottom).
        EffectChoice::OrderCards { bottom, .. } => {
            let mut arrived = vec![];
            // Rule 405.1: a spell among them leaves the stack with its entry.
            for id in &objects {
                super::take_spell_off_stack(s, *id);
            }
            if bottom {
                for id in &objects {
                    arrived.extend(zones::move_to_library_bottom(s, *id));
                }
            } else {
                for id in objects.iter().rev() {
                    if let Some(owner) = s.object(*id).map(|o| o.owner) {
                        arrived.extend(zones::move_object(s, *id, Zone::Library(owner)));
                    }
                }
            }
            // Rule 401.4: the order is theirs to know.
            crate::visibility::placed_together(
                s,
                &arrived,
                crate::visibility::Arranged::By(player),
            );
            paused.ctx.last_count = Some(arrived.len() as i32);
            paused.ctx.last_moved = arrived;
        }
        EffectChoice::OrderTimestamps {
            objects: group,
            then,
        } => {
            super::effects::order_timestamps(s, &group, &objects);
            if let Some(((next, objects), rest)) = then.split_first() {
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player: *next,
                    choice: EffectChoice::OrderTimestamps {
                        objects: objects.clone(),
                        then: rest.to_vec(),
                    },
                });
                return Ok(());
            }
        }
        EffectChoice::DiscardToLibrary {
            discarded,
            then,
            otherwise,
        } => {
            finish_discard(s, &mut paused, player, discarded, objects, then, otherwise);
        }
        // Rules 701.21a / 701.9a: a card in hand is discarded, a permanent
        // sacrificed.
        EffectChoice::SacrificeOrDiscard {
            then, otherwise, ..
        } => {
            let did = !objects.is_empty();
            let mut discarded = vec![];
            for id in objects {
                if s.player(player).hand.contains(&id) {
                    discarded.push(id);
                } else if let Some(new) = zones::sacrifice(s, id) {
                    paused.ctx.record_sacrifice(s, player, new);
                }
            }
            if let Some(next) = if did { then } else { otherwise } {
                paused.remaining.insert(0, *next);
            }
            // Rule 614.1a: a discard an effect lets them put on top of their
            // library instead is asked about first.
            if !discarded.is_empty() {
                paused.remaining.insert(
                    0,
                    crate::effect::Effect::DiscardChosen {
                        player,
                        cards: discarded,
                    },
                );
            }
        }
        // Rule 701.4a: the card is revealed or the permanent chosen;
        // nothing moves.
        EffectChoice::Behold {
            then, otherwise, ..
        } => {
            let did = !objects.is_empty();
            for id in &objects {
                s.log(msg!(
                    "log-beholds",
                    player = s.player_arg(player),
                    card = s.name_arg(*id)
                ));
                crate::visibility::show(s, &[*id], None, crate::visibility::RevealEnds::Effect);
            }
            if let Some(next) = if did { then } else { otherwise } {
                paused.remaining.insert(0, *next);
            }
        }
        EffectChoice::Blight {
            counters,
            then,
            otherwise,
            ..
        } => {
            let did = !objects.is_empty();
            if let Some(creature) = objects.first() {
                super::effects::blight(s, &mut paused.ctx, player, *creature, counters);
            }
            if let Some(next) = if did { then } else { otherwise } {
                paused.remaining.insert(0, *next);
            }
        }
        // Rule 101.4: one player's choice within "each player sacrifices".
        EffectChoice::Sacrifice { .. }
            if paused
                .ctx
                .simultaneous
                .as_ref()
                .is_some_and(|b| b.action == crate::state::SimultaneousAction::Sacrifice) =>
        {
            super::effects::player_sacrifices(s, &mut paused.ctx, player, objects);
        }
        EffectChoice::Sacrifice {
            then, otherwise, ..
        } => {
            let did = !objects.is_empty();
            let mut gone = vec![];
            for id in objects {
                if let Some(new) = zones::sacrifice(s, id) {
                    paused.ctx.record_sacrifice(s, player, new);
                    gone.push(new);
                }
            }
            paused.ctx.last_count = Some(gone.len() as i32);
            paused.ctx.last_moved = gone;
            if let Some(next) = if did { then } else { otherwise } {
                paused.remaining.insert(0, *next);
            }
        }
        EffectChoice::Untap { .. } => {
            status::tap_and_untap(s, &[], &objects);
        }
        // Rule 107.3f: the number chosen is X for what follows.
        EffectChoice::TapAnyNumber { .. } => {
            paused.ctx.last_count = Some(objects.len() as i32);
            status::tap_and_untap(s, &objects, &[]);
        }
        EffectChoice::GrantPlay {
            until,
            free,
            cast_only,
            ..
        } => {
            let turn = s.turn.number;
            for card in objects {
                s.play_permissions.push(PlayPermission {
                    source: Some(paused.ctx.source),
                    any_mana: false,
                    any_color: false,
                    colorless_as_any_color: false,
                    extra_generic: 0,
                    extra_mana: None,
                    extra_generic_unless_targets: None,
                    lands_enter_tapped: false,
                    permanents_enter_tapped: false,
                    player,
                    card,
                    until,
                    granted_on_turn: turn,
                    granted_by: Some(paused.ctx.controller),
                    free,
                    cast_only,
                    exiled_instead_of_graveyard: false,
                    life_for_mana_value: false,
                    waterbend_for_mana_value: false,
                    condition: None,
                    group: None,
                    group_plays: 1,
                    spell_max_mana_value: None,
                    library_bottom_instead_of_graveyard: false,
                    spells: None,
                    generic_reduction: 0,
                    one_of_each_type: vec![],
                    while_resolving: false,
                });
            }
        }
        // Rules 608.2e / 101.4: joining the earlier players' choices.
        EffectChoice::ChooseObjects { add_to_chosen, .. } => {
            if !add_to_chosen {
                paused.ctx.last_chosen.clear();
            }
            for id in objects {
                if !paused.ctx.last_chosen.contains(&id) {
                    paused.ctx.last_chosen.push(id);
                }
            }
        }
        EffectChoice::Fateseal { .. } => {
            // Rule 701.29a: the chosen cards go to the bottom of their
            // owner's library, in that order.
            let owner = objects
                .first()
                .and_then(|id| s.object(*id))
                .map(|o| o.owner);
            for id in objects {
                zones::move_to_library_bottom(s, id);
            }
            if let Some(owner) = owner {
                s.log(msg!(
                    "log-fateseals",
                    player = s.player_arg(player),
                    owner = s.player_arg(owner)
                ));
            }
        }
        EffectChoice::Scry { looked } => {
            // Rule 701.22a: the chosen cards go to the bottom, in that order.
            let bottom = objects.len() as u32;
            for id in objects {
                zones::move_to_library_bottom(s, id);
            }
            s.log(msg!("log-scries", player = s.player_arg(player)));
            // Rule 701.22d: "whenever you scry" triggers once it's complete.
            let scried = crate::event::GameEvent::Scried {
                player,
                looked: looked.len() as u32,
            };
            crate::engine::triggers::fire(s, scried);
            if bottom > 0 {
                let count = bottom;
                crate::engine::triggers::fire(
                    s,
                    crate::event::GameEvent::ScriedToBottom { player, count },
                );
            }
        }
        EffectChoice::Surveil { .. } => {
            // Rule 701.25a: the chosen cards go to the graveyard, as new
            // objects the next instruction may refer to (400.7j: "a card
            // put into your graveyard this way").
            let mut arrived = vec![];
            for id in objects {
                s.surveilling = Some(id);
                arrived.extend(zones::move_object(s, id, Zone::Graveyard(player)));
                s.surveilling = None;
            }
            paused.ctx.last_count = Some(arrived.len() as i32);
            paused.ctx.last_moved = arrived;
            s.log(msg!("log-surveils", player = s.player_arg(player)));
            // Rule 701.25d: "whenever you surveil" triggers once it's
            // complete.
            crate::engine::triggers::fire(s, crate::event::GameEvent::Surveilled { player });
        }
        EffectChoice::ChooseCards {
            looked,
            destination,
            rest,
            shuffles,
            reveals,
            ..
        } => {
            // Rule 701.20a: seen by everyone before they go anywhere.
            if reveals {
                crate::visibility::show(s, &objects, None, crate::visibility::RevealEnds::Effect);
            }
            let follow = super::effects::put_chosen_cards(
                s,
                &mut paused.ctx,
                player,
                objects,
                looked,
                destination,
                rest,
                shuffles,
            );
            paused.remaining.splice(0..0, follow);
        }
        EffectChoice::Optional { .. }
        | EffectChoice::ApplyReplacement { .. }
        | EffectChoice::AssignItsDamageYourself { .. }
        | EffectChoice::ChoiceOf { .. }
        | EffectChoice::HybridMana { .. }
        | EffectChoice::PayCost { .. }
        | EffectChoice::ChooseCost { .. }
        | EffectChoice::TopOrBottom { .. }
        | EffectChoice::MutateOver { .. }
        | EffectChoice::ChoosePile { .. }
        | EffectChoice::FromOutsideGame { .. }
        | EffectChoice::RevealFromOutsideGame { .. }
        | EffectChoice::ChooseRevealedFromOutsideGame { .. }
        | EffectChoice::SearchWithOutsideGame { .. }
        | EffectChoice::ChooseFoundCards { .. }
        | EffectChoice::RemoveCounters { .. }
        | EffectChoice::CounterKind { .. }
        | EffectChoice::AttackTarget { .. }
        | EffectChoice::Fight { .. }
        | EffectChoice::DamageRecipient { .. }
        | EffectChoice::ChangeText { .. }
        | EffectChoice::ChangeCreatureType { .. }
        | EffectChoice::CreatureType
        | EffectChoice::CreatureTypeAmong { .. }
        | EffectChoice::CreatureTypeOtherThan { .. }
        | EffectChoice::CardName { .. }
        | EffectChoice::Color
        | EffectChoice::CardType
        | EffectChoice::PermanentType
        | EffectChoice::CardTypeAmong { .. }
        | EffectChoice::FriendOrFoe { .. }
        | EffectChoice::Colors
        | EffectChoice::Number { .. }
        | EffectChoice::NumberAmong { .. }
        | EffectChoice::Vote { .. }
        | EffectChoice::BidLife { .. }
        | EffectChoice::ActivateManaAbilities { .. }
        | EffectChoice::ChooseDungeon { .. }
        | EffectChoice::ChooseRoom { .. }
        | EffectChoice::BasicLandType
        | EffectChoice::LandType
        | EffectChoice::PlaneswalkerType
        | EffectChoice::NonbasicLandType
        | EffectChoice::SecondBasicLandType
        | EffectChoice::NewTargets { .. }
        | EffectChoice::CastCopy { .. }
        | EffectChoice::CastIfAble { .. }
        | EffectChoice::CastOneOfCopies { .. }
        | EffectChoice::CastAnyOf { .. }
        | EffectChoice::Proliferate { .. } => unreachable!(),
    }
    s.paused_resolution = Some(paused);
    Ok(())
}

/// Continues a paused resolution after a player paid, or declined to pay,
/// a cost during resolution (rule 118.12 / 608.2g: mana abilities may be
/// activated while paying).
pub(crate) fn answer_pay_cost(
    s: &mut GameState,
    player: PlayerId,
    payment: Option<Payment>,
) -> Result<(), InvalidAction> {
    let Some(Decision::EffectChoice { choice, .. }) = s.pending.clone() else {
        return Err(InvalidAction::NoDecisionPending);
    };
    let EffectChoice::PayCost {
        mana,
        life,
        then,
        otherwise,
        waterbend,
        exile_from_graveyard,
        collect_evidence,
        exile,
        sacrifice,
        sacrifice_count,
        perform,
        discard,
        x_color,
        any_number_of_times,
        wanted: _,
    } = choice
    else {
        return Err(InvalidAction::DecisionPending {
            decision: Box::new(s.pending.clone().unwrap()),
        });
    };
    let mut x_paid = None;
    // Rule 118.12: the mana the cost spent ("spent this way").
    let mut mana_paid: Vec<crate::mana::ManaType> = vec![];
    // Rule 400.7j: the objects the cost exiled ("exile it"), as they were
    // and as they are in exile.
    let mut exiled_by_cost: Vec<(ObjectId, ObjectId)> = vec![];
    // Rule 701.21a: the permanents the cost sacrificed, as they are in their
    // owners' graveyards.
    let mut sacrificed_by_cost: Vec<ObjectId> = vec![];
    // Rule 701.9a: the cards the cost discarded, as they are now.
    let mut discarded_by_cost: Vec<ObjectId> = vec![];
    let paid = if let Some(mut payment) = payment {
        // Rules 118.12 / 701.21a: "and sacrifice a [permanent]" (or three):
        // exactly that many different candidates, named in the payment.
        let to_sacrifice: Vec<ObjectId> = payment
            .additional
            .iter()
            .filter_map(|c| match c {
                AdditionalCost::Sacrifice(id) => Some(*id),
                _ => None,
            })
            .collect();
        let needed = if sacrifice.is_empty() {
            0
        } else {
            sacrifice_count as usize
        };
        let mut distinct = to_sacrifice.clone();
        distinct.sort();
        distinct.dedup();
        if to_sacrifice.len() != needed
            || distinct.len() != needed
            || !to_sacrifice.iter().all(|id| sacrifice.contains(id))
        {
            return Err(InvalidAction::CannotPayCost {
                reason: if sacrifice.is_empty() {
                    crate::i18n::msg!("errors-cost-sacrifices-nothing")
                } else {
                    crate::i18n::msg!("errors-name-permanent-to-sacrifice", count = needed)
                },
            });
        }
        payment
            .additional
            .retain(|c| !matches!(c, AdditionalCost::Sacrifice(_)));
        // Rule 118.12: "and discard [N] cards": exactly that many different
        // cards in the payer's hand, named in the payment.
        let to_discard: Vec<ObjectId> = payment
            .additional
            .iter()
            .filter_map(|c| match c {
                AdditionalCost::Discard(id) => Some(*id),
                _ => None,
            })
            .collect();
        {
            let mut distinct = to_discard.clone();
            distinct.sort();
            distinct.dedup();
            if to_discard.len() != discard as usize
                || distinct.len() != to_discard.len()
                || to_discard
                    .iter()
                    .any(|id| !s.player(player).hand.contains(id))
            {
                return Err(InvalidAction::CannotPayCost {
                    reason: crate::i18n::msg!("errors-name-cards-to-discard", count = discard),
                });
            }
        }
        payment
            .additional
            .retain(|c| !matches!(c, AdditionalCost::Discard(_)));
        // Rule 701.59a: the cards collecting evidence, one entry when the
        // cost asks for it.
        let evidence: Vec<Vec<ObjectId>> = payment
            .additional
            .iter()
            .filter_map(|c| match c {
                AdditionalCost::CollectEvidence(ids) => Some(ids.clone()),
                _ => None,
            })
            .collect();
        let evidence = match (collect_evidence, evidence.as_slice()) {
            (None, []) => None,
            (Some(n), [cards]) => {
                crate::mechanics::collect_evidence::check(s, player, cards, n, &exile)?;
                Some(cards.clone())
            }
            (Some(0), []) => Some(vec![]),
            _ => {
                return Err(InvalidAction::CannotPayCost {
                    reason: match collect_evidence {
                        Some(n) => crate::i18n::msg!("errors-name-evidence", n = n),
                        None => crate::i18n::msg!("errors-cost-no-evidence"),
                    },
                });
            }
        };
        payment
            .additional
            .retain(|c| !matches!(c, AdditionalCost::CollectEvidence(_)));
        // Rule 119.4: life can be paid only from a life total at least that high.
        if s.player(player).life < life {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-cant-pay-life", life = life),
            });
        }
        // Rules 118.12 / 118.3: the cards the cost exiles from the payer's
        // graveyard, each a different card there, exactly as many as it
        // asks for.
        let exiled: Vec<ObjectId> = payment
            .additional
            .iter()
            .filter_map(|c| match c {
                AdditionalCost::Exile(id) => Some(*id),
                _ => None,
            })
            .collect();
        if exile_from_graveyard > 0 || !exiled.is_empty() {
            let mut distinct = exiled.clone();
            distinct.sort();
            distinct.dedup();
            if exiled.len() != exile_from_graveyard as usize
                || distinct.len() != exiled.len()
                || exiled
                    .iter()
                    .any(|id| !s.player(player).graveyard.contains(id))
            {
                return Err(InvalidAction::CannotPayCost {
                    reason: crate::i18n::msg!(
                        "errors-exile-from-graveyard",
                        count = exile_from_graveyard
                    ),
                });
            }
        }
        payment
            .additional
            .retain(|c| !matches!(c, AdditionalCost::Exile(_)));
        // Rules 701.67a-b: permanents tapped for a waterbend cost pay its
        // generic mana; nothing else may be named.
        // Rule 118.12: a cost paid any number of times, that many times (at
        // least once: declining is no payment).
        let mana = if any_number_of_times {
            if payment.times == 0 {
                return Err(InvalidAction::CannotPayCost {
                    reason: crate::i18n::msg!("errors-pay-how-many-times"),
                });
            }
            x_paid = Some(payment.times);
            let each = (0..payment.times).flat_map(|_| mana.symbols.iter().cloned());
            crate::mana::ManaCost::from(each.collect::<Vec<_>>())
        } else {
            mana
        };
        // Rules 118.13b / 107.4f: a Phyrexian symbol in a cost paid while a
        // spell or ability resolves is paid with mana of its color or 2
        // life, as the payer chooses now (`Payment::phyrexian_life`).
        let (mana, phyrexian_life) = crate::engine::casting::phyrexian_payment(
            s,
            player,
            &mana,
            &payment,
            crate::engine::costs::CostFor::Other,
        )?;
        let life = life + phyrexian_life;
        // Rule 119.4: the whole life payment, from a life total that high.
        if s.player(player).life < life {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-cant-pay-life", life = life),
            });
        }
        let (mana, benders) = crate::engine::tap_to_pay::reduce_resolution_cost(
            s, player, &mana, &payment, waterbend,
        )?;
        let before = s.clone();
        crate::engine::casting::activate_mana_sources_on_stack(s, player, &payment)?;
        // Rule 107.3: "you may pay {X}{R}": the payer chooses X by the mana
        // they put up; the rest of the cost is paid first, and X is the mana
        // left in the pool once the payment's mana abilities were activated.
        let has_x = mana.x_count() > 0;
        // Rules 106.6 / 702.24a: what the mana is spent on.
        let purpose = match then.as_deref() {
            Some(crate::effect::Effect::CumulativeUpkeepPaid) => {
                crate::engine::casting::PaymentPurpose::CumulativeUpkeep
            }
            _ => crate::engine::casting::PaymentPurpose::Other,
        };
        let mut fixed = mana.clone();
        fixed.symbols.retain(|m| *m != crate::mana::ManaSymbol::X);
        if has_x && payment.pool.as_deref() == Some(crate::engine::casting::WHICH_MANA) {
            crate::engine::casting::note_choice(crate::engine::casting::PoolChoice {
                units: s.player(player).mana_pool.units.clone(),
                cost: mana.clone(),
                pays: None,
            });
        }
        // Rule 106.4: with units named, only those pay, and all of them do: the
        // rest is set aside.
        let set_aside = match payment.pool.as_deref() {
            Some(named) if has_x && x_color.is_none() => {
                let units = &mut s.player_mut(player).mana_pool.units;
                let twice = named
                    .iter()
                    .enumerate()
                    .find(|(i, u)| named[..*i].contains(u));
                if let Some(position) =
                    (named.iter().find(|i| **i >= units.len())).or(twice.map(|(_, u)| u))
                {
                    *s = before;
                    return Err(InvalidAction::CannotPayCost {
                        reason: crate::i18n::msg!("errors-mana-no-such-unit", position = *position),
                    });
                }
                let mut i = 0;
                let (pays, aside) = std::mem::take(units).into_iter().partition(|_| {
                    i += 1;
                    named.contains(&(i - 1))
                });
                *units = pays;
                Some::<Vec<_>>(aside)
            }
            _ => None,
        };
        match crate::engine::casting::pay_from_pool_from(
            s,
            player,
            &fixed,
            has_x,
            0,
            purpose,
            // (With `x_color`, the named units pay the X, below.)
            payment.pool.as_deref().filter(|_| !has_x),
            None,
        ) {
            Ok(paid) => mana_paid = paid.units.iter().map(|u| u.kind).collect(),
            Err(e) => {
                *s = before;
                return Err(e);
            }
        }
        if let (true, Some(color)) = (has_x, x_color) {
            // Rules 107.1c / 107.3: "any amount of {R}": the units of that
            // color named in the payment, or all of them; other mana stays.
            let kind = crate::mana::ManaType::from_color(color);
            let pool = &s.player(player).mana_pool.units;
            // Rule 609.4b: mana spent as though it were that color too.
            let as_though = crate::engine::casting::spendable_as_though(
                s,
                player,
                crate::engine::casting::PaymentPurpose::Other,
            );
            let usable = |i: &usize| {
                pool.get(*i).is_some_and(|u| {
                    as_though[*i][kind.index()]
                        && u.restriction.as_ref().is_none_or(|r| r.other_costs)
                })
            };
            let mut units: Vec<usize> = match &payment.pool {
                Some(named) => named.clone(),
                None => (0..pool.len()).filter(usable).collect(),
            };
            units.sort_unstable();
            units.dedup();
            if payment
                .pool
                .as_ref()
                .is_some_and(|n| n.len() != units.len())
                || !units.iter().all(usable)
            {
                *s = before;
                return Err(InvalidAction::CannotPayCost {
                    reason: crate::i18n::msg!(
                        "errors-pay-only-color",
                        mana = format!("{{{}}}", color.symbol())
                    ),
                });
            }
            x_paid = Some(units.len() as u32);
            let pool = &mut s.player_mut(player).mana_pool.units;
            for i in units.into_iter().rev() {
                pool.remove(i);
            }
        } else if has_x {
            // Rule 106.6: only the mana that may be spent on it (an {X} is
            // generic mana); the rest stays.
            let usable = crate::engine::casting::usable_mana(s, player, purpose, &mana, true);
            let pool = &mut s.player_mut(player).mana_pool.units;
            let held = pool.len();
            let mut usable = usable.into_iter();
            pool.retain(|u| {
                let pays_generic = !u.restriction.as_ref().is_some_and(|r| r.not_generic);
                !(usable.next().unwrap_or(false) && pays_generic)
            });
            let spent = (held - pool.len()) as u32;
            x_paid = Some(spent / mana.x_count().max(1));
            if let Some(aside) = set_aside {
                if !pool.is_empty() {
                    let left = pool.len();
                    let chosen = payment.pool.as_ref().map_or(0, Vec::len);
                    *s = before;
                    return Err(InvalidAction::CannotPayCost {
                        reason: crate::i18n::msg!(
                            "errors-mana-wrong-amount",
                            chosen = chosen,
                            needed = chosen - left
                        ),
                    });
                }
                *pool = aside;
            }
        }
        // Rule 118.3: the permanent must still be there to be sacrificed
        // (not one sacrificed for mana while paying).
        if let Some(id) = to_sacrifice
            .iter()
            .find(|id| !s.object(**id).is_some_and(|o| o.is_on_battlefield()))
        {
            *s = before;
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-not-on-battlefield-to-sacrifice", object = id.0),
            });
        }
        for id in to_sacrifice {
            s.log(msg!("log-sacrificed-as-cost", card = s.name_arg(id)));
            sacrificed_by_cost.extend(zones::sacrifice(s, id));
        }
        // Rule 701.9a: the cards the cost discards (still in hand: not
        // discarded for mana while paying, 118.3).
        if to_discard
            .iter()
            .any(|id| !s.player(player).hand.contains(id))
        {
            *s = before;
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-name-cards-to-discard", count = discard),
            });
        }
        // Rules 118.3 / 119.4 / 701.67a: nor may the mana abilities have
        // taken the cards to exile, the life or the permanents to tap.
        let gone = exiled
            .iter()
            .chain(&exile)
            .chain(evidence.iter().flatten())
            .find(|id| s.object(**id).is_none());
        let tapped = benders.iter().find(|id| {
            use crate::engine::tap_to_pay::{Tappable, can_tap};
            !can_tap(s, player, **id, Tappable::ArtifactOrCreature)
        });
        let reason = if let Some(id) = gone {
            Some(crate::i18n::msg!(
                "errors-gone-for-mana",
                card = crate::error::object_name(&before, *id)
            ))
        } else if let Some(id) = tapped {
            Some(crate::i18n::msg!(
                "errors-cant-tap-to-pay",
                object = id.to_string()
            ))
        } else if life > 0 && s.player(player).life < life {
            Some(crate::i18n::msg!("errors-cant-pay-life", life = life))
        } else {
            None
        };
        if let Some(reason) = reason {
            *s = before;
            return Err(InvalidAction::CannotPayCost { reason });
        }
        for id in to_discard {
            discarded_by_cost.extend(zones::discard(s, player, id, None));
        }
        if life > 0 {
            s.log(msg!(
                "log-pays-life",
                player = s.player_arg(player),
                amount = life
            ));
            pay_life(s, player, life);
        }
        for id in benders {
            crate::engine::status::tap(s, id);
        }
        for id in exiled {
            s.log(msg!("log-exiled-as-cost", card = s.name_arg(id)));
            zones::move_object(s, id, Zone::Exile);
        }
        // Rule 118.12: "exile it and collect evidence N": both.
        for id in exile {
            s.log(msg!("log-exiled-as-cost", card = s.name_arg(id)));
            if let Some(new) = zones::move_object(s, id, Zone::Exile) {
                exiled_by_cost.push((id, new));
            }
        }
        if let Some(cards) = evidence {
            crate::mechanics::collect_evidence::pay(s, player, &cards, None);
        }
        // Rule 701.67c: paying a waterbend cost is waterbending.
        if waterbend {
            crate::mechanics::waterbend::waterbent(s, player);
        }
        true
    } else {
        false
    };
    let mut paused = s
        .paused_resolution
        .take()
        .ok_or(InvalidAction::NoDecisionPending)?;
    s.pending = None;
    if let Some(x) = x_paid {
        paused.ctx.x = x;
    }
    if paid {
        paused.ctx.mana_paid = mana_paid;
    }
    if !sacrificed_by_cost.is_empty() {
        for new in &sacrificed_by_cost {
            paused.ctx.record_sacrifice(s, player, *new);
        }
        paused.ctx.last_count = Some(sacrificed_by_cost.len() as i32);
        paused.ctx.last_moved = sacrificed_by_cost;
    }
    // Rules 118.12 / 608.2c / 400.7j: "pay ... and discard a card. If you
    // do, ... the discarded card's mana value": the cards the cost
    // discarded, as they are now, are what it last moved.
    if discard > 0 {
        paused.ctx.last_count = Some(discarded_by_cost.len() as i32);
        paused.ctx.last_moved = discarded_by_cost;
    }
    // Rule 400.7j: the effect finds the objects its cost moved to exile
    // ("return this card to the battlefield").
    for (old, new) in exiled_by_cost {
        if super::context::this_is(s, &paused.ctx, old) {
            paused.ctx.this_found = Some(new);
        }
        paused.ctx.follow(old, new);
    }
    if let Some(next) = if paid { then } else { otherwise } {
        paused.remaining.insert(0, *next);
    }
    // Rule 118.1: paying it is doing it; the payer is "that player".
    if paid && !perform.is_empty() {
        use crate::effect::Effect;
        paused.remaining.insert(
            0,
            Effect::Sequence(
                std::iter::once(Effect::BindPlayer(Some(player)))
                    .chain(perform)
                    .collect(),
            ),
        );
    }
    s.paused_resolution = Some(paused);
    Ok(())
}

/// The creature type of `among` this names.
fn one_type_of(among: &[String], name: &str) -> Result<String, InvalidAction> {
    among
        .iter()
        .find(|t| t.eq_ignore_ascii_case(name.trim()))
        .cloned()
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-not-one-of",
                name = name,
                options = crate::queries::describe::or_list(
                    &among
                        .iter()
                        .map(|t| crate::i18n::subtype(t))
                        .collect::<Vec<_>>()
                )
            ),
        })
}

/// The creature type of `among` this action names (`ChooseName`), for a
/// question asked where it's needed (`ask`).
pub(super) fn type_named_among(
    among: &[String],
    answer: &crate::action::GameAction,
) -> Result<String, InvalidAction> {
    match answer {
        crate::action::GameAction::ChooseName { name, .. } => one_type_of(among, name),
        _ => Err(InvalidAction::NoDecisionPending),
    }
}

/// Continues a paused resolution after a yes/no (or top/bottom) answer.
/// Rules 612.1 / 612.2a: a creature type named for a text change.
pub(crate) fn answer_name(
    s: &mut GameState,
    player: PlayerId,
    name: String,
) -> Result<(), InvalidAction> {
    // Rules 608.2d / 607.2d: "choose a creature type": the source's chosen
    // type from now on.
    if let Some(Decision::EffectChoice {
        choice: choice @ (EffectChoice::CreatureType | EffectChoice::CreatureTypeOtherThan { .. }),
        ..
    }) = s.pending.clone()
    {
        let Some(ty) = crate::subtypes::creature_type_named(&name) else {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-not-creature-type", name = name.as_str()),
            });
        };
        if let EffectChoice::CreatureTypeOtherThan { other_than } = &choice
            && other_than.iter().any(|t| t == ty)
        {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-creature-type-other-than",
                    kind = Arg::subtype(ty.to_string())
                ),
            });
        }
        let mut paused = s
            .paused_resolution
            .take()
            .ok_or(InvalidAction::NoDecisionPending)?;
        s.pending = None;
        s.log(msg!(
            "log-chooses",
            player = s.player_arg(player),
            choice = Arg::subtype(ty.to_string())
        ));
        paused.ctx.chosen_creature_type = Some(ty.to_string());
        paused.ctx.types_chosen.push(ty.to_string());
        remember_chosen_type(s, paused.ctx.source, ty);
        s.paused_resolution = Some(paused);
        return Ok(());
    }
    // Rules 608.2d / 607.2d: "[secretly] choose Human, Merfolk, or Goblin":
    // one of those, the source's chosen type from now on; a secret choice
    // is seen only by its chooser until it's revealed.
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::CreatureTypeAmong { among, secretly },
        ..
    }) = s.pending.clone()
    {
        let ty = &one_type_of(&among, &name)?;
        let mut paused = s
            .paused_resolution
            .take()
            .ok_or(InvalidAction::NoDecisionPending)?;
        s.pending = None;
        s.log(if secretly {
            msg!(
                "log-secretly-chooses-creature-type",
                player = s.player_arg(player)
            )
        } else {
            msg!(
                "log-chooses",
                player = s.player_arg(player),
                choice = Arg::subtype(ty.to_string())
            )
        });
        paused.ctx.chosen_creature_type = Some(ty.clone());
        if let Some(obj) = super::source_to_note_on(s, paused.ctx.source) {
            obj.chosen_creature_type = Some(ty.clone());
            obj.chosen_secretly_by = secretly.then_some(player);
        }
        s.paused_resolution = Some(paused);
        return Ok(());
    }
    // Rules 608.2d / 305.6: "the basic land type of your choice": the
    // source's chosen type from now on.
    if let Some(Decision::EffectChoice {
        choice:
            choice @ (EffectChoice::BasicLandType
            | EffectChoice::LandType
            | EffectChoice::PlaneswalkerType
            | EffectChoice::NonbasicLandType
            | EffectChoice::SecondBasicLandType),
        ..
    }) = s.pending.clone()
    {
        let basic = |t: &str| crate::subtypes::basic_land_mana(t).is_some();
        let named = match choice {
            EffectChoice::PlaneswalkerType => crate::subtypes::planeswalker_type_named(&name),
            EffectChoice::LandType => crate::subtypes::land_type_named(&name),
            EffectChoice::NonbasicLandType => {
                crate::subtypes::land_type_named(&name).filter(|t| !basic(t))
            }
            _ => crate::subtypes::land_type_named(&name).filter(|t| basic(t)),
        };
        let Some(ty) = named else {
            let name = name.as_str();
            return Err(InvalidAction::InvalidChoice {
                reason: match choice {
                    EffectChoice::PlaneswalkerType => {
                        crate::i18n::msg!("errors-not-planeswalker-type", name = name)
                    }
                    EffectChoice::LandType => {
                        crate::i18n::msg!("errors-not-land-type", name = name)
                    }
                    EffectChoice::NonbasicLandType => {
                        crate::i18n::msg!("errors-not-nonbasic-land-type", name = name)
                    }
                    _ => crate::i18n::msg!("errors-not-basic-land-type-name", name = name),
                },
            });
        };
        let mut paused = s
            .paused_resolution
            .take()
            .ok_or(InvalidAction::NoDecisionPending)?;
        s.pending = None;
        s.log(msg!(
            "log-chooses",
            player = s.player_arg(player),
            choice = Arg::subtype(ty.to_string())
        ));
        if choice == EffectChoice::SecondBasicLandType {
            if let Some(obj) = super::source_to_note_on(s, paused.ctx.source) {
                obj.second_chosen_type = Some(ty.to_string());
            }
        } else {
            paused.ctx.chosen_creature_type = Some(ty.to_string());
            remember_chosen_type(s, paused.ctx.source, ty);
        }
        s.paused_resolution = Some(paused);
        return Ok(());
    }
    // Rules 608.2d / 607.2d: "choose a card name": the source's chosen name.
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::CardName { kind },
        ..
    }) = s.pending.clone()
    {
        let chosen = zones::chosen_card_name(s, &kind, &name)?;
        let mut paused = s
            .paused_resolution
            .take()
            .ok_or(InvalidAction::NoDecisionPending)?;
        s.pending = None;
        s.log(msg!(
            "log-chooses",
            player = s.player_arg(player),
            choice = Arg::name(chosen.clone())
        ));
        paused.ctx.chosen_name = Some(chosen.clone());
        paused.ctx.chosen_names.push((player, chosen.clone()));
        if let Some(obj) = super::source_to_note_on(s, paused.ctx.source) {
            obj.choose_name(chosen);
        }
        s.paused_resolution = Some(paused);
        return Ok(());
    }
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::ChangeCreatureType {
                affected,
                from,
                not_to,
                to,
            },
        ..
    }) = s.pending.clone()
    else {
        return Err(InvalidAction::DecisionPending {
            decision: Box::new(s.pending.clone().ok_or(InvalidAction::NoDecisionPending)?),
        });
    };
    let Some(ty) = crate::subtypes::creature_type_named(&name) else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-not-creature-type", name = name.as_str()),
        });
    };
    let ty = ty.to_string();
    let (from, ty) = match (from, to) {
        (Some(from), _) if not_to.contains(&ty) || ty == from => {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-new-type-cant-be",
                    kind = crate::i18n::subtype(&ty)
                ),
            });
        }
        (Some(from), _) => (from, ty),
        // "... with Vampire": the effect says the new type.
        (None, Some(to)) => (ty, to),
        (None, None) => {
            s.pending = Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::ChangeCreatureType {
                    affected,
                    from: Some(ty),
                    not_to,
                    to: None,
                },
            });
            return Ok(());
        }
    };
    let paused = s
        .paused_resolution
        .take()
        .ok_or(InvalidAction::NoDecisionPending)?;
    s.pending = None;
    s.log(msg!(
        "log-text-changed",
        from = Arg::subtype(from.to_string()),
        to = Arg::subtype(ty.to_string())
    ));
    super::effects::add_continuous_with(
        s,
        crate::state::ContinuousEffectKind::ChangeText {
            from: crate::effect::TextWord::CreatureType(from),
            to: crate::effect::TextWord::CreatureType(ty),
        },
        affected,
        crate::state::Duration::Permanent,
    );
    s.paused_resolution = Some(paused);
    Ok(())
}

pub(crate) fn answer_option(
    s: &mut GameState,
    _player: PlayerId,
    option: usize,
) -> Result<(), InvalidAction> {
    let Some(Decision::EffectChoice { choice, .. }) = s.pending.clone() else {
        return Err(InvalidAction::NoDecisionPending);
    };
    if !matches!(
        choice,
        EffectChoice::Optional { .. }
            | EffectChoice::ApplyReplacement { .. }
            | EffectChoice::AssignItsDamageYourself { .. }
            | EffectChoice::ChoiceOf { .. }
            | EffectChoice::ChooseCost { .. }
            | EffectChoice::Color
            | EffectChoice::CardType
            | EffectChoice::PermanentType
            | EffectChoice::CardTypeAmong { .. }
            | EffectChoice::FriendOrFoe { .. }
            | EffectChoice::Colors
            | EffectChoice::Number { .. }
            | EffectChoice::NumberAmong { .. }
            | EffectChoice::Vote { .. }
            | EffectChoice::BidLife { .. }
            | EffectChoice::ActivateManaAbilities { .. }
            | EffectChoice::HybridMana { .. }
            | EffectChoice::TopOrBottom { .. }
            | EffectChoice::MutateOver { .. }
            | EffectChoice::ChoosePile { .. }
            | EffectChoice::FromOutsideGame { .. }
            | EffectChoice::RevealFromOutsideGame { .. }
            | EffectChoice::ChooseRevealedFromOutsideGame { .. }
            | EffectChoice::SearchWithOutsideGame { .. }
            | EffectChoice::ChooseFoundCards { .. }
            | EffectChoice::RemoveCounters { .. }
            | EffectChoice::CounterKind { .. }
            | EffectChoice::AttackTarget { .. }
            | EffectChoice::Fight { .. }
            | EffectChoice::DamageRecipient { .. }
            | EffectChoice::ChangeText { .. }
            | EffectChoice::CastCopy { .. }
            | EffectChoice::CastIfAble { .. }
            | EffectChoice::CastOneOfCopies { .. }
            | EffectChoice::CastAnyOf { .. }
            | EffectChoice::ChooseDungeon { .. }
            | EffectChoice::ChooseRoom { .. }
    ) {
        return Err(InvalidAction::DecisionPending {
            decision: Box::new(s.pending.clone().unwrap()),
        });
    }
    let options = match &choice {
        EffectChoice::AttackTarget { options, .. } => options.len(),
        EffectChoice::DamageRecipient { planeswalkers, .. } => planeswalkers.len() + 1,
        EffectChoice::ChangeText { options, .. } => options.len(),
        EffectChoice::HybridMana { options, .. } => options.len(),
        EffectChoice::ChoiceOf { options } => options.len(),
        // Rule 118.12a: one of the costs, or none (the last).
        EffectChoice::ChooseCost { options, .. } => options.len() + 1,
        EffectChoice::Color => crate::mana::Color::ALL.len(),
        EffectChoice::CardType => crate::card::CardType::ALL.len(),
        EffectChoice::PermanentType => crate::card::CardType::PERMANENT_TYPES.len(),
        EffectChoice::CardTypeAmong { among } => among.len(),
        EffectChoice::FriendOrFoe { .. } => 2,
        // A nonzero bitmask over the five colors.
        EffectChoice::Colors => 1 << crate::mana::Color::ALL.len(),
        // Rule 107.1: with no maximum, any number.
        EffectChoice::Number { max, .. } => {
            max.unwrap_or(crate::state::LARGEST_NUMBER) as usize + 1
        }
        EffectChoice::NumberAmong { among, .. } => among.len(),
        EffectChoice::BidLife { .. } => crate::state::LARGEST_NUMBER as usize + 1,
        // Casting is answered with `CastSpell`; option 0 declines.
        EffectChoice::CastCopy { .. }
        | EffectChoice::CastIfAble { .. }
        | EffectChoice::CastOneOfCopies { .. }
        | EffectChoice::CastAnyOf { .. }
        // Answered with `ActivateAbility`; option 0 stops.
        | EffectChoice::ActivateManaAbilities { .. } => 1,
        // Rule 400.11b: any one of the candidates or objects, or none (the
        // last).
        EffectChoice::FromOutsideGame {
            candidates,
            objects,
            ..
        } => candidates.len() + objects.len() + 1,
        // Declining is possible only before the first card is revealed.
        EffectChoice::RevealFromOutsideGame {
            candidates,
            revealed,
            ..
        } => candidates.len() + usize::from(revealed.is_empty()),
        EffectChoice::ChooseRevealedFromOutsideGame { revealed, .. } => revealed.len(),
        // Finding none is possible only before the first card is found.
        EffectChoice::SearchWithOutsideGame {
            library,
            outside,
            graveyard,
            found,
            ..
        } => library.len() + outside.len() + graveyard.len() + usize::from(found.is_empty()),
        EffectChoice::ChooseFoundCards { found, .. } => found.len(),
        EffectChoice::RemoveCounters { options, .. } => options.len(),
        EffectChoice::Vote { options, .. } => options.len(),
        EffectChoice::CounterKind {
            options, optional, ..
        } => options.len() + usize::from(*optional),
        EffectChoice::ChooseDungeon { options, .. } => options.len(),
        EffectChoice::ChooseRoom { rooms, .. } => rooms.len(),
        // Rule 700.3: one of the piles.
        EffectChoice::ChoosePile { piles, .. } => piles.len(),
        _ => 2,
    };
    if option >= options {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-answer-below", options = options),
        });
    }
    // Rule 105.3: at least one color; a number no lower than the least.
    match &choice {
        EffectChoice::Colors if option == 0 => {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-choose-a-color"),
            });
        }
        EffectChoice::Number { min, .. } if option < *min as usize => {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-number-at-least", min = *min),
            });
        }
        // Rule 609.3: they do as much as they can.
        EffectChoice::ActivateManaAbilities {
            may_stop: false, ..
        } => {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-must-activate-mana"),
            });
        }
        // 0 lets the high bid stand; a bid tops it.
        EffectChoice::BidLife { high, .. } if option != 0 && option <= *high as usize => {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-bid-more", high = *high),
            });
        }
        _ => {}
    }
    let mut paused = s
        .paused_resolution
        .take()
        .ok_or(InvalidAction::NoDecisionPending)?;
    s.pending = None;
    match choice {
        EffectChoice::CastIfAble { card, or, .. } => {
            if or.is_empty() {
                s.log(msg!("log-not-cast", card = s.name_arg(card)));
            }
            s.end_offer(&[card]);
            s.end_offer(&or);
            // Rule 707.12: a copy of a card that isn't cast ceases to exist.
            if s.object(card).is_some_and(|o| o.is_copy) {
                zones::remove_object(s, card);
            }
        }
        EffectChoice::ActivateManaAbilities { .. } => {}
        EffectChoice::Optional { effect, .. } => {
            if option == 1 {
                paused.remaining.insert(0, *effect);
            }
        }
        // Rules 608.2d / 105.3: one or more colors.
        EffectChoice::Colors => {
            let colors: Vec<crate::mana::Color> = crate::mana::Color::ALL
                .iter()
                .enumerate()
                .filter(|(i, _)| option & (1 << i) != 0)
                .map(|(_, c)| *c)
                .collect();
            s.log(msg!(
                "log-chooses",
                player = s.player_arg(_player),
                choice = crate::engine::log::and_list(
                    colors
                        .iter()
                        .map(|c| crate::engine::log::color(*c).into())
                        .collect()
                )
            ));
            paused.ctx.chosen_colors = colors;
        }
        // Rule 701.38a.
        EffectChoice::Vote {
            voter,
            on,
            options,
            secretly,
        } => crate::mechanics::vote::record(
            s,
            &mut paused.ctx,
            &on,
            voter,
            _player,
            options[option].clone(),
            secretly,
        ),
        // Rules 608.2d / 101.4: known to the player who chose it until every
        // player has chosen.
        EffectChoice::Number { secretly: true, .. } => {
            super::effects::secretly_chosen(s, &mut paused.ctx, _player, option as u32);
        }
        EffectChoice::NumberAmong { among, guess } => {
            let number = among[option];
            if guess {
                super::effects::guessed(s, &mut paused.ctx, _player, number);
            } else {
                super::effects::secretly_chosen(s, &mut paused.ctx, _player, number);
            }
        }
        // Rules 608.2d / 101.4: a new high bid, or this player lets the high
        // bid stand; it stands once every other bidder has in a row.
        EffectChoice::BidLife {
            bidders,
            mut high,
            mut high_bidder,
            then,
        } => {
            if option > 0 {
                high = option as u32;
                high_bidder = _player;
                s.log(msg!(
                    "log-bids-life",
                    player = s.player_arg(_player),
                    life = high
                ));
            } else {
                s.log(msg!(
                    "log-lets-bid-stand",
                    player = s.player_arg(_player),
                    life = high
                ));
            }
            let at = bidders.iter().position(|p| *p == _player).unwrap_or(0);
            let next = bidders[(at + 1) % bidders.len()];
            if next != high_bidder {
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player: next,
                    choice: EffectChoice::BidLife {
                        bidders,
                        high,
                        high_bidder,
                        then,
                    },
                });
                return Ok(());
            }
            let follow =
                super::effects::bidding_over(paused.ctx.that_player, high_bidder, high, &then);
            paused.remaining.splice(0..0, follow);
        }
        // Rules 608.2d / 607.2d: the source's last chosen number.
        EffectChoice::Number { .. } => {
            s.log(msg!(
                "log-chooses",
                player = s.player_arg(_player),
                choice = option
            ));
            paused.ctx.chosen_number = Some(option as u32);
            if let Some(obj) = super::source_to_note_on(s, paused.ctx.source) {
                obj.chosen_number = Some(option as u32);
            }
        }
        // Rules 608.2d / 607.2d: the source's chosen card type from now on.
        EffectChoice::CardType
        | EffectChoice::PermanentType
        | EffectChoice::CardTypeAmong { .. } => {
            let t = match &choice {
                EffectChoice::PermanentType => crate::card::CardType::PERMANENT_TYPES[option],
                EffectChoice::CardTypeAmong { among } => among[option],
                _ => crate::card::CardType::ALL[option],
            };
            s.log(msg!(
                "log-chooses",
                player = s.player_arg(_player),
                choice = crate::queries::describe::card_type_name(t, 1)
            ));
            if let Some(obj) = super::source_to_note_on(s, paused.ctx.source) {
                obj.chosen_card_type = Some(t);
            }
        }
        // Rule 608.2d: friend or foe, for the rest of this resolution.
        EffectChoice::FriendOrFoe { of } => {
            s.log(if option == 0 {
                paused.ctx.friends.push(of);
                msg!(
                    "log-chooses-friend",
                    player = s.player_arg(_player),
                    chosen = s.player_arg(of)
                )
            } else {
                paused.ctx.foes.push(of);
                msg!(
                    "log-chooses-foe",
                    player = s.player_arg(_player),
                    chosen = s.player_arg(of)
                )
            });
        }
        // Rules 608.2d / 607.2d: the source's chosen color from now on.
        EffectChoice::Color => {
            let color = crate::mana::Color::ALL[option];
            s.log(msg!(
                "log-chooses",
                player = s.player_arg(_player),
                choice = crate::engine::log::color(color)
            ));
            paused.ctx.chosen_color = Some(color);
            if let Some(obj) = super::source_to_note_on(s, paused.ctx.source) {
                obj.chosen_color = Some(color);
            }
        }
        // Rules 118.12 / 118.12a: the chosen cost is paid (what it needs
        // besides is asked next), or none is and `otherwise` happens.
        EffectChoice::ChooseCost {
            mut options,
            then,
            otherwise,
        } => {
            use crate::effect::{Effect, PlayerRef, ResolutionCost};
            let payer = PlayerRef::Specific(_player);
            let next = if option == options.len() {
                s.log(msg!("log-doesnt-pay", player = s.player_arg(_player)));
                otherwise.map(|e| *e)
            } else {
                let paying = match options.swap_remove(option) {
                    // Rule 122.1f: they get the counters.
                    ResolutionCost::Poison { count } => {
                        Effect::poison_counters(payer, count as i32)
                    }
                    // Rule 107.14: they remove that many energy counters
                    // (the amount was fixed and checked as it was offered).
                    ResolutionCost::Energy { amount } => Effect::pay_energy(payer, amount),
                    // Rules 118.12 / 119.4: choosing to pay that much life
                    // is paying it, when the player can (otherwise the
                    // payment is asked for, and refused, as usual).
                    ResolutionCost::Life {
                        amount: crate::effect::Amount::Fixed(n),
                    } if n <= s.player(_player).life
                        && !crate::engine::costs::cant_pay_life(
                            s,
                            _player,
                            crate::engine::costs::CostFor::Other,
                        ) =>
                    {
                        crate::engine::damage::pay_life(s, _player, n);
                        Effect::Sequence(vec![])
                    }
                    // Rule 118.1: paying it is doing it; the payer is "that
                    // player" ("unless its controller discards their hand").
                    ResolutionCost::Perform { effect, .. } => {
                        Effect::Sequence(vec![Effect::BindPlayer(Some(_player)), *effect])
                    }
                    // Rule 701.9b: at random.
                    ResolutionCost::DiscardAtRandom { count } => Effect::DiscardAtRandom {
                        player: payer,
                        count: crate::effect::Amount::Fixed(count as i32),
                    },
                    cost => {
                        return {
                            paused.remaining.insert(
                                0,
                                Effect::PayOrElse {
                                    payer,
                                    cost,
                                    then,
                                    otherwise,
                                },
                            );
                            s.paused_resolution = Some(paused);
                            Ok(())
                        };
                    }
                };
                // Rule 118.1: the player paying it does what it says (puts the
                // counters, 122.6).
                let paid = [
                    Effect::BindPerformer(Some(_player)),
                    paying,
                    Effect::BindPerformer(paused.ctx.performer),
                ];
                Some(Effect::Sequence(
                    paid.into_iter().chain(then.map(|e| *e)).collect(),
                ))
            };
            if let Some(next) = next {
                paused.remaining.insert(0, next);
            }
        }
        // Rule 608.2d: the chosen effect happens.
        EffectChoice::ChoiceOf { mut options } => {
            paused.remaining.insert(0, options.swap_remove(option));
        }
        // Rule 106.8: the chosen half, then whatever symbols remain.
        EffectChoice::HybridMana { mut then, .. } => {
            paused.remaining.insert(0, then.swap_remove(option));
        }
        // Rule 707.12: copies not cast cease to exist; no more are cast.
        EffectChoice::CastOneOfCopies { copies, .. } => {
            for copy in copies {
                s.play_permissions.retain(|p| p.card != copy);
                zones::remove_object(s, copy);
            }
            paused.ctx.last_chosen.clear();
        }
        // Rule 608.2g: no more of them are cast.
        EffectChoice::CastAnyOf { cards, .. } => {
            s.end_offer(&cards);
            paused.ctx.last_chosen.clear();
        }
        // Rule 707.12: a copy of a card that isn't cast ceases to exist.
        EffectChoice::CastCopy { copy, .. } => {
            s.log(msg!("log-copy-not-cast", card = s.name_arg(copy)));
            s.play_permissions.retain(|p| p.card != copy);
            zones::remove_object(s, copy);
        }
        EffectChoice::AttackTarget {
            mut creatures,
            options,
            of,
        } => {
            // Rule 508.4: the controller chose what this creature attacks, or
            // 508.7: the player reselecting did. Attacking creatures all
            // have one controller, so the same player chooses for the rest.
            super::effects::set_attacking(s, creatures.remove(0), options[option]);
            // All of them are the active player's (506.2), so the same player
            // goes on choosing: their controller, or the one reselecting
            // (508.7).
            if let Some((_, choice)) = super::effects::attack_into_combat(s, creatures, of) {
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player: _player,
                    choice,
                });
                return Ok(());
            }
        }
        // Rules 608.2d / 120.1: the damage, to the chosen recipient.
        EffectChoice::DamageRecipient {
            player,
            planeswalkers,
            from,
            amount,
        } => {
            let to = match option {
                0 => crate::effect::DamageTo::Players(crate::effect::PlayerRef::Specific(player)),
                i => crate::effect::DamageTo::Each(crate::target::ObjectFilter::permanent().with(
                    crate::target::Predicate::ObjectIn(vec![planeswalkers[i - 1]]),
                )),
            };
            paused
                .remaining
                .insert(0, crate::effect::Effect::DealDamage { from, to, amount });
        }
        EffectChoice::ChangeText {
            affected,
            options,
            until_end_of_turn,
        } => {
            // Rules 612.1 / 611.2a: the chosen words, indefinitely or until
            // end of turn.
            let (from, to) = options[option].clone();
            s.log(msg!(
                "log-text-changed",
                from = crate::engine::log::text_word(&from),
                to = crate::engine::log::text_word(&to)
            ));
            super::effects::add_continuous_with(
                s,
                crate::state::ContinuousEffectKind::ChangeText { from, to },
                affected,
                if until_end_of_turn {
                    crate::state::Duration::UntilEndOfTurn
                } else {
                    crate::state::Duration::Permanent
                },
            );
        }
        // Rule 701.30c: the card revealed clashing is on top already; the
        // bottom moves it. Nothing the instructions refer to changes.
        EffectChoice::TopOrBottom {
            card, clash: true, ..
        } => {
            if option == 1 && s.object(card).is_some() {
                s.log(msg!(
                    "log-clash-bottom",
                    player = s.player_arg(_player),
                    card = s.name_arg(card)
                ));
                zones::move_to_library_bottom(s, card);
            }
        }
        EffectChoice::TopOrBottom { card, from_top, .. } => {
            if let Some(owner) = s.object(card).map(|o| o.owner) {
                // Rule 405.1: a spell put into its owner's library leaves
                // the stack, its entry with it.
                super::take_spell_off_stack(s, card);
                // Rule 400.7j: "that card" is the object it became.
                let moved = if option == 0 {
                    match from_top {
                        // Rule 401.7: Nth from the top (the bottom of a
                        // library with fewer cards).
                        Some(n) if n > 1 => zones::move_to_library_nth_from_top(s, card, n),
                        _ => zones::move_object(s, card, Zone::Library(owner)),
                    }
                } else {
                    zones::move_to_library_bottom(s, card)
                };
                paused.ctx.last_count = Some(i32::from(moved.is_some()));
                paused.ctx.last_moved = moved.into_iter().collect();
            }
        }
        EffectChoice::ChoosePile {
            piles,
            chosen,
            other,
            add_to_chosen,
        } => {
            s.log(msg!("log-chooses-pile", player = s.player_arg(_player)));
            if let Some(order) =
                put_piles(s, &mut paused, piles, option, chosen, other, add_to_chosen)
            {
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player: order.0,
                    choice: order.1,
                });
                return Ok(());
            }
        }
        EffectChoice::FromOutsideGame {
            candidates,
            player,
            to,
            objects,
            remaining,
            wanted,
        } => {
            // Rule 406.3: a card chosen in exile moves there from exile.
            if let Some(&id) = option
                .checked_sub(candidates.len())
                .and_then(|i| objects.get(i))
                && let Some(owner) = s.object(id).map(|o| o.owner)
            {
                if to == crate::effect::CardDestination::TopOfLibrary {
                    if let Some(new) =
                        crate::engine::zones::move_object(s, id, Zone::Library(owner))
                    {
                        let library = &mut s.player_mut(owner).library;
                        library.retain(|c| *c != new);
                        library.insert(0, new);
                    }
                } else {
                    crate::engine::zones::move_object(s, id, Zone::Hand(owner));
                }
            }
            // Rule 400.11b: the chosen card comes into the game, into its
            // owner's hand or on top of their library, as a new object;
            // declining (the last option) brings nothing.
            if let Some(&index) = candidates.get(option) {
                let card = s.player_mut(player).sideboard.remove(index);
                let name = Arg::name(card.name.clone());
                if to == crate::effect::CardDestination::TopOfLibrary {
                    s.log(msg!(
                        "log-puts-on-top-from-outside",
                        player = s.player_arg(player),
                        card = name
                    ));
                    let id = s.new_object(card, player, Zone::Library(player));
                    s.player_mut(player).library.insert(0, id);
                } else {
                    s.log(msg!(
                        "log-puts-into-hand-from-outside",
                        player = s.player_arg(player),
                        card = name
                    ));
                    let id = s.new_object(card, player, Zone::Hand(player));
                    s.player_mut(player).hand.push(id);
                }
            }
            // Rule 400.11b: "up to N cards": the next one, while any is
            // left to choose and the player didn't stop.
            if remaining > 1 && option < candidates.len() + objects.len() {
                // The sideboard shrank: later indexes move down by one.
                let taken = candidates.get(option).copied();
                let taken_object = option.checked_sub(candidates.len());
                let candidates: Vec<usize> = candidates
                    .iter()
                    .filter(|c| Some(**c) != taken)
                    .map(|c| match taken {
                        Some(t) if *c > t => c - 1,
                        _ => *c,
                    })
                    .collect();
                let objects: Vec<ObjectId> = objects
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| Some(*i) != taken_object)
                    .map(|(_, id)| *id)
                    .collect();
                if !candidates.is_empty() || !objects.is_empty() {
                    s.paused_resolution = Some(paused);
                    s.pending = Some(Decision::EffectChoice {
                        player,
                        choice: EffectChoice::FromOutsideGame {
                            player,
                            candidates,
                            to,
                            objects,
                            remaining: remaining - 1,
                            wanted,
                        },
                    });
                    return Ok(());
                }
            }
        }
        EffectChoice::RevealFromOutsideGame {
            player,
            candidates,
            mut revealed,
            count,
            chooser,
        } => {
            // Rule 400.11b: declining reveals nothing (and brings nothing).
            if let Some(&index) = candidates.get(option) {
                revealed.push(index);
                s.log(msg!(
                    "log-reveals-from-outside",
                    player = s.player_arg(player),
                    card = Arg::name(s.player(player).sideboard[index].name.clone())
                ));
                let pending = if revealed.len() < count {
                    // The next card must have a name different from each
                    // revealed one.
                    let candidates = reveal_candidates(&s.player(player).sideboard, &revealed);
                    EffectChoice::RevealFromOutsideGame {
                        player,
                        candidates,
                        revealed,
                        count,
                        chooser,
                    }
                } else {
                    EffectChoice::ChooseRevealedFromOutsideGame { player, revealed }
                };
                let decider = match pending {
                    EffectChoice::RevealFromOutsideGame { .. } => player,
                    _ => chooser,
                };
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player: decider,
                    choice: pending,
                });
                return Ok(());
            }
        }
        EffectChoice::ChooseRevealedFromOutsideGame { player, revealed } => {
            // Rule 400.11b: the chosen card comes into the game, into its
            // owner's hand, as a new object.
            let index = revealed[option];
            let card = s.player_mut(player).sideboard.remove(index);
            s.log(msg!(
                "log-puts-into-hand-from-outside",
                player = s.player_arg(player),
                card = Arg::name(card.name.clone())
            ));
            let id = s.new_object(card, player, Zone::Hand(player));
            s.player_mut(player).hand.push(id);
        }
        EffectChoice::SearchWithOutsideGame {
            player,
            mut library,
            mut outside,
            mut graveyard,
            shuffle,
            mut found,
            count,
            different_names,
            chooser,
            to_hand,
            wanted,
        } => {
            // Rule 701.23b: finding nothing; a searched library is still
            // shuffled.
            if option == library.len() + outside.len() + graveyard.len() {
                s.searching = None;
                if shuffle {
                    shuffle_library(s, player);
                }
            } else {
                let card = if option < library.len() {
                    FoundCard::Library(library.remove(option))
                } else if option < library.len() + outside.len() {
                    FoundCard::Outside(outside.remove(option - library.len()))
                } else {
                    FoundCard::Graveyard(graveyard.remove(option - library.len() - outside.len()))
                };
                let name = found_card(s, player, card);
                s.log(match card {
                    FoundCard::Outside(_) => msg!(
                        "log-reveals-from-outside",
                        player = s.player_arg(player),
                        card = Arg::name(name.name.clone())
                    ),
                    FoundCard::Graveyard(_) => msg!(
                        "log-reveals-from-graveyard",
                        player = s.player_arg(player),
                        card = Arg::name(name.name.clone())
                    ),
                    FoundCard::Library(_) => msg!(
                        "log-reveals",
                        player = s.player_arg(player),
                        card = Arg::name(name.name.clone())
                    ),
                });
                found.push(card);
                // Rule 201.2c: the rest must have other names.
                if different_names {
                    let other_name = |id: &ObjectId| {
                        s.object(*id)
                            .is_some_and(|o| !o.card.shares_name_with(&name))
                    };
                    library.retain(other_name);
                    graveyard.retain(other_name);
                    let board = &s.player(player).sideboard;
                    outside.retain(|i| !board[*i].shares_name_with(&name));
                }
                // Rules 701.23a / 614.1a: the search is over; "they exile each
                // card they find" (their controller can't look outside the
                // game, 724.4).
                if found.len() >= count
                    && let Some(searcher) = s.searching.take()
                {
                    let objects: Vec<ObjectId> = found
                        .iter()
                        .filter_map(|card| match card {
                            FoundCard::Library(id) | FoundCard::Graveyard(id) => Some(*id),
                            FoundCard::Outside(_) => None,
                        })
                        .collect();
                    if super::effects::exile_found_cards(s, searcher, &objects) {
                        if shuffle {
                            shuffle_library(s, player);
                        }
                        s.paused_resolution = Some(paused);
                        return Ok(());
                    }
                }
                let (decider, pending) = if found.len() < count {
                    (
                        player,
                        EffectChoice::SearchWithOutsideGame {
                            player,
                            library,
                            outside,
                            graveyard,
                            shuffle,
                            found,
                            count,
                            different_names,
                            chooser,
                            to_hand,
                            wanted,
                        },
                    )
                } else if to_hand < found.len() && to_hand > 0 {
                    (
                        chooser,
                        EffectChoice::ChooseFoundCards {
                            player,
                            found,
                            picked: vec![],
                            count: to_hand,
                            shuffle,
                        },
                    )
                } else {
                    let (picked, rest) = if to_hand == 0 {
                        (vec![], found)
                    } else {
                        (found, vec![])
                    };
                    put_found(s, player, &picked, &rest, shuffle);
                    s.paused_resolution = Some(paused);
                    return Ok(());
                };
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player: decider,
                    choice: pending,
                });
                return Ok(());
            }
        }
        EffectChoice::ChooseFoundCards {
            player,
            mut found,
            mut picked,
            count,
            shuffle,
        } => {
            picked.push(found.remove(option));
            if picked.len() < count {
                s.paused_resolution = Some(paused);
                s.pending = Some(Decision::EffectChoice {
                    player: _player,
                    choice: EffectChoice::ChooseFoundCards {
                        player,
                        found,
                        picked,
                        count,
                        shuffle,
                    },
                });
                return Ok(());
            }
            put_found(s, player, &picked, &found, shuffle);
        }
        // Rule 122.5.
        EffectChoice::RemoveCounters {
            from: Target::Object(from),
            options,
            onto: Some(onto),
        } => {
            let by = paused.ctx.controller;
            let moved = super::effects::move_chosen_counters(s, from, onto, &options[option], by);
            paused.ctx.last_count = Some(moved as i32);
        }
        EffectChoice::RemoveCounters { from, options, .. } => {
            let mut removed = 0;
            for (kind, n) in &options[option] {
                removed += super::effects::remove_counters_from(
                    s,
                    from,
                    kind,
                    *n,
                    Some(paused.ctx.controller),
                );
            }
            paused.ctx.last_count = Some(removed as i32);
        }
        // Rules 309.2a / 701.49a.
        EffectChoice::ChooseDungeon { player, options } => {
            crate::mechanics::dungeon::bring_in(s, player, &options[option]);
        }
        // Rules 309.5a / 701.49b.
        EffectChoice::ChooseRoom { dungeon, rooms } => {
            crate::mechanics::dungeon::enter_room(s, dungeon, rooms[option]);
        }
        // Rule 608.2d: none of them.
        EffectChoice::CounterKind { options, .. } if option == options.len() => {}
        // Rule 122.6: another counter of the chosen kind.
        // Rule 122.5: counters of the chosen kind move.
        EffectChoice::CounterKind {
            options,
            moving: Some(moving),
            ..
        } => {
            let mut moving = *moving;
            set_counter_kind(&mut moving, &options[option]);
            paused.remaining.insert(0, moving);
        }
        EffectChoice::CounterKind {
            object,
            options,
            moving: None,
            ..
        } => {
            if s.object(object).is_some_and(|o| o.is_on_battlefield()) {
                crate::engine::resolve::put_counters(
                    s,
                    object,
                    &options[option],
                    1,
                    paused.ctx.controller,
                );
            }
        }
        _ => unreachable!(),
    }
    s.paused_resolution = Some(paused);
    Ok(())
}

/// Rules 122.5 / 608.2d: the effect run with the counter kind chosen
/// (`EffectChoice::CounterKind::moving`): its counter instructions take
/// that kind.
fn set_counter_kind(effect: &mut crate::effect::Effect, kind: &crate::object::CounterKind) {
    use crate::effect::Effect;
    match effect {
        Effect::MoveCounters { counter, .. } => *counter = Some(kind.clone()),
        Effect::PutCounters { counter, .. }
        | Effect::RemoveCounters { counter, .. }
        | Effect::CounterWhereLacking { counter, .. } => *counter = kind.clone(),
        Effect::ChoiceOf(effects) | Effect::Sequence(effects) => {
            effects.iter_mut().for_each(|e| set_counter_kind(e, kind))
        }
        _ => {}
    }
}

/// Continues a paused resolution after a player chose a new target for a
/// spell or ability on the stack (rule 115.7).
pub(crate) fn answer_targets(
    s: &mut GameState,
    _player: PlayerId,
    mut targets: Vec<Target>,
) -> Result<(), InvalidAction> {
    let Some(Decision::EffectChoice { choice, .. }) = s.pending.clone() else {
        return Err(InvalidAction::NoDecisionPending);
    };
    if let EffectChoice::Proliferate { objects, players } = choice {
        return answer_proliferate(s, targets, &objects, &players);
    }
    let EffectChoice::NewTargets {
        entry,
        specs,
        must_change,
        copy,
        ..
    } = choice
    else {
        return Err(InvalidAction::DecisionPending {
            decision: Box::new(s.pending.clone().unwrap()),
        });
    };
    let Some(stack_entry) = s.stack.get(entry).cloned() else {
        return Err(InvalidAction::NoDecisionPending);
    };
    // Rules 601.2c / 115.7 / 707.10: how many targets it has was settled as
    // it was cast: each is changed or stays, and where one was left out
    // (`Target::Unchosen`, or nothing at the end) none is added.
    let old = &stack_entry.targets;
    let at = |targets: &[Target], i: usize| targets.get(i).copied().unwrap_or(Target::Unchosen);
    for i in 0..targets.len().max(old.len()) {
        match (at(old, i), at(&targets, i)) {
            (Target::Unchosen, Target::Unchosen) => {}
            (Target::Unchosen, target) => {
                return Err(InvalidAction::IllegalTarget { index: i, target });
            }
            (_, Target::Unchosen) => {
                let count =
                    |targets: &[Target]| targets.iter().filter(|t| **t != Target::Unchosen).count();
                return Err(InvalidAction::WrongTargetCount {
                    expected: count(old),
                    got: count(&targets),
                });
            }
            // Rule 115.7a: "change the target(s)": each to another one.
            (now, new) if must_change && now == new => {
                return Err(InvalidAction::InvalidChoice {
                    reason: crate::i18n::msg!("errors-target-must-change"),
                });
            }
            _ => {}
        }
    }
    targets.resize(old.len(), Target::Unchosen);
    // Rule 115.7f: the original division can't be changed.
    let division_changed = || InvalidAction::InvalidChoice {
        reason: crate::i18n::msg!("errors-division-unchanged"),
    };
    if !must_change {
        targets = targets::in_their_places(&specs, old, &targets).ok_or_else(division_changed)?;
    } else if !targets::division_kept(&specs, old, &targets) {
        return Err(division_changed());
    }
    // Rules 115.7a / 707.10c: the new targets must be legal for that spell
    // or ability. Rules 115.7d-e: targets left as they were may stay even
    // if illegal; the final set is checked as a whole.
    targets::validate_new_targets(
        s,
        &specs,
        &targets,
        old,
        stack_entry.controller,
        Some(stack_entry.source_object()),
        stack_entry.targeted_by(),
    )?;
    // Rule 115.7 (601.2c): the new targets together must still meet the
    // requirements on them as a whole.
    let mut target_ctx =
        crate::state::ResolutionContext::new(stack_entry.controller, stack_entry.source_object());
    target_ctx.x = stack_entry.x;
    target_ctx.event_amount = stack_entry.event_amount;
    targets::check_target_set(s, &specs, &targets, &target_ctx)?;
    let paused = s
        .paused_resolution
        .take()
        .ok_or(InvalidAction::NoDecisionPending)?;
    s.pending = None;
    s.log(msg!("log-retargeted", card = s.entry_name(&stack_entry)));
    s.stack[entry].targets = targets.clone();
    // Rule 115.1: each object or player it now targets becomes its target:
    // every target of a copy just put onto the stack (707.10c), and the
    // targets that changed (115.7). Triggers wait for the resolution to end.
    let fresh: Vec<Target> = targets
        .iter()
        .enumerate()
        .filter(|(i, t)| copy || stack_entry.targets.get(*i) != Some(*t))
        .map(|(_, t)| *t)
        .collect();
    let by = match stack_entry.ability_id {
        Some(id) if !stack_entry.is_spell() => id,
        _ => stack_entry.source_object(),
    };
    crate::engine::triggers::fire_became_targets(
        s,
        &fresh,
        by,
        stack_entry.controller,
        !stack_entry.is_spell(),
        &[],
    );
    // The player chose the targets that changed.
    let changed: Vec<Target> = targets
        .iter()
        .enumerate()
        .filter(|(i, t)| stack_entry.targets.get(*i) != Some(*t))
        .map(|(_, t)| *t)
        .collect();
    crate::engine::triggers::fire_targets_chosen(
        s,
        &changed,
        by,
        _player,
        Some(paused.ctx.source),
        &[],
    );
    s.paused_resolution = Some(paused);
    Ok(())
}

/// Rule 701.34a: each chosen permanent or player gets one more counter of
/// each kind it already has.
fn answer_proliferate(
    s: &mut GameState,
    chosen: Vec<Target>,
    objects: &[ObjectId],
    players: &[PlayerId],
) -> Result<(), InvalidAction> {
    let allowed = |t: &Target| match t {
        Target::Object(id) => objects.contains(id),
        Target::Player(p) => players.contains(p),
        Target::Unchosen => false,
    };
    let mut unique = chosen.clone();
    unique.sort_by_key(|t| format!("{t:?}"));
    unique.dedup();
    if unique.len() != chosen.len() || !chosen.iter().all(allowed) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-with-counters"),
        });
    }
    let paused = s
        .paused_resolution
        .take()
        .ok_or(InvalidAction::NoDecisionPending)?;
    s.pending = None;
    for t in chosen {
        another_counter_of_each_kind(s, t, paused.ctx.controller);
    }
    // Rule 701.34a: the proliferate is complete.
    crate::engine::triggers::fire(
        s,
        crate::event::GameEvent::Proliferated {
            player: paused.ctx.controller,
        },
    );
    s.paused_resolution = Some(paused);
    Ok(())
}

/// Rules 122.6 / 701.34a: the permanent or player gets one more counter of
/// each kind already on it (a player's: poison, energy, ...), put by
/// `by`.
pub(crate) fn another_counter_of_each_kind(s: &mut GameState, t: Target, by: PlayerId) {
    match t {
        Target::Object(id) => {
            let kinds: Vec<crate::object::CounterKind> = s
                .object(id)
                .filter(|o| o.is_on_battlefield())
                .map(|o| {
                    o.counters
                        .iter()
                        .filter(|(_, n)| **n > 0)
                        .map(|(k, _)| k.clone())
                        .collect()
                })
                .unwrap_or_default();
            for kind in kinds {
                crate::engine::resolve::put_counters(s, id, &kind, 1, by);
            }
        }
        Target::Player(p) => {
            let kinds: Vec<crate::object::CounterKind> = s
                .player(p)
                .counters
                .iter()
                .filter(|(_, n)| **n > 0)
                .map(|(k, _)| k.clone())
                .collect();
            for kind in kinds {
                s.give_player_counters(p, &kind, 1, by);
            }
        }
        Target::Unchosen => {}
    }
}

/// Rules 707.12 / 112.1b / 608.2g: the player casts the copy of a card the
/// resolving spell or ability made, in the middle of that resolution; the
/// copy is a spell on the stack, and the resolution then continues.
#[allow(clippy::too_many_arguments)]
pub(crate) fn answer_cast_copy(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    targets: Vec<crate::target::Target>,
    x: u32,
    payment: &crate::action::Payment,
    mode: Option<usize>,
    modes: Vec<usize>,
    back_face: bool,
    adventure: bool,
) -> Result<(), InvalidAction> {
    let any_of = matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { .. },
            ..
        })
    );
    let (copies, originals) = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => (vec![copy], vec![]),
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, mut or, .. },
            ..
        }) => {
            or.insert(0, card);
            (or, vec![])
        }
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::CastOneOfCopies {
                    copies, originals, ..
                },
            ..
        }) => (copies, originals),
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, .. },
            ..
        }) => (cards, vec![]),
        _ => return Err(InvalidAction::NoDecisionPending),
    };
    let Some(index) = copies.iter().position(|c| *c == card) else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-cast-the-copy"),
        });
    };
    // Rule 712.6e: a modal double-faced spell has the mana value of the
    // face it's cast with.
    let mana_value = s.object(card).map_or(0, |o| {
        let face = if back_face {
            o.card.back_face_definition().unwrap_or(&o.card)
        } else {
            &o.card
        };
        face.mana_value() as i32
    });
    // Rules 712.8a / 712.6b: "cast it transformed": the spell has its back
    // face up; one that can't be (not a transforming double-faced card) can't
    // be cast this way (an illegal cast is undone, 734.1).
    if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble {
                transformed: true,
                ..
            },
            ..
        })
    ) {
        if back_face {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-cast-transformed-not-back"),
            });
        }
        crate::mechanics::double_faced::cast_transformed(s, card)?;
    }
    let mana_limited = crate::engine::casting::forced_play_mana(s, player).is_some();
    let mana_before = crate::engine::casting::mana_left_from(s, player, payment);
    // Rule 608.2g: cast during the resolution, without timing permission.
    // Rules 716.3 / 721.3: an adventurer card may be cast as its Adventure,
    // an omen card as its Omen.
    // Rule 101.2: what its costs do isn't caused by what is resolving.
    let resolving = s.resolving.take();
    crate::engine::casting::cast_spell(
        s, player, card, targets, x, payment, mode,
        // Rule 700.2d: a spell choosing several modes (spree, 702.172a)
        // chooses them as it's cast this way too.
        modes, back_face, true, adventure, None,
    )?;
    s.resolving = resolving;
    // "... only if mana they produce is spent to ... play that card".
    if mana_limited
        && crate::engine::casting::mana_left_from(s, player, payment)
            .iter()
            .zip(&mana_before)
            .any(|(after, before)| after > before)
    {
        return Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-mana-must-be-spent"),
        });
    }
    let mut paused = s
        .paused_resolution
        .take()
        .ok_or(InvalidAction::NoDecisionPending)?;
    // Rule 400.7h: the rest of the effect finds the spell the card became
    // ("if that spell would be put into a graveyard, ...").
    if let Some(crate::stack::StackSource::Spell(spell)) = s.stack.last().map(|e| &e.source) {
        paused.ctx.cast_this_way.push(*spell);
    }
    if let Some(original) = originals.get(index) {
        // Rule 707.12: the copies not cast cease to exist; what's left of
        // the total may go to the other cards' copies, made anew.
        for other in copies.iter().filter(|c| **c != card) {
            s.play_permissions.retain(|p| p.card != *other);
            zones::remove_object(s, *other);
        }
        paused.ctx.last_chosen.retain(|id| id != original);
        if let Some(left) = &mut paused.ctx.last_count {
            *left -= mana_value;
        }
        // Rule 608.2g: "up to N of the copies": one fewer may still be cast.
        if let Some(crate::effect::Effect::CastCopiesUpTo { max, .. }) =
            paused.remaining.first_mut()
        {
            *max = max.saturating_sub(1);
        }
    } else {
        // "If you don't [cast it]" follows with `Amount::LastCount`; "any
        // number of them": the rest are offered again.
        paused.ctx.last_count = Some(1);

        paused.ctx.last_chosen.retain(|id| *id != card);
        if any_of {
            one_fewer_of_them(&mut paused);
        } else {
            // "You may cast a spell from your hand": one of them.
            s.end_offer(&copies);
        }
        // Rules 601.2b-c / 202.3: "with total mana value N or less": the
        // spell as cast (X included, 202.3e) uses up that much of it.
        if any_of
            && let Some(crate::effect::Effect::CastAnyNumber {
                max_total_mana_value: Some(crate::effect::Amount::Fixed(n)),
                ..
            }) = paused.remaining.first_mut()
        {
            *n -= spell_mana_value(s) as i32;
        }
    }
    s.pending = None;
    s.paused_resolution = Some(paused);
    Ok(())
}

/// Rule 608.2g: "up to N of them" (`Effect::CastAnyNumber`, waiting to offer
/// the rest): once one is cast, or a land among them played ("you may play
/// one of those cards", 701.18b), one fewer may be.
fn one_fewer_of_them(paused: &mut crate::state::PausedResolution) {
    if let Some(crate::effect::Effect::CastAnyNumber { max: Some(n), .. }) =
        paused.remaining.first_mut()
    {
        *n = n.saturating_sub(1);
    }
}

/// Rules 202.3 / 202.3e: the mana value of the spell just cast (the top
/// of the stack), X counting as the number chosen.
fn spell_mana_value(s: &GameState) -> u32 {
    let Some(crate::stack::StackSource::Spell(spell)) = s.stack.last().map(|e| &e.source) else {
        return 0;
    };
    s.mana_value(*spell).unwrap_or(0)
}

/// Whether `player` may put these cards, discarded because of an effect
/// `cause` controls, on top of their library instead of into their
/// graveyard.
pub(super) fn may_put_discards_on_library(
    s: &GameState,
    player: PlayerId,
    cards: &[ObjectId],
    cause: PlayerId,
) -> bool {
    !discard_to_library_effects(s, player, cards, cause).is_empty()
}

/// Rules 614.1a / 701.20a: whether the cards `player` puts on top of their
/// library instead of discarding them are revealed: only when every
/// effect that lets them reveals (616.1: with one that doesn't, they apply
/// that one).
pub(super) fn discards_to_library_revealed(
    s: &GameState,
    player: PlayerId,
    cards: &[ObjectId],
    cause: PlayerId,
) -> bool {
    let effects = discard_to_library_effects(s, player, cards, cause);
    !effects.is_empty() && effects.iter().all(|reveal| *reveal)
}

/// Rule 614.1a: the replacements letting `player` put these cards,
/// discarded because of an effect `cause` controls ("if a spell or ability
/// an opponent controls causes you to discard": a cause other than them),
/// on top of their library instead; for each, whether it reveals them.
fn discard_to_library_effects(
    s: &GameState,
    player: PlayerId,
    cards: &[ObjectId],
    cause: PlayerId,
) -> Vec<bool> {
    use crate::ability::{Instead, ProposedEvent, StaticAbility};
    crate::engine::replacement::static_replacements(s, None, |e| {
        matches!(e, ProposedEvent::Discarded { .. })
    })
    .into_iter()
    .filter_map(|(src, _, st)| match st {
        StaticAbility::Replace {
            event: ProposedEvent::Discarded { what, by_opponent },
            instead: Instead::MayPutOnTopOfLibrary { reveal },
        } if src.controller == player
            && (!by_opponent || cause != player)
            && cards.iter().all(|c| {
                crate::engine::targets::matches_ignoring_zone(
                    s,
                    &what,
                    *c,
                    Asker::new(src.controller, Some(src.id)),
                )
            }) =>
        {
            Some(reveal)
        }
        _ => None,
    })
    .collect()
}

/// Discards `cards` (those in `to_library` onto the top of the library
/// instead of into the graveyard), then continues with `then` if anything
/// was discarded, else `otherwise`.
fn finish_discard(
    s: &mut GameState,
    paused: &mut crate::state::PausedResolution,
    player: PlayerId,
    cards: Vec<ObjectId>,
    to_library: Vec<ObjectId>,
    then: Option<Box<crate::effect::Effect>>,
    otherwise: Option<Box<crate::effect::Effect>>,
) {
    let did = !cards.is_empty();
    super::effects::player_discards(s, &mut paused.ctx, player, cards, to_library);
    // "If you do, ..." / "unless ..." (rule 118.12 style conditions).
    if let Some(next) = if did { then } else { otherwise } {
        paused.remaining.insert(0, *next);
    }
}

/// Whether a player told to cast or play a card if able has to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IfAble {
    Must,
    /// Rule 118.3c: only by activating mana abilities, which nothing makes
    /// them do.
    ByActivatingMana,
    Cant,
}

/// "Casts it if able" (rule 608.2g), of the pending
/// `EffectChoice::CastIfAble`: they must cast it if there's a way to (or
/// play it as a `land`), unless (rule 118.8c) a mandatory additional cost
/// involves cards with a stated quality in a hidden zone, which they needn't
/// use even if they have such cards. With `mana_from`, the effect itself has
/// them activate those mana abilities to play it (Word of Command's ruling:
/// it's played "if it is possible to do so").
pub(crate) fn cast_if_able(
    s: &GameState,
    card: ObjectId,
    land: bool,
    mana_from: Option<&crate::target::ObjectFilter>,
) -> IfAble {
    use crate::ability::{Ability, Cost};
    if land {
        return IfAble::Must;
    }
    let hidden_cost = s.ability_list(card).iter().any(|a| {
        matches!(
            a,
            Ability::AdditionalCost(
                Cost::RevealFromHand(_)
                    | Cost::RevealCards { .. }
                    | Cost::DiscardMatching(_)
                    | Cost::DiscardCards { .. }
                    | Cost::DiscardXMatching(_)
            )
        )
    });
    let mut casts = crate::queries::casts(s, card).peekable();
    if hidden_cost || casts.peek().is_none() {
        IfAble::Cant
    } else if mana_from.is_some() || casts.any(|c| matches!(&c, crate::action::GameAction::CastSpell { payment, .. } if payment.mana_sources.is_empty())) {
        IfAble::Must
    } else {
        IfAble::ByActivatingMana
    }
}

/// Refuses `action` when it declines to cast or play a card that must be and
/// can be. Judged on `state` as the player sees it, before the answer is
/// taken: whether it can be is found by trying (`queries::casts`).
pub(crate) fn check_declined_cast(
    state: &GameState,
    action: &crate::action::GameAction,
) -> Result<(), InvalidAction> {
    use crate::action::GameAction as A;
    let action = match action {
        A::WithReplacementOrder { action, .. } => &**action,
        action => action,
    };
    match (&state.pending, action) {
        (
            Some(Decision::EffectChoice {
                player: p,
                choice:
                    EffectChoice::CastIfAble {
                        card,
                        optional: false,
                        land,
                        mana_from,
                        ..
                    },
            }),
            A::ChooseOption { player, .. },
        ) if p == player
            && cast_if_able(state, *card, *land, mana_from.as_ref()) == IfAble::Must =>
        {
            Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-must-cast"),
            })
        }
        _ => Ok(()),
    }
}

/// The card a found card is (rules 701.23a, 400.11b).
fn found_card(
    s: &GameState,
    player: PlayerId,
    card: FoundCard,
) -> std::sync::Arc<crate::card::CardDefinition> {
    match card {
        FoundCard::Library(id) | FoundCard::Graveyard(id) => s
            .object(id)
            .map(|o| o.card.clone())
            .unwrap_or_else(|| crate::card::CardDefinition::unknown().into()),
        FoundCard::Outside(i) => s.player(player).sideboard[i].clone().into(),
    }
}

/// Rules 400.11b / 701.24a: the chosen found cards go into `player`'s hand
/// and the rest into their library, which is then shuffled if it was
/// searched (or got cards); cards from outside the game are brought into
/// the game as new objects.
fn put_found(
    s: &mut GameState,
    player: PlayerId,
    picked: &[FoundCard],
    rest: &[FoundCard],
    shuffle: bool,
) {
    let mut outside: Vec<(usize, bool)> = vec![];
    for (card, to_hand) in picked
        .iter()
        .map(|c| (c, true))
        .chain(rest.iter().map(|c| (c, false)))
    {
        match *card {
            FoundCard::Library(id) | FoundCard::Graveyard(id) if to_hand => {
                if let Some(owner) = s.object(id).map(|o| o.owner) {
                    zones::move_object(s, id, crate::zone::Zone::Hand(owner));
                }
            }
            FoundCard::Library(_) => {}
            FoundCard::Graveyard(id) => {
                if let Some(owner) = s.object(id).map(|o| o.owner) {
                    zones::move_object(s, id, crate::zone::Zone::Library(owner));
                }
            }
            FoundCard::Outside(i) => outside.push((i, to_hand)),
        }
    }
    // Later indexes first, so the earlier ones stay valid.
    outside.sort_by_key(|o| std::cmp::Reverse(o.0));
    for (i, to_hand) in outside {
        let card = s.player_mut(player).sideboard.remove(i);
        s.log(if to_hand {
            msg!(
                "log-puts-into-hand-from-outside",
                player = s.player_arg(player),
                card = Arg::name(card.name.clone())
            )
        } else {
            msg!(
                "log-puts-into-library-from-outside",
                player = s.player_arg(player),
                card = Arg::name(card.name.clone())
            )
        });
        if to_hand {
            let id = s.new_object(card, player, crate::zone::Zone::Hand(player));
            s.player_mut(player).hand.push(id);
        } else {
            let id = s.new_object(card, player, crate::zone::Zone::Library(player));
            s.player_mut(player).library.push(id);
        }
    }
    // Rule 701.24a: "if you search your library this way, shuffle".
    if shuffle || !rest.is_empty() {
        shuffle_library(s, player);
    }
}

/// Rule 400.11b: the cards (indexes into `sideboard`) that may be revealed
/// next: not revealed yet, with a name different from each revealed card's.
pub(crate) fn reveal_candidates(
    sideboard: &[crate::card::CardDefinition],
    revealed: &[usize],
) -> Vec<usize> {
    (0..sideboard.len())
        .filter(|i| !revealed.contains(i))
        .filter(|i| {
            revealed
                .iter()
                .all(|r| !sideboard[*i].shares_name_with(&sideboard[*r]))
        })
        .collect()
}

/// Rule 608.2d: whether objects chosen together meet the requirements on
/// them as a whole (amounts were computed as the choice was offered).
fn together_ok(
    s: &GameState,
    player: PlayerId,
    together: &[crate::target::Together],
    objects: &[ObjectId],
) -> Result<(), InvalidAction> {
    let ctx = crate::state::ResolutionContext::new(player, ObjectId(u32::MAX));
    match together
        .iter()
        .find(|t| !targets::together_holds(s, t, objects, &ctx))
    {
        Some(t) => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-not-together-because",
                rule = crate::queries::describe::describe_together(t)
            ),
        }),
        None => Ok(()),
    }
}

/// Rule 305.1: "you may play lands and cast spells from among them": the
/// player plays one of the offered land cards while the effect resolves
/// (`play_land_by_effect`, which counts it as a land play, 305.2a; rule
/// 712.9: by the face chosen, which must be a land); the rest
/// are offered again. Rules 305.2b / 305.3: only on their turn and while
/// they may still play a land.
pub(crate) fn answer_play_land(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    back_face: bool,
) -> Result<(), InvalidAction> {
    let offered = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { lands, .. },
            ..
        }) => lands.contains(&card),
        // Rule 701.18b: "[player] plays that card".
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card: c, land, .. },
            ..
        }) => *land && *c == card,
        _ => return Err(InvalidAction::NoDecisionPending),
    };
    if !offered {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-play-offered-land"),
        });
    }
    // Rule 712.9: the face played must be a land (a modal double-faced
    // card's back face when the player chose it).
    s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    if back_face {
        crate::mechanics::double_faced::play_back_face(s, card)?;
    }
    if !s.object(card).is_some_and(|o| o.card.is_land()) {
        return Err(InvalidAction::NotALand { object: card });
    }
    crate::engine::casting::may_play_land_now(s, player, card)?;
    s.play_permissions
        .retain(|p| p.card != card || p.player != player);
    let any_of = matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { .. },
            ..
        })
    );
    let mut paused = s
        .paused_resolution
        .take()
        .ok_or(InvalidAction::NoDecisionPending)?;
    s.pending = None;
    if any_of {
        one_fewer_of_them(&mut paused);
    }
    // The land is played, then the rest are offered again (the
    // `CastAnyNumber` waiting at the front reads `LastChosen`).
    let rest: Vec<ObjectId> = paused
        .ctx
        .last_chosen
        .iter()
        .copied()
        .filter(|id| *id != card)
        .collect();
    super::effects::play_land_by_effect(s, &mut paused.ctx, player, card);
    paused.ctx.last_chosen = rest;
    s.paused_resolution = Some(paused);
    Ok(())
}

/// Rules 700.3 / 608.2d: the pile at `pick` goes to `chosen`, the others to
/// `other`. A chosen pile that stays where it is becomes the last chosen
/// objects (or joins them, `add_to_chosen`), for the instructions that
/// follow ("that player sacrifices all permanents in the pile of their
/// choice"). Rule 401.4: cards put on the bottom of a library together go in
/// the order their owner chooses: the decision to ask first is returned, and
/// they move once ordered.
fn put_piles(
    s: &mut GameState,
    paused: &mut crate::state::PausedResolution,
    piles: Vec<Vec<ObjectId>>,
    pick: usize,
    chosen: crate::effect::CardDestination,
    other: crate::effect::CardDestination,
    add_to_chosen: bool,
) -> Option<(PlayerId, EffectChoice)> {
    let (controller, source) = (paused.ctx.controller, paused.ctx.source);
    let bottom = crate::effect::CardDestination::BottomOfLibraryAnyOrder;
    let mut to_order = vec![];
    let mut went = vec![];
    for (i, pile) in piles.into_iter().enumerate() {
        let to = if i == pick { &chosen } else { &other };
        for id in pile {
            if *to == bottom {
                to_order.push(id);
            } else if let Some(new) = put_card(s, controller, id, to, source, controller)
                && i == pick
            {
                went.push(new);
            }
        }
    }
    if chosen == crate::effect::CardDestination::Stay {
        if add_to_chosen {
            paused.ctx.last_chosen.extend(went);
        } else {
            paused.ctx.last_chosen = went;
        }
    }
    if to_order.len() > 1 {
        let owner = s.object(to_order[0]).map_or(controller, |o| o.owner);
        return Some((
            owner,
            EffectChoice::OrderCards {
                cards: to_order,
                bottom: true,
            },
        ));
    }
    for id in to_order {
        put_card(s, controller, id, &bottom, source, controller);
    }
    None
}

/// Rule 607.2d: a type chosen as an ability resolves is the source's chosen
/// type for its linked abilities, unless the source chose one as it entered:
/// that one is linked to a different ability ("creatures you control of the
/// chosen type" doesn't follow a type chosen for a granted ability).
fn remember_chosen_type(s: &mut GameState, source: ObjectId, ty: &str) {
    use crate::ability::{Ability, EnterChoiceKind as K, StaticAbility};
    if let Some(obj) = super::source_to_note_on(s, source) {
        let entered_with_one = obj.card.abilities.iter().any(|a| {
            matches!(
                a,
                Ability::Static(StaticAbility::AsEntersChoose {
                    kind: K::CreatureType | K::BasicLandType | K::LandType | K::PlaneswalkerType,
                    ..
                })
            )
        });
        if !entered_with_one || obj.chosen_creature_type.is_none() {
            obj.chosen_creature_type = Some(ty.to_string());
        }
    }
}
