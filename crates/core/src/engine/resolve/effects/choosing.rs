//! What a player chooses, notes or remembers: colors, types, names, numbers, players,
//! objects and piles.

use super::super::Progress;
use super::super::context::{
    amount, looked_cards, matching, moved, object_ids, per_player, players, searched_libraries,
};
use super::{
    bidding_over, casts_while_searching, fixed_together, guessed, guessed_or_made_piles,
    put_chosen_cards, put_rest, put_rest_searched, queue_follow_ups, reveals_chosen,
    searched_event, secretly_chosen, shuffle_library,
};
use crate::action::GameAction;
use crate::effect::{Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination};
use crate::engine::ask::{Shown, ask};
use crate::engine::asker::Asker;
use crate::engine::{targets, zones};
use crate::error::InvalidAction;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::state::{Decision, EffectChoice, GameState, ResolutionContext};
use crate::target::Together;
use crate::visibility::RevealEnds;
use std::collections::VecDeque;

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(
    s: &mut GameState,
    effect: &Effect,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    match effect {
        Effect::RememberChosen | Effect::Remember(_) => {
            let chosen = match effect {
                Effect::Remember(what) => object_ids(s, ctx, what),
                _ => ctx.last_chosen.clone(),
            };
            // Rule 113.7a: one that has left remembers for the delayed
            // triggered abilities it left behind.
            if let Some(gone) = s.last_known.get_mut(&ctx.source) {
                gone.remembered = chosen.clone();
            }
            if let Some(obj) = s.object_mut(ctx.source) {
                obj.remembered = chosen;
            }
        }
        Effect::ChooseColor => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::Color,
            };
        }
        // Rule 608.2d: "choose left or right".
        Effect::ChooseDirection => {
            use crate::object::Direction;
            queue.push_front(Effect::ChoiceOf(
                [Direction::Left, Direction::Right]
                    .map(Effect::DirectionChosen)
                    .to_vec(),
            ));
        }
        // Rule 607.2d: the source's linked ability reads the last one.
        Effect::DirectionChosen(direction) => {
            if let Some(o) = s.object_mut(ctx.source) {
                o.chosen_direction = Some(*direction);
            }
        }
        // Rules 608.2d / 205.2a: "choose a card type".
        Effect::ChooseCardType => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::CardType,
            };
        }
        // Rules 608.2d / 110.4: "choose a permanent type".
        Effect::ChoosePermanentType => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::PermanentType,
            };
        }
        Effect::ChooseCardTypeAmong(among) => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::CardTypeAmong {
                    among: among.clone(),
                },
            };
        }
        // Rule 608.2d: "for each player, choose friend or foe".
        Effect::ChooseFriendOrFoe { asked } => {
            if *asked == 0 {
                ctx.friends.clear();
                ctx.foes.clear();
            }
            let Some(of) = s.apnap_order().get(*asked).copied() else {
                return Progress::Continue;
            };
            queue.push_front(Effect::ChooseFriendOrFoe { asked: *asked + 1 });
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::FriendOrFoe { of },
            };
        }
        // Rules 608.2d / 105.3: "the color or colors of your choice".
        Effect::ChooseColors => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::Colors,
            };
        }
        // Rule 608.2d: "choose a number between N and M".
        // Rule 607.2e: noted for the source (its linked abilities read it).
        Effect::NoteNumber(n) => {
            let n = amount(s, ctx, n).max(0) as u32;
            ctx.chosen_number = Some(n);
            if let Some(o) = s.object_mut(ctx.source) {
                o.chosen_number = Some(n);
            }
        }
        Effect::NoteCreatureTypeOf(what) => note_creature_type(s, ctx, what),
        // Nobody chooses: `state.rng` picks.
        Effect::ChooseNumberAtRandom { min, max } => {
            let max = (*max).max(*min);
            let n = min + s.rng.number((max - min + 1) as u64) as u32;
            s.log(msg!(
                "log-number-chosen-at-random",
                choice = Arg::Text(n.to_string())
            ));
            ctx.chosen_number = Some(n);
            if let Some(obj) = s.object_mut(ctx.source) {
                obj.chosen_number = Some(n);
            }
        }
        Effect::ChooseNumber { min, max } => {
            let max = max
                .as_ref()
                .map(|max| (amount(s, ctx, max).max(0) as u32).max(*min));
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::Number {
                    min: *min,
                    max,
                    secretly: false,
                },
            };
        }
        // Rules 608.2d / 101.4: each player in turn chooses, seeing none of
        // the numbers already chosen; then all are revealed (701.20a).
        Effect::SecretlyChooseNumbers {
            players: who,
            min,
            max,
            not_chosen_before,
            guess,
            asked,
        } => {
            if *asked == 0 {
                ctx.secret_numbers.clear();
                ctx.guessed_number = None;
            }
            let max = max
                .as_ref()
                .map(|max| (amount(s, ctx, max).max(0) as u32).max(*min));
            // Rule 607.2d: those that haven't been chosen. (They're noted as
            // they're revealed, so a guess is among the same ones.)
            let left: Vec<u32> = match max {
                Some(max) if *not_chosen_before || guess.is_some() => {
                    let before = s
                        .last_known_object(ctx.source)
                        .filter(|_| *not_chosen_before)
                        .map_or(&[][..], |o| &o.numbers_chosen);
                    (*min..=max).filter(|n| !before.contains(n)).collect()
                }
                _ => vec![],
            };
            if let Some(p) = players(s, ctx, *who).get(*asked).copied() {
                if *not_chosen_before && left.is_empty() {
                    return Progress::Continue;
                }
                let mut again = effect.clone();
                if let Effect::SecretlyChooseNumbers { asked, .. } = &mut again {
                    *asked += 1;
                }
                queue.push_front(again);
                let choice = match left[..] {
                    [] => EffectChoice::Number {
                        min: *min,
                        max,
                        secretly: true,
                    },
                    [only] => {
                        secretly_chosen(s, ctx, p, only);
                        return Progress::Continue;
                    }
                    _ => EffectChoice::NumberAmong {
                        among: left,
                        guess: false,
                    },
                };
                return Progress::Pause { player: p, choice };
            }
            // Rule 608.2d: guessed while it's still secret.
            if let Some(guess) = guess
                && ctx.guessed_number.is_none()
                && !left.is_empty()
                && let Some(p) = players(s, ctx, guess.by).first().copied()
            {
                if let [only] = left[..] {
                    guessed(s, ctx, p, only);
                } else {
                    queue.push_front(effect.clone());
                    return Progress::Pause {
                        player: p,
                        choice: EffectChoice::NumberAmong {
                            among: left,
                            guess: true,
                        },
                    };
                }
            }
            for n in &mut ctx.secret_numbers {
                n.revealed = true;
            }
            for n in ctx.secret_numbers.clone() {
                s.log(msg!(
                    "log-reveals-number",
                    player = s.player_arg(n.player),
                    number = n.number
                ));
                if *not_chosen_before
                    && let Some(o) = super::super::source_to_note_on(s, ctx.source)
                {
                    o.numbers_chosen.push(n.number);
                }
            }
            if let (Some(guess), Some(guessed), [chosen, ..]) =
                (guess, ctx.guessed_number, &ctx.secret_numbers[..])
            {
                let right = chosen.number == guessed;
                ctx.chosen_number = Some(chosen.number);
                queue.push_front(if right {
                    guess.right.clone()
                } else {
                    guess.wrong.clone()
                });
            }
        }
        // Rules 608.2d / 101.4: each player in turn chooses, seeing nothing
        // of what was chosen (nothing is noted until all have); then all is
        // revealed (701.20a).
        Effect::SecretlyChooseObjects {
            players: who,
            filters,
        } => {
            let mut choices: Vec<(PlayerId, ObjectId)> = vec![];
            for p in players(s, ctx, *who) {
                let mut bound = ctx.clone();
                bound.that_player = Some(p);
                for filter in filters {
                    let candidates = matching(s, &bound, filter);
                    let chosen = match candidates.as_slice() {
                        [] => continue,
                        [only] => *only,
                        _ => {
                            let question = Decision::EffectChoice {
                                player: p,
                                choice: EffectChoice::ChooseObjects {
                                    candidates: candidates.clone(),
                                    count: 1,
                                    per_type: false,
                                    up_to: false,
                                    together: vec![],
                                    add_to_chosen: false,
                                    counter: None,
                                    counter_removed: false,
                                    chosen_for: crate::state::ChosenFor::Secretly,
                                    wanted: bound.wanted(s, filter, bound.controller),
                                },
                            };
                            let answer = ask(s, question, Shown::Now, |_, answer| match answer {
                                GameAction::ChooseObjects { objects, .. } => {
                                    match objects.as_slice() {
                                        [one] if candidates.contains(one) => Ok(*one),
                                        _ => Err(InvalidAction::InvalidChoice {
                                            reason: msg!(
                                                "errors-choose-exactly-candidates",
                                                count = 1
                                            ),
                                        }),
                                    }
                                }
                                _ => Err(InvalidAction::NoDecisionPending),
                            });
                            let Some(answer) = answer else {
                                return Progress::Continue;
                            };
                            answer
                        }
                    };
                    choices.push((p, chosen));
                }
            }
            ctx.last_chosen.clear();
            for (p, id) in choices {
                s.log(msg!(
                    "log-chooses",
                    player = s.player_arg(p),
                    choice = s.name_arg(id)
                ));
                if !ctx.last_chosen.contains(&id) {
                    ctx.last_chosen.push(id);
                }
            }
        }
        // Rules 608.2d / 101.4: the first of them has opened the bidding.
        Effect::BidLife {
            players: who,
            opening,
            then,
        } => {
            let mut bidders: Vec<PlayerId> = vec![];
            for p in who.iter().flat_map(|w| players(s, ctx, *w)) {
                if !bidders.contains(&p) {
                    bidders.push(p);
                }
            }
            let Some(opener) = bidders.first().copied() else {
                return Progress::Continue;
            };
            let opening = amount(s, ctx, opening).max(0) as u32;
            s.log(msg!(
                "log-bids-life",
                player = s.player_arg(opener),
                life = opening
            ));
            let Some(next) = bidders.get(1).copied() else {
                // Nobody else bids: the high bid stands.
                for e in bidding_over(ctx.that_player, opener, opening, then)
                    .into_iter()
                    .rev()
                {
                    queue.push_front(e);
                }
                return Progress::Continue;
            };
            return Progress::Pause {
                player: next,
                choice: EffectChoice::BidLife {
                    bidders,
                    high: opening,
                    high_bidder: opener,
                    then: then.clone(),
                },
            };
        }
        // Rules 608.2d / 305.6: "the basic land type of your choice".
        Effect::ChooseBasicLandType => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::BasicLandType,
            };
        }
        // Rules 608.2d / 205.3i.
        Effect::ChooseLandType => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::LandType,
            };
        }
        // Rules 608.2d / 205.3j.
        Effect::ChoosePlaneswalkerType => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::PlaneswalkerType,
            };
        }
        Effect::ChooseNonbasicLandType => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::NonbasicLandType,
            };
        }
        Effect::ChooseSecondBasicLandType => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::SecondBasicLandType,
            };
        }
        // A choice made at random (no player makes it), with the game's
        // random number generator.
        Effect::ChooseAtRandom {
            among,
            filter,
            count,
        } => {
            let mut candidates: Vec<ObjectId> = object_ids(s, ctx, among)
                .into_iter()
                .filter(|id| targets::matches_ignoring_zone(s, filter, *id, Asker::of(ctx)))
                .collect();
            let mut chosen = vec![];
            while chosen.len() < *count as usize && !candidates.is_empty() {
                let i = s.rng.below(candidates.len() as u64) as usize;
                chosen.push(candidates.remove(i));
            }
            for id in &chosen {
                s.log(msg!("log-chosen-at-random", card = s.name_arg(*id)));
            }
            ctx.last_chosen = chosen;
        }
        Effect::NoteCreatureType { chosen: false } => {
            queue.push_front(Effect::NoteCreatureType { chosen: true });
            let noted = s
                .last_known_object(ctx.source)
                .map(|o| o.noted_types.clone())
                .unwrap_or_default();
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::CreatureTypeOtherThan { other_than: noted },
            };
        }
        Effect::NoteCreatureType { chosen: true } => {
            if let Some(kind) = ctx.chosen_creature_type.clone()
                && let Some(obj) = super::super::source_to_note_on(s, ctx.source)
            {
                obj.noted_types.push(kind);
            }
        }
        Effect::ChooseCards {
            chooser,
            from,
            filter,
            min,
            max,
            destination,
            rest,
            together,
        } => {
            let Some(chooser) = per_player(s, ctx, *chooser, queue, |p| Effect::ChooseCards {
                chooser: PlayerRef::Specific(p),
                from: from.clone(),
                filter: filter.clone(),
                min: *min,
                max: *max,
                destination: *destination,
                rest: *rest,
                together: together.clone(),
            }) else {
                return Progress::Continue;
            };
            let mut looked = looked_cards(s, ctx, chooser, from);
            let mut libraries = searched_libraries(s, ctx, chooser, from);
            // Rules 701.23 / 101.2: a library the chooser can't search
            // ("players can't search libraries", "can't cause their
            // controller to search their library") is skipped; "then
            // shuffle" still shuffles it.
            let barred: Vec<PlayerId> = libraries
                .iter()
                .copied()
                .filter(|owner| s.cant_search(chooser, *owner, ctx.controller))
                .collect();
            for owner in barred {
                let theirs = s.player(owner).library.clone();
                looked.retain(|id| !theirs.contains(id));
                libraries.retain(|p| *p != owner);
                if *rest == RestDestination::ShuffleLibrary
                    || matches!(from, crate::effect::CardSource::Several(_))
                {
                    shuffle_library(s, owner);
                }
            }
            // Rules 701.20a / 701.20e / 701.23a: the chooser looks at the
            // cards (a library searched, its top cards); another player's
            // hand is revealed to everyone.
            show_looked(s, ctx, chooser, from, &looked);
            let own_library = libraries.contains(&chooser);
            if own_library {
                s.searching = Some(chooser);
            }
            if own_library && casts_while_searching(s, ctx, chooser, &looked, effect, queue) {
                return Progress::Continue;
            }
            // Rule 701.23a: searching a library is an event ("whenever a
            // player searches their library"), even one with no cards.
            for owner in &libraries {
                searched_event(s, chooser, *owner);
            }
            let several = matches!(from, crate::effect::CardSource::Several(_));
            let candidates: Vec<ObjectId> = looked
                .iter()
                .copied()
                .filter(|id| {
                    targets::object_matches(s, filter, *id, Asker::of(ctx).as_player(chooser))
                        // Rules 303.4g / 608.2d: not an Aura with nothing it
                        // could enchant.
                        && (!matches!(
                            destination,
                            CardDestination::Battlefield | CardDestination::BattlefieldTapped
                        ) || zones::could_enter_battlefield(s, *id, chooser))
                })
                .collect();
            if looked.is_empty() && !several {
                s.searching = None;
                if *destination == CardDestination::Stay {
                    // Nothing revealed this way.
                    ctx.last_chosen.clear();
                }
                // Nothing was chosen ("if you do" fails, "that many" is 0).
                moved(s, ctx, vec![]);
                // Rule 701.24e: "then shuffle" shuffles an empty library too.
                if *rest == RestDestination::ShuffleLibrary {
                    for owner in libraries {
                        shuffle_library(s, owner);
                    }
                }
                return Progress::Continue;
            }
            let library_owner = looked
                .first()
                .and_then(|id| s.object(*id))
                .map_or(chooser, |o| o.owner);
            // Rules 107.3 / 608.2h: "choose X cards", "that many cards": a
            // number the text defines caps both bounds, computed now.
            let together = fixed_together(s, ctx, together);
            let cap = together
                .iter()
                .filter_map(|t| match t {
                    Together::AtMost(Amount::Fixed(n)) => Some((*n).max(0) as usize),
                    _ => None,
                })
                .min()
                .unwrap_or(usize::MAX);
            let all = *min == u32::MAX;
            // Rule 107.1c.
            let any_number = *min == 0 && *max == u32::MAX && cap == usize::MAX;
            // Rules 608.2d / 609.3 / 101.4: "a [card] and a [card]": no more
            // than can meet the descriptions together (a largest matching),
            // so there is always an answer.
            let cap = cap.min(crate::engine::targets::most_chosen_together(
                s,
                &together,
                &candidates,
                ctx,
            ));
            let (min, max) = ((*min as usize).min(cap), (*max as usize).min(cap));
            if candidates.is_empty() || max == 0 {
                s.searching = None;
                if *destination == CardDestination::Stay {
                    // Nothing revealed this way.
                    ctx.last_chosen.clear();
                }
                // Nothing was chosen ("if you do" fails, "that many" is 0).
                moved(s, ctx, vec![]);
                let follow = if several {
                    put_rest_searched(s, &libraries, looked, *rest)
                } else {
                    put_rest(s, library_owner, looked, *rest)
                };
                queue_follow_ups(queue, follow, vec![]);
                return Progress::Continue;
            }
            let shuffles = several.then_some(libraries);
            // "All" of them (`min: u32::MAX`), and every candidate fits
            // ("put all [filter] cards revealed this way into your hand"):
            // nothing to decide, unless the order they go on top of a
            // library in is the chooser's.
            let others_ok = together.iter().all(|t| matches!(t, Together::AtMost(_)));
            if all
                && min >= candidates.len()
                && others_ok
                && (*destination != CardDestination::TopOfLibrary || candidates.len() == 1)
            {
                let follow = put_chosen_cards(
                    s,
                    ctx,
                    chooser,
                    candidates,
                    looked,
                    *destination,
                    *rest,
                    shuffles,
                );
                for e in follow.into_iter().rev() {
                    queue.push_front(e);
                }
                return Progress::Continue;
            }
            let reveals = reveals_chosen(destination, filter, &together);
            return Progress::Pause {
                player: chooser,
                choice: EffectChoice::ChooseCards {
                    min,
                    max,
                    candidates,
                    looked,
                    destination: *destination,
                    rest: *rest,
                    together,
                    shuffles,
                    reveals,
                    wanted: ctx.wanted_number(s, filter, chooser, any_number),
                },
            };
        }
        Effect::SeparatePiles {
            from,
            chooser,
            chosen,
            other,
            face_down_pile,
            all_face_down,
            piles,
            at_random,
            add_to_chosen,
            choose_later,
        } => {
            let looked = looked_cards(s, ctx, ctx.controller, from);
            if looked.is_empty() {
                // Rule 700.3d: every pile is empty; a chosen empty pile adds
                // nothing to what was chosen.
                if !*add_to_chosen && !*choose_later && *chosen == CardDestination::Stay {
                    ctx.last_chosen = vec![];
                }
                return Progress::Continue;
            }
            // Rules 701.20a / 700.3: the cards are revealed, so the player
            // choosing a pile sees them; 406.3: with a face-down pile, only
            // the player separating them looks at them.
            let to =
                (*face_down_pile || *all_face_down).then(|| ctx.chooser.unwrap_or(ctx.controller));
            crate::visibility::show(s, &looked, to, RevealEnds::Effect);
            let Some(chooser) = players(s, ctx, *chooser).first().copied() else {
                return Progress::Continue;
            };
            // Rules 700.3 / 608.2d: the controller separates, or the player
            // the effect names ("an opponent separates those cards into two
            // piles": `ChosenBy`).
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::SeparatePiles {
                    cards: looked,
                    chooser,
                    chosen: *chosen,
                    other: *other,
                    face_down_pile: *face_down_pile,
                    all_face_down: *all_face_down,
                    piles: *piles,
                    made: vec![],
                    at_random: *at_random,
                    add_to_chosen: *add_to_chosen,
                    choose_later: *choose_later,
                },
            };
        }
        // Rules 700.3 / 608.2d: the piles are made; the chooser picks one.
        Effect::ChoosePile {
            piles,
            chooser,
            chosen,
            other,
            add_to_chosen,
        } => {
            let piles = [object_ids(s, ctx, &piles[0]), object_ids(s, ctx, &piles[1])];
            let Some(chooser) = players(s, ctx, *chooser).first().copied() else {
                return Progress::Continue;
            };
            if piles.iter().all(Vec::is_empty) {
                // Rule 700.3d: the chosen pile is empty.
                if !*add_to_chosen && *chosen == CardDestination::Stay {
                    ctx.last_chosen = vec![];
                }
                return Progress::Continue;
            }
            // Rule 700.3: its instructions made these piles, if they weren't
            // separated by a choice.
            guessed_or_made_piles(s, ctx, ctx.controller);
            return Progress::Pause {
                player: chooser,
                choice: EffectChoice::ChoosePile {
                    piles: piles.into(),
                    chosen: *chosen,
                    other: *other,
                    add_to_chosen: *add_to_chosen,
                },
            };
        }
        Effect::ChooseObjects {
            chooser,
            filter,
            count,
            add_to_chosen,
            per_type,
            up_to,
            together,
        } => {
            let Some(p) = per_player(s, ctx, *chooser, queue, |p| Effect::ChooseObjects {
                chooser: PlayerRef::Specific(p),
                filter: filter.clone(),
                count: count.clone(),
                add_to_chosen: *add_to_chosen,
                per_type: *per_type,
                up_to: *up_to,
                together: together.clone(),
            }) else {
                return Progress::Continue;
            };
            // Rule 608.2d: a number the text defines, computed now.
            let count = amount(s, ctx, count);
            // Rule 107.1c, unless something else says how many.
            let any_number = *up_to
                && count == i32::MAX
                && !together.iter().any(|t| matches!(t, Together::AtMost(_)));
            let count = &(count.max(0) as u32);
            let mut candidates = matching(s, ctx, filter);
            // Rules 608.2d / 701.21a: chosen to be sacrificed ("sacrifice any
            // number of permanents"), so not one that can't be.
            if chosen_to_be_sacrificed(queue) {
                candidates.retain(|id| !s.cant_be_sacrificed(*id));
            }
            // Rules 608.2e / 101.4: joining what earlier players chose.
            let earlier = if *add_to_chosen {
                ctx.last_chosen.clone()
            } else {
                vec![]
            };
            // Rule 605.3b: a mana ability's choice was named with its
            // activation (checked then); nothing is asked.
            if let Some(named) = &ctx.mana_chosen {
                ctx.last_chosen = earlier;
                for id in named {
                    if candidates.contains(id) && !ctx.last_chosen.contains(id) {
                        ctx.last_chosen.push(*id);
                    }
                }
                return Progress::Continue;
            }
            let together = fixed_together(s, ctx, together);
            // Rules 608.2d / 609.3 / 101.4: "an artifact, a creature, ...
            // and a land": a different object for each description, as many
            // as can be chosen together (a largest matching), no more.
            let capped = (*count as usize).min(crate::engine::targets::most_chosen_together(
                s,
                &together,
                &candidates,
                ctx,
            ));
            // Nothing to decide when every candidate must be chosen (and
            // when none may be): with descriptions to match, when a
            // matching takes every candidate.
            let forced = if *up_to {
                candidates.is_empty()
            } else if !together.is_empty() {
                candidates.is_empty()
                    || (capped == candidates.len()
                        && together
                            .iter()
                            .all(|t| matches!(t, Together::EachMatchesADifferent(_))))
            } else if *per_type {
                crate::card::CardType::PERMANENT_TYPES.iter().all(|ty| {
                    candidates
                        .iter()
                        .filter(|id| s.characteristics_arc(**id).is_some_and(|c| c.has_type(*ty)))
                        .count()
                        <= *count as usize
                })
            } else {
                candidates.len() <= *count as usize
            };
            if forced {
                ctx.last_chosen = earlier;
                for id in candidates {
                    if !ctx.last_chosen.contains(&id) {
                        ctx.last_chosen.push(id);
                    }
                }
                return Progress::Continue;
            }
            let count = capped;
            // Choosing none is no choice (Tangle Wire out of fade counters).
            if count == 0 {
                ctx.last_chosen = earlier;
                return Progress::Continue;
            }
            return Progress::Pause {
                player: p,
                choice: EffectChoice::ChooseObjects {
                    count,
                    candidates,
                    per_type: *per_type,
                    up_to: *up_to,
                    together,
                    add_to_chosen: *add_to_chosen,
                    counter: None,
                    counter_removed: false,
                    chosen_for: crate::state::ChosenFor::Nothing,
                    wanted: ctx.wanted_number(s, filter, ctx.controller, any_number),
                },
            };
        }
        // Rule 608.2d.
        Effect::ChooseOneOf(what) => {
            let candidates: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .map(|id| as_last_seen(s, id, ctx.controller))
                .collect();
            if candidates.len() <= 1 {
                ctx.last_chosen = candidates;
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.controller,
                choice: EffectChoice::ChooseObjects {
                    count: 1,
                    candidates,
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
        // Rule 608.2d: the controller chooses, or the player the effect
        // names (`ChosenBy`: "target player chooses a card name").
        Effect::ChooseCardName(kind) => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::CardName { kind: *kind },
            };
        }
        Effect::ChooseCreatureType => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::CreatureType,
            };
        }
        Effect::ChooseCreatureTypeOtherThan(types) => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::CreatureTypeOtherThan {
                    other_than: types.clone(),
                },
            };
        }
        Effect::ChooseCreatureTypeAmong { among, secretly } => {
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::CreatureTypeAmong {
                    among: among.clone(),
                    secretly: *secretly,
                },
            };
        }
        // Rules 608.2d / 607.2d: with two players there's one opponent to
        // choose, so nobody is asked.
        Effect::ChooseOpponent { secretly } => {
            let by = ctx.controller;
            let chosen = s.players_in_game().find(|p| *p != by);
            if let (Some(chosen), Some(o)) =
                (chosen, super::super::source_to_note_on(s, ctx.source))
            {
                o.chosen_player = Some(chosen);
                o.player_chosen_secretly_by = secretly.then_some(by);
                s.log(if *secretly {
                    msg!("log-secretly-chooses-player", player = s.player_arg(by))
                } else {
                    msg!(
                        "log-chooses",
                        player = s.player_arg(by),
                        choice = s.player_arg(chosen)
                    )
                });
            }
        }
        Effect::RemembersPlayer { what, player } => {
            let player = players(s, ctx, *player).first().copied();
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id) {
                    o.chosen_player = player;
                }
            }
        }
        Effect::NoteManaSpent => {
            // Rule 607.2e.
            let noted = ctx.mana_spent.clone();
            if let Some(o) = s.object_mut(ctx.source) {
                o.noted_mana = noted.first().copied().or(o.noted_mana);
                o.noted_amount = noted;
            }
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Who sees the cards an effect looks at (`CardSource`): another player's
/// hand is revealed (rule 701.20a: "reveals their hand"); anything else
/// the chooser looks at (701.20e: a library searched, 701.23a, or its top
/// cards, 401.5). Public cards need nothing.
fn show_looked(
    s: &mut GameState,
    ctx: &ResolutionContext,
    chooser: PlayerId,
    from: &crate::effect::CardSource,
    looked: &[ObjectId],
) {
    use crate::effect::CardSource;
    match from {
        CardSource::HandOf(who) => {
            let revealed = players(s, ctx, *who).first().is_some_and(|p| *p != chooser);
            let to = if revealed { None } else { Some(chooser) };
            crate::visibility::show(s, looked, to, RevealEnds::Effect);
        }
        CardSource::Several(parts) => {
            for part in parts {
                let cards = looked_cards(s, ctx, chooser, part);
                show_looked(s, ctx, chooser, part, &cards);
            }
        }
        _ => crate::visibility::show(s, looked, Some(chooser), RevealEnds::Effect),
    }
}

/// Rules 400.7 / 608.2h: an object that went from a public zone to a hidden
/// one, where `chooser` can't tell which it is ("one of those cards", once
/// they were shuffled into a library), is the object it was before, as it
/// last existed there. Any other is itself.
fn as_last_seen(s: &GameState, id: ObjectId, chooser: PlayerId) -> ObjectId {
    if s.object(id).is_none() || s.knows(id, chooser) {
        return id;
    }
    s.object(id)
        .and_then(|o| o.former_id())
        .filter(|before| s.last_known.contains_key(before))
        .unwrap_or(id)
}

/// Whether the objects being chosen are chosen to be sacrificed: the first
/// instruction in `queue` after the choosing sacrifices them, by the name
/// this choice, or another right after it, gives them.
fn chosen_to_be_sacrificed(queue: &VecDeque<Effect>) -> bool {
    let mut names = vec![];
    for next in queue {
        match next {
            Effect::ChooseObjects { .. } | Effect::StartNaming => {}
            Effect::Name(name) | Effect::JoinName(name) => names.push(*name),
            // Another choice with its name (`Effect::named`).
            Effect::Sequence(parts)
                if let [Effect::StartNaming, Effect::ChooseObjects { .. }, named] = &parts[..] =>
            {
                if let Effect::Name(name) | Effect::JoinName(name) = named {
                    names.push(*name);
                }
            }
            Effect::Sacrifice { what, .. } => {
                return match what {
                    Objects::LastChosen => true,
                    Objects::Called(name) => names.contains(name),
                    _ => false,
                };
            }
            _ => return false,
        }
    }
    false
}

/// Rules 607.2e / 205.3m: the controller notes for the source one of the
/// creature types of the object that hasn't been noted for it (no question
/// with only one, 608.2d).
fn note_creature_type(s: &mut GameState, ctx: &ResolutionContext, what: &Objects) {
    let of = object_ids(s, ctx, what).first().copied();
    let Some(card) = of.and_then(|id| {
        s.characteristics_arc(id)
            .or_else(|| s.last_known.get(&id).map(|o| o.card.clone()))
    }) else {
        return;
    };
    let noted = super::super::source_to_note_on(s, ctx.source)
        .map(|o| o.noted_types.clone())
        .unwrap_or_default();
    let among: Vec<String> = super::super::context::creature_types(&card)
        .into_iter()
        .filter(|t| !noted.iter().any(|n| n == t))
        .map(str::to_string)
        .collect();
    let chosen = match among.as_slice() {
        [] => return,
        [only] => Some(only.clone()),
        _ => {
            let question = Decision::EffectChoice {
                player: ctx.controller,
                choice: EffectChoice::CreatureTypeAmong {
                    among: among.clone(),
                    secretly: false,
                },
            };
            ask(s, question, Shown::Now, |_, answer| {
                super::super::choices::type_named_among(&among, answer)
            })
        }
    };
    let Some(ty) = chosen else { return };
    s.log(msg!(
        "log-chooses",
        player = s.player_arg(ctx.controller),
        choice = Arg::subtype(ty.clone())
    ));
    if let Some(o) = super::super::source_to_note_on(s, ctx.source) {
        o.noted_types.push(ty);
    }
}
