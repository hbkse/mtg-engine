//! Cards and copies of cards played or cast by an instruction, or allowed to be.

use super::super::Progress;
use super::super::context::{amount, moved, object_ids, players};
use super::{add_continuous, link_to_source, play_land_by_effect};
use crate::ability::{Ability, StaticAbility};
use crate::card::CardDefinition;
use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::engine::asker::Asker;
use crate::engine::{targets, triggers, zones};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::state::{
    ContinuousEffectKind, Duration, EffectChoice, GameState, Outcome, PlayPermission,
    ResolutionContext,
};
use crate::target::ObjectFilter;
use crate::zone::Zone;
use std::collections::VecDeque;

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(
    s: &mut GameState,
    effect: &Effect,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    match effect {
        // Rule 702.85b: "as you cascade" actions, after the exiling and
        // before the cast; each sees the exiled cards.
        Effect::AsYouCascade => {
            let exiled = ctx.last_moved.clone();
            // The names the cascade ability itself uses are as before.
            let known = ctx.known.clone();
            ctx.call(Name::EXILED, Outcome::of(exiled.clone()));
            let actions: Vec<Effect> = {
                let _layers = s.layer_session();
                s.static_sources()
                    .filter(|o| o.controller == ctx.controller)
                    .flat_map(|o| s.active_statics(o))
                    .filter_map(|st| match st {
                        StaticAbility::AsYouCascade(effect) => Some(*effect),
                        _ => None,
                    })
                    .collect()
            };
            for action in actions.into_iter().rev() {
                queue.push_front(Effect::LastMovedAre(exiled.clone()));
                queue.push_front(Effect::Known(known.clone()));
                queue.push_front(action);
            }
        }
        Effect::BecomePlotted(what) => {
            // Rule 702.170c: a card in exile becomes plotted.
            for id in object_ids(s, ctx, what) {
                if s.object(id).is_some_and(|o| o.zone == Zone::Exile) {
                    crate::mechanics::plot::become_plotted(s, id);
                }
            }
        }
        Effect::BecomeForetold(what) => {
            for id in object_ids(s, ctx, what) {
                crate::mechanics::foretell::become_foretold(s, id);
            }
        }
        // Rule 702.143d: the effect gives a foretold card a foretell cost.
        Effect::GiveForetellCost { what, cost } => {
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s
                    .object_mut(id)
                    .filter(|o| o.zone == Zone::Exile && o.foretold_turn.is_some())
                {
                    o.foretell_cost = Some(cost.clone());
                }
            }
        }
        // Rule 702.62a: "[it] gains suspend".
        Effect::GainSuspend(what) => {
            for id in object_ids(s, ctx, what) {
                crate::mechanics::suspend::gain_suspend(s, id);
            }
        }
        Effect::GainFlashbackForManaCost { what } => {
            // Rule 702.34a: flashback with its mana cost as the flashback
            // cost; 118.6: a card with no mana cost gets no payable one.
            for id in object_ids(s, ctx, what) {
                if let Some(cost) = s.object(id).and_then(|o| o.card.mana_cost.clone()) {
                    add_continuous(
                        s,
                        ContinuousEffectKind::GainAbility(Box::new(Ability::Flashback(
                            crate::ability::KeywordCost::Mana(cost),
                        ))),
                        vec![id],
                    );
                }
            }
        }
        Effect::MayPlay {
            what,
            choose,
            until,
            free,
            cast_only,
            terms,
        } => {
            let cards = object_ids(s, ctx, what);
            if cards.is_empty() {
                return Progress::Continue;
            }
            // Rule 611.2b: "for as long as you control [this]" / "for as
            // long as [this] remains on the battlefield" that never starts
            // grants nothing.
            let lasts = match until {
                crate::effect::PlayUntil::WhileYouControlSource => {
                    Some(Duration::WhileControlledBy {
                        object: ctx.source,
                        player: ctx.controller,
                    })
                }
                crate::effect::PlayUntil::WhileSourceOnBattlefield => {
                    Some(Duration::WhileOnBattlefield(ctx.source))
                }
                _ => None,
            };
            if lasts.is_some_and(|d| !zones::duration_holds(s, &d)) {
                return Progress::Continue;
            }
            match choose {
                Some(max) => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::GrantPlay {
                            candidates: cards,
                            max: *max as usize,
                            until: *until,
                            free: *free,
                            cast_only: *cast_only,
                            wanted: ctx.wanted_among(s, what),
                        },
                    };
                }
                None => {
                    let turn = s.turn.number;
                    let player = match terms.player {
                        Some(who) => match players(s, ctx, who).first() {
                            Some(p) => *p,
                            None => return Progress::Continue,
                        },
                        None => ctx.controller,
                    };
                    // Rule 601.3: "a card exiled with [this]" / "up to two
                    // of those cards": N uses, whichever cards they're used
                    // for.
                    // "For each [type], ... a spell of that type": one use
                    // for each type.
                    let uses = match terms.one_of_each_type.len() {
                        0 => terms.up_to,
                        types => Some(types as u32),
                    };
                    let group = uses.map(|_| {
                        let t = s.next_timestamp;
                        s.next_timestamp += 1;
                        t
                    });
                    // Rule 601.3: which spells, fixed now.
                    let spells = terms.spells.as_ref().map(|f| ctx.capture(s, f));
                    // Rules 601.2f / 118.7a.
                    let less = terms.less.as_ref().map_or(0, |n| amount(s, ctx, n).max(0));
                    for card in cards {
                        s.play_permissions.push(PlayPermission {
                            source: Some(ctx.source),
                            player,
                            card,
                            until: *until,
                            granted_on_turn: turn,
                            granted_by: Some(ctx.controller),
                            free: *free,
                            cast_only: *cast_only,
                            any_mana: terms.any_mana,
                            any_color: terms.any_color,
                            colorless_as_any_color: terms.colorless_as_any_color,
                            exiled_instead_of_graveyard: terms.exiled_instead_of_graveyard,
                            extra_generic: terms.extra_generic,
                            extra_mana: None,
                            extra_generic_unless_targets: terms
                                .extra_generic_unless_targets
                                .as_ref()
                                .map(|f| ctx.capture(s, f)),
                            lands_enter_tapped: terms.lands_enter_tapped,
                            permanents_enter_tapped: terms.permanents_enter_tapped,
                            life_for_mana_value: terms.life_for_mana_value,
                            waterbend_for_mana_value: terms.waterbend_for_mana_value,
                            condition: terms.condition.clone(),
                            group,
                            group_plays: uses.unwrap_or(1),
                            spell_max_mana_value: None,
                            library_bottom_instead_of_graveyard: terms
                                .library_bottom_instead_of_graveyard,
                            spells: spells.clone(),
                            generic_reduction: less as u32,
                            one_of_each_type: terms.one_of_each_type.clone(),
                            while_resolving: false,
                        });
                    }
                }
            }
        }
        Effect::Discover { player, n } => {
            // Rule 608.2h: N is computed once, as the discover begins.
            let n = amount(s, ctx, n).max(0) as u32;
            let Some(p) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            // Rule 701.57a: exile from the top of their library until a
            // nonland card with mana value N or less.
            queue.push_front(Effect::DiscoverHit { player: p, n });
            queue.push_front(Effect::ExileFromTopUntil {
                player: PlayerRef::Specific(p),
                until: crate::effect::ExileUntil::Matching(
                    crate::mechanics::discover::discoverable(n),
                ),
                with_source: false,
            });
        }
        Effect::DiscoverHit { player, n } => {
            // Rule 701.57c: the final card exiled, if it has mana value N or
            // less (the exiling stopped at it; not if the library ran out).
            let exiled = ctx.last_moved.clone();
            let filter = crate::mechanics::discover::discoverable(*n);
            let hit = exiled
                .last()
                .copied()
                .filter(|id| targets::matches_ignoring_zone(s, &filter, *id, Asker::of(ctx)));
            let rest: Vec<ObjectId> = exiled
                .iter()
                .copied()
                .filter(|id| Some(*id) != hit)
                .collect();
            let in_exile = |ids: Vec<ObjectId>| {
                Objects::Matching(
                    ObjectFilter::card_in_exile().with(crate::target::Predicate::ObjectIn(ids)),
                )
            };
            // Then: if it wasn't cast, into the player's hand; the rest on
            // the bottom in a random order; the event.
            queue.push_front(Effect::DiscoverFinish {
                player: *player,
                n: *n,
                card: hit,
            });
            if !rest.is_empty() {
                queue.push_front(Effect::PutIntoLibrary {
                    what: in_exile(rest),
                    position: crate::effect::LibraryPosition::BottomInRandomOrder,
                });
            }
            let Some(hit) = hit else {
                return Progress::Continue;
            };
            queue.push_front(Effect::ReturnToHand(in_exile(vec![hit])));
            // "You may cast that card without paying its mana cost if the
            // resulting spell's mana value is N or less" (judged as the
            // spell is proposed, 601.2b-c).
            return offer_cast(
                s,
                hit,
                vec![],
                *player,
                CastOffer {
                    granted_by: ctx.controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    less: 0,
                    spell_max_mana_value: Some(*n),
                    spells: None,
                    transformed: false,
                    land: false,
                    mana_from: None,
                    face_down: false,
                },
            );
        }
        Effect::DiscoverFinish { player, n, card } => {
            // Rule 701.57c: "the discovered card", as it was in exile.
            ctx.tracked = card.iter().copied().collect();
            ctx.last_count = Some(card.is_some() as i32);
            // Rule 701.57b: they discovered, even if some or all of it was
            // impossible.
            triggers::fire(
                s,
                crate::event::GameEvent::Discovered {
                    player: *player,
                    n: *n,
                    card: *card,
                },
            );
        }
        Effect::CastIfAble {
            what,
            player,
            free,
            optional,
            exiled_instead_of_graveyard,
            cost,
            any_mana,
            less,
            transformed,
            face_down,
            spell_max_mana_value,
            spells,
        } => {
            ctx.last_count = Some(0);
            // Rule 608.2h: the limit and which spells are determined now
            // (601.3).
            let spell_max_mana_value = spell_max_mana_value
                .as_ref()
                .map(|a| amount(s, ctx, a).max(0) as u32);
            let spells = spells.as_ref().map(|f| ctx.capture(s, f));
            // Rule 400.7: a card that has changed zones since (a new
            // object) can't be cast by this. Rule 601.3: one that couldn't
            // be cast as such a spell (by any of its faces or halves) isn't
            // offered.
            // Rule 305.9: nor is a land card, unless a player who can't see
            // it would learn from that what it is. Rule 118.9: nor one
            // without the keyword whose cost would be paid.
            let candidates: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| s.object(*id).is_some())
                .filter(|id| {
                    !crate::queries::only_a_land(s, *id)
                        || s.players.iter().any(|p| !s.visible_to(*id, p.id))
                })
                .filter(|id| {
                    cost.as_ref()
                        .is_none_or(|c| c.offered_for(s, *id).is_some())
                })
                .filter(|id| {
                    (spells.is_none() && spell_max_mana_value.is_none())
                        || players(s, ctx, *player).first().is_some_and(|p| {
                            crate::engine::casting::could_be_cast_as(
                                s,
                                *p,
                                *id,
                                spells.as_ref(),
                                spell_max_mana_value,
                                Some(ctx.source),
                            )
                        })
                })
                .collect();
            let (Some(&card), Some(p)) = (
                candidates.first(),
                players(s, ctx, *player).first().copied(),
            ) else {
                return Progress::Continue;
            };
            // Rule 608.2g: "you may cast a spell from your hand": which one,
            // if any, is one choice.
            let one_choice = *optional && cost.as_ref().is_none_or(|c| c.asks_the_same_of_each());
            // A card that must be cast is chosen first, and so is one whose
            // cost is its own.
            if candidates.len() > 1 && !one_choice {
                let mut chosen = effect.clone();
                if let Effect::CastIfAble { what, .. } = &mut chosen {
                    *what = Objects::LastChosen;
                }
                queue.push_front(chosen);
                queue.push_front(Effect::ChooseObjects {
                    chooser: PlayerRef::Specific(p),
                    filter: ObjectFilter::in_zone(crate::target::FilterZone::Any)
                        .with(crate::target::Predicate::ObjectIn(candidates)),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: *optional,
                    together: vec![],
                });
                return Progress::Continue;
            }
            let or = candidates[1..].to_vec();
            return offer_cast(
                s,
                card,
                or,
                p,
                CastOffer {
                    granted_by: ctx.controller,
                    free: *free,
                    optional: *optional,
                    exiled_instead_of_graveyard: *exiled_instead_of_graveyard,
                    cost: cost.as_ref().and_then(|c| c.offered_for(s, card)),
                    any_mana: *any_mana,
                    less: *less,
                    spell_max_mana_value,
                    spells,
                    transformed: *transformed,
                    face_down: *face_down,
                    land: false,
                    mana_from: None,
                },
            );
        }
        // Rule 701.18b: played as a land or cast, whichever it can be.
        Effect::PlayIfAble {
            what,
            player,
            free,
            optional,
            mana_from,
        } => {
            ctx.last_count = Some(0);
            let (Some(card), Some(p)) = (
                object_ids(s, ctx, what)
                    .into_iter()
                    .find(|id| s.object(*id).is_some()),
                players(s, ctx, *player).first().copied(),
            ) else {
                return Progress::Continue;
            };
            let faces = land_faces_playable(s, p, card);
            // A card that can only be a land leaves nothing to choose but,
            // with a land on both sides, the face (712.9), and whether to
            // play it when they may decline.
            if crate::queries::only_a_land(s, card) && (faces.is_empty() || !optional) {
                if faces.is_empty() {
                    s.log(msg!("log-not-played", card = s.name_arg(card)));
                    return Progress::Continue;
                }
                if faces.len() < 2 {
                    play_land_by_effect(s, ctx, p, card);
                    return Progress::Continue;
                }
            }
            return offer_cast(
                s,
                card,
                vec![],
                p,
                CastOffer {
                    granted_by: ctx.controller,
                    free: *free,
                    optional: *optional,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    less: 0,
                    spell_max_mana_value: None,
                    spells: None,
                    transformed: false,
                    land: !faces.is_empty(),
                    mana_from: mana_from.clone(),
                    face_down: false,
                },
            );
        }
        Effect::CastCopiesIfAble { what, free } => {
            let mut copies = vec![];
            for original in object_ids(s, ctx, what) {
                let Some(obj) = s.object(original).cloned() else {
                    continue;
                };
                // Rules 707.12 / 112.2a: each copy is created in the card's zone,
                // owned and controlled by the player who'll cast it.
                let copy = s.new_object(obj.card.clone(), ctx.controller, obj.zone);
                if let Some(c) = s.object_mut(copy) {
                    c.is_copy = true;
                    c.controller = ctx.controller;
                }
                s.log(msg!(
                    "log-copies",
                    player = s.player_arg(ctx.controller),
                    card = obj.name_arg()
                ));
                copies.push(copy);
            }
            // Rule 608.2g: one at a time, the next one the controller's
            // choice, each cast if able.
            let uncast = ObjectFilter::in_zone(crate::target::FilterZone::Any)
                .with(crate::target::Predicate::ObjectIn(copies.clone()))
                .except(ObjectFilter::spell());
            for _ in &copies {
                queue.push_front(Effect::CastIfAble {
                    less: 0,
                    what: Objects::LastChosen,
                    player: PlayerRef::Controller,
                    free: *free,
                    optional: false,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                });
                queue.push_front(Effect::choose_objects(
                    PlayerRef::Controller,
                    uncast.clone(),
                    1,
                ));
            }
        }
        Effect::Encode { on } => {
            let creature = object_ids(s, ctx, on).into_iter().find(|id| {
                s.object(*id).is_some_and(|o| o.is_on_battlefield())
                    && s.characteristics_arc(*id)
                        .is_some_and(|c| c.has_type(crate::card::CardType::Creature))
            });
            if let Some(creature) = creature {
                crate::mechanics::cipher::encode(s, ctx.source, creature);
            }
        }
        Effect::PlayLand(what) => {
            ctx.last_count = Some(0);
            let p = ctx.controller;
            let Some(card) = object_ids(s, ctx, what).into_iter().find(|id| {
                s.object(*id)
                    .is_some_and(|o| crate::mechanics::double_faced::has_land_face(&o.card))
            }) else {
                return Progress::Continue;
            };
            // Rules 305.2b / 305.3 / 101.2: not on another player's turn,
            // beyond the lands they may play, or while they can't.
            if crate::engine::casting::may_play_land_now(s, p, card).is_err() {
                return Progress::Continue;
            }
            // Rule 712.9: a modal double-faced card is played by a face
            // that's a land: the player chooses when both are
            // (`answer_play_land` plays it), and the back face is played
            // when only it is.
            let (front_land, back_land) = s
                .object(card)
                .map(|o| {
                    (
                        o.card.is_land(),
                        crate::mechanics::double_faced::back_face_is_land(&o.card),
                    )
                })
                .unwrap_or_default();
            if front_land && back_land {
                return Progress::Pause {
                    player: p,
                    choice: EffectChoice::CastAnyOf {
                        cards: vec![],
                        free: false,
                        lands: vec![card],
                        wanted: None,
                        max: None,
                        together: vec![],
                    },
                };
            }
            if back_land {
                let _ = crate::mechanics::double_faced::play_back_face(s, card);
            }
            play_land_by_effect(s, ctx, p, card);
        }
        Effect::CastCopyOf {
            what,
            free,
            less,
            cost,
        } => {
            // Rules 707.12 / 608.2c: the player the instruction names
            // ("that player copies ... and may cast the copy") makes the
            // copies, owns and casts them (`Effect::PerformedBy`).
            let caster = ctx.performer.unwrap_or(ctx.controller);
            let candidates = object_ids(s, ctx, what);
            // "Copy a card exiled with this": the controller picks one.
            if candidates.len() > 1 {
                queue.push_front(Effect::CastCopyOf {
                    what: Objects::LastChosen,
                    free: *free,
                    less: *less,
                    cost: cost.clone(),
                });
                return Progress::Pause {
                    player: caster,
                    choice: EffectChoice::ChooseObjects {
                        candidates,
                        count: 1,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                        add_to_chosen: false,
                        counter: None,
                        counter_removed: false,
                        chosen_for: crate::state::ChosenFor::Nothing,
                        wanted: ctx.wanted_among(s, what),
                    },
                };
            }
            let Some(original) = candidates.first().copied() else {
                return Progress::Continue;
            };
            // Rule 608.2h: a card that has left the graveyard is copied as
            // it last existed there.
            let Some(obj) = s
                .object(original)
                .or_else(|| s.as_graveyard_card(original))
                .cloned()
            else {
                return Progress::Continue;
            };
            // Rules 707.12 / 112.2a: the copy is created in the card's zone, owned
            // and controlled by the player who'll cast it.
            let card = obj
                .copiable_as_it_left
                .clone()
                .unwrap_or_else(|| obj.card.clone());
            let copy = new_copy_to_cast(s, card, caster, obj.zone);
            // Rule 118.9: castable only for that cost.
            if cost.is_some() {
                ctx.last_count = Some(0);
                return offer_cast(
                    s,
                    copy,
                    vec![],
                    caster,
                    CastOffer {
                        granted_by: ctx.controller,
                        free: *free,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: cost.clone(),
                        any_mana: false,
                        less: *less,
                        spell_max_mana_value: None,
                        spells: None,
                        transformed: false,
                        land: false,
                        mana_from: None,
                        face_down: false,
                    },
                );
            }
            return may_cast_copy(s, ctx, copy, caster, *free, *less);
        }
        // Rule 707.13: from among the names not chosen for this object yet
        // (400.7: kept with the object, whoever controls it, and with what's
        // last known of it once it's gone).
        Effect::CastCopyOfCardNotYetChosen { among } => {
            let chosen = s
                .last_known_object(ctx.source)
                .map_or(vec![], |o| o.chosen_cards.clone());
            queue.push_front(Effect::ChoiceOf(
                among
                    .iter()
                    .filter(|card| !chosen.contains(card))
                    .map(|card| Effect::CastCopyOfCard { card: card.clone() })
                    .collect(),
            ));
        }
        Effect::CastCopyInExile(spell) => {
            let caster = ctx.performer.unwrap_or(ctx.controller);
            let Some(id) = object_ids(s, ctx, spell).first().copied() else {
                return Progress::Continue;
            };
            let Some(original) = (s.object(id)).or_else(|| s.last_known.get(&id).map(|o| &**o))
            else {
                return Progress::Continue;
            };
            let card = original.copiable_values();
            let copy = new_copy_to_cast(s, card, caster, Zone::Exile);
            return may_cast_copy(s, ctx, copy, caster, true, 0);
        }
        // Rule 707.13.
        Effect::CastCopyOfNotedCard => {
            let noted = s
                .last_known_object(ctx.source)
                .and_then(|o| o.noted_card.clone());
            let Some(named) = noted.and_then(|card| s.definition(&card)) else {
                return Progress::Continue;
            };
            let caster = ctx.performer.unwrap_or(ctx.controller);
            let copy = new_copy_to_cast(s, named, caster, Zone::Outside(caster));
            return may_cast_copy(s, ctx, copy, caster, true, 0);
        }
        // Rule 707.13: the card's characteristics come from the Oracle card
        // reference (the game's card table), and the copy is created outside
        // the game.
        Effect::CastCopyOfCard { card } => {
            let source = ctx.source;
            if let Some(o) = s.objects.get_mut(&source) {
                o.chosen_cards.push(card.clone());
            } else if let Some(o) = s.last_known.get_mut(&source) {
                o.chosen_cards.push(card.clone());
            }
            let Some(named) = s.definition(card) else {
                return Progress::Continue;
            };
            let caster = ctx.performer.unwrap_or(ctx.controller);
            let copy = new_copy_to_cast(s, named, caster, Zone::Outside(caster));
            return may_cast_copy(s, ctx, copy, caster, false, 0);
        }
        Effect::CastCopiesWithTotalManaValue { what, max_total } => {
            // Rules 707.12 / 608.2c: the player the instruction names
            // ("that player copies ... and may cast the copy") makes the
            // copies, owns and casts them (`Effect::PerformedBy`).
            let caster = ctx.performer.unwrap_or(ctx.controller);
            let budget = amount(s, ctx, max_total);
            let originals = object_ids(s, ctx, what);
            let fits: Vec<ObjectId> = originals
                .iter()
                .copied()
                .filter(|id| {
                    s.object(*id)
                        .is_some_and(|o| !o.card.is_land() && o.card.mana_value() as i32 <= budget)
                })
                .collect();
            if fits.is_empty() {
                return Progress::Continue;
            }
            // Rule 707.12: each copy is created in the card's zone, owned
            // and controlled by the player who'll cast it.
            let mut copies = vec![];
            for original in &fits {
                let Some(obj) = s.object(*original).cloned() else {
                    continue;
                };
                let copy = s.new_object(obj.card.clone(), caster, obj.zone);
                if let Some(c) = s.object_mut(copy) {
                    c.is_copy = true;
                    c.controller = caster;
                }
                s.play_permissions.push(crate::state::PlayPermission {
                    source: None,
                    player: caster,
                    card: copy,
                    until: crate::effect::PlayUntil::EndOfTurn,
                    granted_on_turn: s.turn.number,
                    granted_by: Some(ctx.controller),
                    free: true,
                    cast_only: true,
                    any_mana: false,
                    any_color: false,
                    colorless_as_any_color: false,
                    extra_generic: Default::default(),
                    extra_mana: None,
                    extra_generic_unless_targets: None,
                    lands_enter_tapped: false,
                    permanents_enter_tapped: false,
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
                copies.push(copy);
            }
            // What's left to cast from, and the mana value left, for the
            // next round (updated as a copy is cast).
            ctx.last_chosen = originals;
            ctx.last_count = Some(budget);
            queue.push_front(Effect::CastCopiesWithTotalManaValue {
                what: Objects::LastChosen,
                max_total: Amount::LastCount,
            });
            return Progress::Pause {
                player: caster,
                choice: EffectChoice::CastOneOfCopies {
                    copies,
                    originals: fits,
                    paying_costs: false,
                },
            };
        }
        Effect::CastCopiesUpTo {
            what,
            max,
            paying_costs,
        } => {
            // Rules 707.12 / 608.2c: the player the instruction names
            // ("that player copies ... and may cast the copy") makes the
            // copies, owns and casts them (`Effect::PerformedBy`).
            let caster = ctx.performer.unwrap_or(ctx.controller);
            // Rule 305.9: a land can't be cast, so its copy isn't offered.
            let originals: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| !o.card.is_land()))
                .collect();
            if *max == 0 || originals.is_empty() {
                return Progress::Continue;
            }
            // Rule 707.12: each copy is created in the card's zone, owned
            // and controlled by the player who'll cast it.
            let mut copies = vec![];
            for original in &originals {
                let Some(obj) = s.object(*original).cloned() else {
                    continue;
                };
                let copy = s.new_object(obj.card.clone(), caster, obj.zone);
                if let Some(c) = s.object_mut(copy) {
                    c.is_copy = true;
                    c.controller = caster;
                }
                s.play_permissions.push(crate::state::PlayPermission {
                    source: None,
                    player: caster,
                    card: copy,
                    until: crate::effect::PlayUntil::EndOfTurn,
                    granted_on_turn: s.turn.number,
                    granted_by: Some(ctx.controller),
                    // Rules 707.12 / 601.2f-h: "you may cast the copies"
                    // pays their costs.
                    free: !*paying_costs,
                    cast_only: true,
                    any_mana: false,
                    any_color: false,
                    colorless_as_any_color: false,
                    extra_generic: Default::default(),
                    extra_mana: None,
                    extra_generic_unless_targets: None,
                    lands_enter_tapped: false,
                    permanents_enter_tapped: false,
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
                copies.push(copy);
            }
            // The cards whose copies may still be cast, and how many more
            // (the count goes down as one is cast, `answer_cast_copy`).
            ctx.last_chosen = originals.clone();
            queue.push_front(Effect::CastCopiesUpTo {
                what: Objects::LastChosen,
                max: *max,
                paying_costs: *paying_costs,
            });
            return Progress::Pause {
                player: caster,
                choice: EffectChoice::CastOneOfCopies {
                    copies,
                    originals,
                    paying_costs: *paying_costs,
                },
            };
        }
        Effect::ExileFromTopUntil {
            player,
            until,
            with_source,
        } => {
            // Rule 701.13a: one card at a time from the top, each an event
            // of its own (603.2c).
            let mut exiled = vec![];
            use crate::effect::ExileUntil;
            for p in players(s, ctx, *player) {
                // How much is enough (rule 608.2h: computed as it begins):
                // the total mana value, or the number of matching cards.
                let (filter, goal) = match until {
                    ExileUntil::TotalManaValueAtLeast(n) => (None, amount(s, ctx, n)),
                    ExileUntil::Matching(filter) => (Some(filter), 1),
                    ExileUntil::MatchingCount { filter, count } => {
                        (Some(filter), amount(s, ctx, count))
                    }
                };
                // "Until you exile zero cards": none.
                if goal <= 0 && matches!(until, ExileUntil::MatchingCount { .. }) {
                    continue;
                }
                let filter = filter.map(|f| ctx.capture(s, f));
                let mut total = 0;
                while let Some(top) = s.player(p).library.first().copied() {
                    if !exiled.is_empty() {
                        crate::engine::history::new_group(s);
                    }
                    let Some(new) = zones::move_object(s, top, Zone::Exile) else {
                        break;
                    };
                    exiled.push(new);
                    total += match &filter {
                        Some(filter) => i32::from(targets::matches_ignoring_zone(
                            s,
                            filter,
                            new,
                            Asker::of(ctx),
                        )),
                        None => s.object(new).map_or(0, |o| o.card.mana_value() as i32),
                    };
                    if total >= goal {
                        break;
                    }
                }
            }
            // Rules 607.1 / 607.2a: exiled "with" the source, for its linked
            // ability.
            if *with_source {
                link_to_source(s, ctx.source, |src| {
                    src.exiled_with.extend(exiled.iter().copied());
                });
            }
            moved(s, ctx, exiled);
        }
        Effect::CastAnyNumber {
            what,
            free,
            max,
            play_lands,
            spells,
            max_total_mana_value,
            exiled_instead_of_graveyard,
        } => {
            // Rule 305.9: a land can't be cast; rule 305.1: with
            // `play_lands`, it may be played instead. Rule 712.9: a modal
            // double-faced card with a land back face may be played by
            // that face, or cast by its front face.
            // Rule 400.11b: "from among cards you own outside the game":
            // those matching are brought in to be played (the ones not
            // played go back, `zones::return_unplayed_outside`).
            let found: Vec<ObjectId> = match what {
                Objects::Matching(f) if f.zone == crate::target::FilterZone::Outside => {
                    crate::engine::zones::bring_in_matching(s, f, Asker::of(ctx))
                }
                _ => object_ids(s, ctx, what),
            }
            .into_iter()
            .filter(|id| s.object(*id).is_some())
            .collect();
            let land_face = |id: &ObjectId| {
                s.object(*id)
                    .is_some_and(|o| crate::mechanics::double_faced::has_land_face(&o.card))
            };
            // Rules 601.3 / 608.2h: which spells, and the total mana value
            // still allowed, fixed as it begins (each spell cast lowers it).
            let spells = spells.as_ref().map(|f| ctx.capture(s, f));
            let max_total = max_total_mana_value
                .as_ref()
                .map(|a| amount(s, ctx, a).max(0) as u32);
            // Rule 601.3: a card that couldn't be cast as such a spell (by
            // any of its faces or halves) isn't offered.
            let cards: Vec<ObjectId> = found
                .iter()
                .copied()
                .filter(|id| s.object(*id).is_some_and(|o| !o.card.is_land()))
                .filter(|id| {
                    (spells.is_none() && max_total.is_none())
                        || crate::engine::casting::could_be_cast_as(
                            s,
                            ctx.controller,
                            *id,
                            spells.as_ref(),
                            max_total,
                            Some(ctx.source),
                        )
                })
                .collect();
            let lands: Vec<ObjectId> = if *play_lands {
                found.iter().copied().filter(land_face).collect()
            } else {
                vec![]
            };
            // Rule 608.2g: "up to N": once N were cast, no more may be. The
            // cards offered before and no longer can't be cast later either.
            let over = *max == Some(0);
            s.play_permissions.retain(|p| {
                !p.while_resolving
                    || !matches!(what, Objects::LastChosen)
                    || !found.contains(&p.card)
                    || (!over && cards.contains(&p.card))
            });
            if over {
                return Progress::Continue;
            }
            if cards.is_empty() && lands.is_empty() {
                return Progress::Continue;
            }
            for card in &cards {
                // Rule 601.2b-c: each spell as proposed is judged by them.
                if let Some(p) = s
                    .play_permissions
                    .iter_mut()
                    .find(|p| p.card == *card && p.while_resolving)
                    && (spells.is_some() || max_total.is_some())
                {
                    p.spells = spells.clone();
                    p.spell_max_mana_value = max_total;
                }
                // Rules 614.1a / 400.7h.
                if let Some(p) = s
                    .play_permissions
                    .iter_mut()
                    .find(|p| p.card == *card && p.while_resolving)
                    && *exiled_instead_of_graveyard
                {
                    p.exiled_instead_of_graveyard = true;
                }
                if !s
                    .play_permissions
                    .iter()
                    .any(|p| p.card == *card && p.while_resolving)
                {
                    s.play_permissions.push(crate::state::PlayPermission {
                        source: None,
                        player: ctx.controller,
                        card: *card,
                        until: crate::effect::PlayUntil::EndOfTurn,
                        granted_on_turn: s.turn.number,
                        granted_by: Some(ctx.controller),
                        free: *free,
                        cast_only: true,
                        any_mana: false,
                        any_color: false,
                        colorless_as_any_color: false,
                        extra_generic: Default::default(),
                        extra_mana: None,
                        extra_generic_unless_targets: None,
                        lands_enter_tapped: false,
                        permanents_enter_tapped: false,
                        exiled_instead_of_graveyard: *exiled_instead_of_graveyard,
                        life_for_mana_value: false,
                        waterbend_for_mana_value: false,
                        condition: None,
                        group: None,
                        group_plays: 1,
                        spell_max_mana_value: max_total,
                        library_bottom_instead_of_graveyard: false,
                        spells: spells.clone(),
                        generic_reduction: 0,
                        one_of_each_type: vec![],
                        while_resolving: true,
                    });
                }
            }
            // The rest are offered again after each one cast or played, so the
            // player casts them in the order of their choice (608.2g).
            ctx.last_chosen = found
                .iter()
                .copied()
                .filter(|id| cards.contains(id) || lands.contains(id))
                .collect();
            let wanted = spells
                .as_ref()
                .and_then(|f| ctx.wanted(s, f, ctx.controller));
            let total = max_total
                .map(|n| crate::target::Together::TotalManaValueAtMost(Amount::Fixed(n as i32)));
            queue.push_front(Effect::CastAnyNumber {
                what: Objects::LastChosen,
                free: *free,
                max: *max,
                play_lands: *play_lands,
                spells,
                max_total_mana_value: max_total.map(|n| Amount::Fixed(n as i32)),
                exiled_instead_of_graveyard: *exiled_instead_of_graveyard,
            });
            return Progress::Pause {
                player: ctx.controller,
                choice: EffectChoice::CastAnyOf {
                    cards,
                    free: *free,
                    lands,
                    wanted,
                    max: *max,
                    together: total.into_iter().collect(),
                },
            };
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// The terms on which an effect lets a player cast a card while it resolves
/// (rule 608.2g; see `Effect::CastIfAble`).
struct CastOffer {
    granted_by: PlayerId,
    free: bool,
    optional: bool,
    exiled_instead_of_graveyard: bool,
    cost: Option<crate::effect::OfferedCost>,
    any_mana: bool,
    /// "It costs {N} less to cast" (rule 601.2f).
    less: u32,
    /// "If the resulting spell's mana value is N or less" (rules 701.57a,
    /// 601.2b-c: judged as the spell is proposed).
    spell_max_mana_value: Option<u32>,
    /// Only a spell matching this, as proposed (rules 601.2b-c, 716.3).
    spells: Option<ObjectFilter>,
    /// Cast it transformed (rule 712.8: a defeated Siege's back face).
    transformed: bool,
    /// Or play it as a land (rule 701.18b).
    land: bool,
    /// The only sources of mana for it.
    mana_from: Option<ObjectFilter>,
    /// Cast it face down (rule 708.4).
    face_down: bool,
}

/// Rules 701.18b / 712.9: the faces `player` could play `card` by as a land
/// now, as an effect resolves: whether each is its back face.
fn land_faces_playable(s: &GameState, player: PlayerId, card: ObjectId) -> Vec<bool> {
    [false, true]
        .into_iter()
        .filter(|back_face| {
            let mut turned = s.clone();
            (!back_face
                || crate::mechanics::double_faced::play_back_face(&mut turned, card).is_ok())
                && turned.object(card).is_some_and(|o| o.card.is_land())
                && crate::engine::casting::may_play_land_now(&turned, player, card).is_ok()
        })
        .collect()
}

/// Rule 608.2g: `player` may (or must, if able) cast `card` now, or one of
/// `or` instead, on the offer's terms: the permission to cast each from
/// where it is, and the choice (`EffectChoice::CastIfAble`).
fn offer_cast(
    s: &mut GameState,
    card: ObjectId,
    or: Vec<ObjectId>,
    player: PlayerId,
    offer: CastOffer,
) -> Progress {
    // Rule 118.8: an additional cost is part of the permission; an
    // alternative one (118.9) is how the spell must be cast.
    let (cost, extra_mana) = match offer.cost {
        Some(c) if c.in_addition => (None, Some(c.mana)),
        cost => (cost, None),
    };
    let permission = crate::state::PlayPermission {
        source: None,
        player,
        card,
        until: crate::effect::PlayUntil::EndOfTurn,
        granted_on_turn: s.turn.number,
        granted_by: Some(offer.granted_by),
        free: offer.free,
        cast_only: true,
        // Rule 609.4b.
        any_mana: offer.any_mana,
        any_color: false,
        colorless_as_any_color: false,
        extra_generic: Default::default(),
        extra_mana,
        extra_generic_unless_targets: None,
        lands_enter_tapped: false,
        permanents_enter_tapped: false,
        exiled_instead_of_graveyard: offer.exiled_instead_of_graveyard,
        life_for_mana_value: false,
        waterbend_for_mana_value: false,
        condition: None,
        group: None,
        group_plays: 1,
        spell_max_mana_value: offer.spell_max_mana_value,
        library_bottom_instead_of_graveyard: false,
        spells: offer.spells,
        generic_reduction: offer.less,
        one_of_each_type: vec![],
        while_resolving: true,
    };
    for other in &or {
        s.play_permissions.push(crate::state::PlayPermission {
            card: *other,
            ..permission.clone()
        });
    }
    s.play_permissions.push(permission);
    Progress::Pause {
        player,
        choice: EffectChoice::CastIfAble {
            card,
            or,
            free: offer.free,
            optional: offer.optional,
            cost,
            transformed: offer.transformed,
            land: offer.land,
            mana_from: offer.mana_from,
            face_down: offer.face_down,
        },
    }
}

/// Rules 707.12 / 112.2a: a copy of a card, to be cast: created in `zone`, owned
/// and controlled by the player who may cast it.
fn new_copy_to_cast(
    s: &mut GameState,
    card: std::sync::Arc<CardDefinition>,
    caster: PlayerId,
    zone: Zone,
) -> ObjectId {
    let copy = s.new_object(card, caster, zone);
    if let Some(c) = s.object_mut(copy) {
        c.is_copy = true;
        c.controller = caster;
    }
    s.log(msg!(
        "log-copies",
        player = s.player_arg(caster),
        card = s.name_arg(copy)
    ));
    copy
}

/// Rule 707.12: "you may cast the copy", now (608.2g); one that isn't cast
/// ceases to exist.
fn may_cast_copy(
    s: &mut GameState,
    ctx: &ResolutionContext,
    copy: ObjectId,
    caster: PlayerId,
    free: bool,
    less: u32,
) -> Progress {
    s.play_permissions.push(crate::state::PlayPermission {
        source: None,
        player: caster,
        card: copy,
        until: crate::effect::PlayUntil::EndOfTurn,
        granted_on_turn: s.turn.number,
        granted_by: Some(ctx.controller),
        free,
        cast_only: true,
        any_mana: false,
        any_color: false,
        colorless_as_any_color: false,
        extra_generic: Default::default(),
        extra_mana: None,
        extra_generic_unless_targets: None,
        lands_enter_tapped: false,
        permanents_enter_tapped: false,
        exiled_instead_of_graveyard: false,
        life_for_mana_value: false,
        waterbend_for_mana_value: false,
        condition: None,
        group: None,
        group_plays: 1,
        spell_max_mana_value: None,
        library_bottom_instead_of_graveyard: false,
        spells: None,
        generic_reduction: less,
        one_of_each_type: vec![],
        while_resolving: false,
    });
    Progress::Pause {
        player: caster,
        choice: EffectChoice::CastCopy { copy, free },
    }
}
