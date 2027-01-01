//! Tokens and emblems created.

use super::super::Progress;
use super::super::context::{amount, moved, object_ids, players};
use super::{apply_optional, optional_replacement, originals_to_copy};
use crate::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use crate::action::GameAction;
use crate::card::CardDefinition;
use crate::effect::{Amount, Effect, EntersAttachedTo, Objects, PlayerRef};
use crate::engine::ask::{Shown, ask};
use crate::engine::asker::Asker;
use crate::engine::{targets, zones};
use crate::error::InvalidAction;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::{Decision, EffectChoice, GameState, ResolutionContext};
use crate::target::{ObjectFilter, Target};
use std::collections::VecDeque;

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(
    s: &mut GameState,
    effect: &Effect,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    match effect {
        Effect::CreateNamedToken { .. }
        | Effect::CreateTokens { .. }
        | Effect::CreateSizedTokens { .. }
        | Effect::CreateTokenCopies { .. } => {
            let batches = token_batches(s, ctx, effect, 0).unwrap_or_default();
            let progress = create_token_batches(s, ctx, batches, &[]);
            // Rule 702.128b: those a resolving embalm ability creates are
            // embalmed (before a copy choice they make as they enter is
            // answered).
            if matches!(effect, Effect::CreateTokenCopies { .. })
                && matches!(progress, Progress::Continue)
                && crate::mechanics::embalm::resolving_embalm(s, ctx)
            {
                for id in ctx.last_moved.clone() {
                    if let Some(o) = s.object_mut(id) {
                        o.embalmed = true;
                    }
                }
            }
            return progress;
        }
        // Rules 111.1 / 701.7a: "create an A token, a B token, and a C
        // token" creates them all at once.
        Effect::CreateTogether(parts) => {
            let parts: Vec<_> = parts.iter().map(Effect::named_part).collect();
            let batches = parts
                .iter()
                .enumerate()
                .flat_map(|(i, (part, _))| token_batches(s, ctx, part, i).unwrap_or_default())
                .collect();
            let names: Vec<(usize, &Effect)> = parts
                .iter()
                .enumerate()
                .filter_map(|(i, (_, name))| Some((i, (*name)?)))
                .collect();
            return create_token_batches(s, ctx, batches, &names);
        }
        Effect::CreateTokenWithTriggeredAbilitiesOf { token, of } => {
            // Rules 111.4 / 707.2: part of what defines the token.
            let mut token = (**token).clone();
            for what in of {
                for id in object_ids(s, ctx, what) {
                    let card = s.object(id).filter(|o| !o.is_on_battlefield());
                    token.abilities.extend(
                        card.iter()
                            .flat_map(|o| o.card.abilities.iter())
                            .filter(|a| matches!(a, crate::ability::Ability::Triggered(_)))
                            .cloned(),
                    );
                }
            }
            queue.push_front(Effect::create_tokens(token, 1));
        }
        Effect::CreateEmblem { abilities, player } => {
            // Rule 114.2: owned and controlled by the player who gets it.
            for p in players(s, ctx, *player) {
                let emblem = zones::create_emblem(s, p, crate::object::EMBLEM, abilities.clone());
                // "Choose a creature type. You get an emblem with '... of the
                // chosen type ...'": the emblem's abilities (rule 114.4) refer
                // to the choice made by the effect that created it (607.2d):
                // the resolving ability's own choice, which outlives a source
                // that left (113.7a), else its source's.
                let source = s.last_known_object(ctx.source);
                let ty = ctx
                    .chosen_creature_type
                    .clone()
                    .or_else(|| source.and_then(|o| o.chosen_creature_type.clone()));
                let name = ctx
                    .chosen_name
                    .clone()
                    .or_else(|| source.and_then(|o| o.chosen_name.clone()));
                let color = ctx
                    .chosen_color
                    .or_else(|| source.and_then(|o| o.chosen_color));
                let card_type = source.and_then(|o| o.chosen_card_type);
                if let Some(e) = s.object_mut(emblem) {
                    e.chosen_creature_type = ty;
                    e.chosen_color = color;
                    e.chosen_name = name;
                    e.chosen_card_type = card_type;
                    e.emblem_from = Some(ctx.source);
                }
            }
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rule 701.7a: creates tokens; replacement effects (614.1a) may multiply
/// them. Rule 616.1g: creating a token contains its entering the
/// battlefield, so these apply before any that modify how it enters.
/// Rule 707.2: what a token that's a copy of `id` is created as: the
/// object's copiable values (its `card`, 707.3 for a copy of a copy), as a
/// token (111.5). `None` if the object doesn't exist and has no last known information (111.12).
fn token_copy_of(s: &GameState, id: ObjectId, look_back: bool) -> Option<CardDefinition> {
    // Rules 608.2h / 111.12: an object that has left the battlefield is
    // copied as it last existed there; `look_back`: also when the id is now
    // the card it became (400.7), for "this" and the triggering event's
    // object (603.10a).
    let original = if look_back {
        s.last_known_object(id)?
    } else {
        s.object(id)
            .or_else(|| s.last_known.get(&id).map(|o| &**o))?
    };
    // Rules 707.2 / 708.2: its copiable values (the face-down ones, face
    // down).
    let mut token = (*original.copiable_values()).clone();
    token.is_token = true;
    Some(token)
}

/// Tokens of one kind that an instruction has a player create, and how they
/// enter (what the instruction says besides their characteristics).
#[derive(Clone, PartialEq)]
struct TokenBatch {
    token: CardDefinition,
    /// The player who creates them, their owner (rule 111.2).
    player: PlayerId,
    /// The player they're created under the control of: that player, unless
    /// an effect gives them to another (616.1b).
    under: PlayerId,
    count: u32,
    enter: TokensEnter,
    /// Rules 303.4f / 702.5d: the object or player they enter attached to.
    attach: Option<Target>,
    /// Rule 707.2: the object they're created as copies of
    /// (`Objects::CopiedBy`).
    copy_of: Option<ObjectId>,
    /// Which part of `Effect::CreateTogether` creates them.
    part: usize,
}

/// How the tokens an instruction creates enter: tapped (rule 110.5b) and
/// with these counters (122.6a, and 707.9e: those of the copy effect they
/// were created as).
#[derive(Clone, Default, PartialEq)]
struct TokensEnter {
    tapped: bool,
    counters: Vec<(CounterKind, u32)>,
}

/// A player's answer about an optional replacement effect (rule 614.1a).
struct OptionalAnswer {
    /// The effect: its source and the number of its ability.
    effect: (ObjectId, usize),
    /// 0 for not applied, else the way it's applied (from 1).
    way: usize,
    /// The object chosen for it (`Instead::CreateCopiesOfChosen`).
    chosen: Option<ObjectId>,
}

/// Creates these tokens, all of them at once, after asking about the
/// optional replacement effects that would apply to their creation (rule
/// 614.1a, `Instead::Optional`). `names`: what `Effect::CreateTogether`
/// calls the tokens a part of it created.
fn create_token_batches(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    batches: Vec<TokenBatch>,
    names: &[(usize, &Effect)],
) -> Progress {
    let mut batches = batches;
    for batch in batches.iter_mut().filter(|b| b.count > 0) {
        batch.under = created_under(s, batch);
    }
    let mut answers: Vec<OptionalAnswer> = vec![];
    for batch in batches.iter().filter(|b| b.count > 0) {
        for (source, ability, controller) in optional_token_replacements(s, batch) {
            if answers.iter().any(|a| a.effect == (source, ability)) {
                continue;
            }
            let Some(way) = apply_optional(s, controller, source, ability) else {
                return Progress::Continue;
            };
            let mut chosen = None;
            if way > 0
                && let Some(among) = copies_of_chosen(s, source, ability, way)
            {
                chosen = choose_for_replacement(s, controller, source, &among);
                if chosen.is_none() {
                    return Progress::Continue;
                }
            }
            answers.push(OptionalAnswer {
                effect: (source, ability),
                way,
                chosen,
            });
        }
    }
    // Rule 701.7a: what one player creates by this instruction is one
    // event, whatever kinds of tokens it is.
    let mut events: Vec<((PlayerId, PlayerId), Vec<TokenBatch>)> = vec![];
    for mut batch in batches {
        // Rule 201.5a: an ability of the token naming this object names it
        // alone, on a copy of the token too.
        for ability in batch.token.abilities.iter_mut() {
            if let Ability::Static(StaticAbility::CharacteristicPowerToughness {
                power,
                toughness,
            }) = ability
            {
                power.bind_creator(ctx.source);
                toughness.bind_creator(ctx.source);
            }
        }
        let whose = (batch.player, batch.under);
        match events.iter_mut().find(|(w, _)| *w == whose) {
            Some((_, event)) => event.push(batch),
            None => events.push((whose, vec![batch])),
        }
    }
    let mut created: Vec<TokenBatch> = vec![];
    for (whose, event) in events {
        created.extend(tokens_created_instead(s, event, whose, &answers));
    }
    // Rules 111.1 / 603.6a / 614.12: one instruction creates its tokens at
    // once, for whichever players and attached to whichever objects: each
    // sees the others enter, and "the next time one or more ... enter" is
    // that one event for all of them.
    let together =
        created.iter().map(|b| b.count).sum::<u32>() > 1 && s.simultaneous_entries.is_none();
    if together {
        s.simultaneous_entries = Some(vec![]);
    }
    // Each token, and which part of the instruction it's from.
    let mut made: Vec<(ObjectId, usize)> = vec![];
    for batch in created {
        let ids = put_tokens(s, &batch);
        if let Some(original) = batch.copy_of {
            ctx.copied.extend(ids.iter().map(|id| (*id, original)));
        }
        made.extend(ids.into_iter().map(|id| (id, batch.part)));
    }
    if together {
        zones::finish_simultaneous_entries(s);
    }
    // Rule 111.1: each remembers the object whose spell or ability made it.
    for (id, _) in &made {
        if let Some(o) = s.object_mut(*id) {
            o.created_by = Some(ctx.source);
        }
    }
    for (part, name) in names {
        let of_part = made.iter().filter(|(_, p)| p == part).map(|(id, _)| *id);
        ctx.start_naming();
        moved(s, ctx, of_part.collect());
        ctx.name_done(name);
    }
    if !names.is_empty() {
        ctx.start_naming();
    }
    moved(s, ctx, made.into_iter().map(|(id, _)| id).collect());
    Progress::Continue
}

/// The tokens that `effect`, an instruction to create tokens, would have
/// players create, numbered as part `part` of what's created at once;
/// `None` if it's no such instruction.
fn token_batches(
    s: &mut GameState,
    ctx: &ResolutionContext,
    effect: &Effect,
    part: usize,
) -> Option<Vec<TokenBatch>> {
    // For each player, tokens of one kind.
    let each = |s: &GameState,
                player: PlayerRef,
                count: &Amount,
                token: CardDefinition,
                enter: TokensEnter| {
        let count = amount(s, ctx, count).max(0) as u32;
        players(s, ctx, player)
            .into_iter()
            .map(|player| TokenBatch {
                token: token.clone(),
                player,
                under: player,
                count,
                enter: enter.clone(),
                attach: None,
                copy_of: None,
                part,
            })
            .collect::<Vec<_>>()
    };
    Some(match effect {
        Effect::CreateNamedToken {
            player,
            card,
            count,
        } => {
            // Rule 111.11: the named card's characteristics, from the
            // game's card table.
            let Some(named) = s.definition(card) else {
                return Some(vec![]);
            };
            let mut token = (*named).clone();
            token.is_token = true;
            each(s, *player, count, token, TokensEnter::default())
        }
        Effect::CreateTokens {
            player,
            token,
            count,
            tapped,
            counters,
            attached_to,
        } => {
            // Rules 122.6a / 608.2h: the counters they enter with, computed
            // now; a kind with none isn't put on them (incubate 0).
            let with: Vec<(CounterKind, u32)> = counters
                .iter()
                .map(|(kind, n)| (kind.clone(), amount(s, ctx, n).max(0) as u32))
                .filter(|(_, n)| *n > 0)
                .collect();
            let enter = TokensEnter {
                tapped: *tapped,
                counters: with,
            };
            let batches = each(s, *player, count, (**token).clone(), enter);
            // Rule 303.4f: "create a [Role] token attached to [object]":
            // the effect names what each enchants, so nobody chooses; the
            // tokens for every object are created at once (111.1).
            match attached_to {
                None => batches,
                Some(on) => {
                    let hosts: Vec<Target> = match on {
                        EntersAttachedTo::Object(on) => object_ids(s, ctx, on)
                            .into_iter()
                            .map(Target::Object)
                            .collect(),
                        EntersAttachedTo::Player(who) => players(s, ctx, *who)
                            .into_iter()
                            .map(Target::Player)
                            .collect(),
                    };
                    let to_each = |batch: TokenBatch| {
                        hosts.iter().map(move |host| TokenBatch {
                            attach: Some(*host),
                            ..batch.clone()
                        })
                    };
                    batches.into_iter().flat_map(to_each).collect()
                }
            }
        }
        Effect::CreateSizedTokens {
            player,
            token,
            count,
            size,
            toughness,
            of_chosen_color_and_type,
            tapped,
        } => {
            let mut token = (**token).clone();
            // Rules 607.2d / 113.7a: as chosen for the source, as it is or
            // last existed; nothing chosen gives it none (a copy that
            // didn't enter as one). Rule 111.4: named by its type.
            if *of_chosen_color_and_type && let Some(o) = s.last_known_object(ctx.source) {
                token.colors = o.chosen_color.into_iter().collect();
                if let Some(t) = &o.chosen_creature_type {
                    token.subtypes = vec![t.clone()];
                    token.name = crate::card::token_name(t, &token.subtypes);
                }
            }
            match toughness {
                // Rules 111.4 / 107.1b: each number as computed.
                Some(t) => {
                    token.power = Some(amount(s, ctx, size));
                    token.toughness = Some(amount(s, ctx, t));
                }
                None => {
                    let x = amount(s, ctx, size).max(0);
                    token.power = Some(x);
                    token.toughness = Some(x);
                }
            }
            // Rules 111.2 / 110.5b: the player who creates a token owns it;
            // "create a tapped X/X ...".
            let enter = TokensEnter {
                tapped: *tapped,
                counters: vec![],
            };
            each(s, *player, count, token, enter)
        }
        Effect::CreateTokenCopies {
            of,
            count,
            extra,
            extra_subtypes,
            player,
            except,
            tapped,
            attached_to,
        } => {
            let mut except = except.clone();
            except.add_subtypes.extend(extra_subtypes.iter().cloned());
            let except = &except;
            // Rule 303.4f: the objects the effect names for the copies to
            // enter attached to.
            let hosts: Vec<Option<ObjectId>> = match attached_to {
                None => vec![None],
                Some(on) => {
                    // Rules 303.4i / 301.5e: "attached to that creature" once
                    // it's gone is attached to nothing defined; "for each
                    // [object]" with none creates none.
                    let each = matches!(on, Objects::Matching(_));
                    let on = object_ids(s, ctx, on);
                    let undefined = (on.is_empty() && !each).then_some(ObjectId(u32::MAX));
                    on.into_iter().chain(undefined).map(Some).collect()
                }
            };
            // Rules 707.1 / 707.2: a copy has the original's copiable values
            // (707.2a: its color with them), taken now, so later changes to
            // the original don't reach it (707.2b); 707.3: a copy of a copy
            // gets the copied values (`card` already holds them); 111.5 /
            // 707.9 / 707.9a: except as the effect modifies them, abilities
            // it adds included.
            let n = amount(s, ctx, count).max(0) as u32;
            let except = &except.computed(|a| amount(s, ctx, a));
            let mut batches = vec![];
            let embalmed = crate::mechanics::embalm::resolving_embalm(s, ctx);
            let originals = originals_to_copy(s, ctx, of);
            for (id, look_back) in originals {
                // Rule 111.12: a copy of an object that no longer exists
                // creates no token (unless last known information is used).
                let Some(mut token) = token_copy_of(s, id, look_back) else {
                    continue;
                };
                token.abilities.extend(extra.iter().cloned());
                let own = token.clone();
                // Rule 707.9b: the exceptions modify the copied values;
                // 707.9e-f: the token enters with the additional counters
                // the copy effect gives it (122.6a).
                let types = |c: &CardDefinition| zones::token_types_as(s, ctx.controller, c);
                let mut counters = zones::copy_with_exceptions(&mut token, &own, except, &types);
                // Rule 702.128b: a token a resolving embalm ability creates
                // is embalmed.
                counters.extend(zones::conditional_exceptions(
                    s,
                    &mut token,
                    &own,
                    except,
                    (id, ctx.source, ctx.controller),
                    embalmed,
                    &types,
                ));
                let creators = match player {
                    // "For each creature token, its controller creates a
                    // token that's a copy of it".
                    Some(PlayerRef::ItsController) if ctx.affected.is_none() => s
                        .last_known_object(id)
                        .map(|o| o.controller)
                        .into_iter()
                        .collect(),
                    Some(who) => players(s, ctx, *who),
                    None => vec![ctx.controller],
                };
                // Rules 707.9e / 608.2h: "enters with N counters", N now.
                let entering: Vec<(CounterKind, u32)> = except
                    .enters_with
                    .iter()
                    .map(|(k, a)| (k.clone(), amount(s, ctx, a).max(0) as u32))
                    .filter(|(_, n)| *n > 0)
                    .collect();
                for p in creators {
                    let mut counters = counters.clone();
                    counters.extend(entering.iter().cloned());
                    counters.extend(zones::copied_object_counters(s, except, id, ctx.source, p));
                    batches.extend(hosts.iter().map(|host| TokenBatch {
                        token: token.clone(),
                        player: p,
                        under: p,
                        count: n,
                        enter: TokensEnter {
                            tapped: *tapped,
                            counters: counters.clone(),
                        },
                        attach: host.map(Target::Object),
                        copy_of: Some(id),
                        part,
                    }));
                }
            }
            batches
        }
        _ => return None,
    })
}

/// The optional replacement effects (`Instead::Optional`) that would apply
/// to `player` creating `token`s (rule 614.1a), with their source, ability
/// number and controller (who chooses).
type OptionalReplacement = (ObjectId, usize, PlayerId);

fn optional_token_replacements(s: &GameState, batch: &TokenBatch) -> Vec<OptionalReplacement> {
    crate::engine::replacement::static_replacements(s, None, |e| {
        matches!(e, ProposedEvent::TokensCreated { .. })
    })
    .into_iter()
    .filter_map(|(src, index, st)| {
        let StaticAbility::Replace {
            event: ProposedEvent::TokensCreated { by, what },
            instead: Instead::Optional(inner),
        } = st
        else {
            return None;
        };
        // Rule 614.1a: a choice of ways applies if one of them would.
        let ways: Vec<&Instead> = match &*inner {
            Instead::OneOf(ways) => ways.iter().collect(),
            one => vec![one],
        };
        let applies = token_replacement_applies(s, src, &by, what.as_ref(), batch)
            && ways
                .iter()
                .any(|w| token_replacement_kind(s, src, w, None).is_some());
        applies.then_some((src.id, index, src.controller))
    })
    .collect()
}

/// The objects `Instead::CreateCopiesOfChosen` lets its controller choose
/// among, when that's the way the optional replacement effect is applied.
fn copies_of_chosen(
    s: &GameState,
    source: ObjectId,
    ability: usize,
    way: usize,
) -> Option<ObjectFilter> {
    let instead = match optional_replacement(s, source, ability)? {
        Instead::OneOf(ways) => ways.into_iter().nth(way - 1)?,
        one => one,
    };
    match instead {
        Instead::CreateCopiesOfChosen(among) => Some(among),
        _ => None,
    }
}

/// Rules 614.1a / 609.3: the object `player` chooses (it isn't targeted) as
/// they apply the replacement effect of `source`; `None` when that's still
/// to be answered.
fn choose_for_replacement(
    s: &mut GameState,
    player: PlayerId,
    source: ObjectId,
    among: &ObjectFilter,
) -> Option<ObjectId> {
    let ctx = ResolutionContext::new(player, source);
    let candidates = object_ids(s, &ctx, &Objects::Matching(among.clone()));
    if let [only] = candidates.as_slice() {
        return Some(*only);
    }
    let choice = EffectChoice::ChooseObjects {
        candidates: candidates.clone(),
        count: 1,
        per_type: false,
        up_to: false,
        together: vec![],
        add_to_chosen: false,
        counter: None,
        counter_removed: false,
        chosen_for: crate::state::ChosenFor::Nothing,
        wanted: ctx.wanted(s, among, player),
    };
    ask(
        s,
        Decision::EffectChoice { player, choice },
        Shown::Now,
        |_, answer| match answer {
            GameAction::ChooseObjects { objects, .. } => match objects.as_slice() {
                [one] if candidates.contains(one) => Ok(*one),
                _ => Err(InvalidAction::InvalidChoice {
                    reason: msg!("errors-choose-exactly-candidates", count = 1),
                }),
            },
            _ => Err(InvalidAction::NoDecisionPending),
        },
    )
}

/// Whether a "tokens created" replacement of `src` applies to the creation
/// of `batch` (the filter matched against the tokens as the effect would
/// create them, rule 111.4, owned by the player creating them, 111.2).
fn token_replacement_applies(
    s: &GameState,
    src: &crate::object::GameObject,
    by: &crate::ability::Who,
    what: Option<&crate::target::ObjectFilter>,
    batch: &TokenBatch,
) -> bool {
    GameState::who_ok(*by, batch.under, src.controller)
        && what.is_none_or(|f| {
            let asker = Asker::new(src.controller, Some(src.id));
            targets::matches_token_created(s, f, &batch.token, batch.player, batch.under, asker)
        })
}

/// Rule 616.1b: whose control the tokens of `batch` are created under, once
/// the effects changing that ("each token that would be created under an
/// opponent's control is created under your control instead") have applied:
/// before any other that would change their creation, which then sees their
/// new controller. Among several, the player whose control they would be
/// created under chooses, and each applies once (614.5).
fn created_under(s: &mut GameState, batch: &TokenBatch) -> PlayerId {
    use crate::engine::replacement::{self, Applicable, EffectId};
    let taken = |s: &GameState, batch: &TokenBatch| -> Vec<Applicable<PlayerId>> {
        replacement::static_replacements(s, None, |e| {
            matches!(e, ProposedEvent::TokensCreated { .. })
        })
        .into_iter()
        .filter_map(|(src, index, st)| {
            let StaticAbility::Replace {
                event: ProposedEvent::TokensCreated { by, what },
                instead: Instead::EntersUnderYourControl,
            } = st
            else {
                return None;
            };
            let to = src.controller;
            let applies =
                to != batch.under && token_replacement_applies(s, src, &by, what.as_ref(), batch);
            applies.then(|| {
                let label = msg!(
                    "replacement-label-enters-under-control",
                    player = s.player_arg(to)
                );
                Applicable::new(EffectId::Static(src.id, index), src.timestamp, label, to)
            })
        })
        .collect()
    };
    let mut to = batch.clone();
    replacement::apply_all(
        s,
        &mut to,
        batch.player,
        Target::Player(batch.player),
        |s, batch| creation_event(s, batch.player, std::slice::from_ref(batch)),
        taken,
        |s, batch, to| {
            s.log(msg!(
                "log-enters-under-control",
                card = Arg::name(batch.token.name.clone()),
                player = s.player_arg(to)
            ));
            batch.under = to;
        },
    );
    to.under
}

/// "[Player] creates [two Treasure and one Food] tokens", as a choice of
/// replacement effects' order shows it.
fn creation_event(s: &GameState, player: PlayerId, event: &[TokenBatch]) -> crate::i18n::Message {
    let mut kinds: Vec<(&CardDefinition, u32)> = vec![];
    for b in event {
        match kinds.iter_mut().find(|(t, _)| t.name == b.token.name) {
            Some((_, count)) => *count += b.count,
            None => kinds.push((&b.token, b.count)),
        }
    }
    let kinds: Vec<Arg> = kinds
        .into_iter()
        .map(|(token, count)| {
            msg!(
                "replacement-token-count",
                count = count,
                token = crate::i18n::token_kind(token)
            )
            .into()
        })
        .collect();
    msg!(
        "replacement-event-tokens",
        player = s.player_arg(player),
        tokens = crate::engine::log::and_list(kinds)
    )
}

/// How a replacement effect modifies token creation (rules 614.1a, 701.7):
/// "twice / three times that many", "that many plus N", "that many [other
/// tokens]", "that many copies of [object]", "those tokens plus [a token]"
/// or "plus that many [tokens]", "one of each".
enum TokenModifier {
    Times(u32),
    Plus(i32),
    Replace(Box<CardDefinition>),
    AlsoCreate(Box<CardDefinition>),
    AlsoCreateThatMany(Box<CardDefinition>),
    OneOfEach(Vec<CardDefinition>),
}

/// The modification `instead` makes to token creation for `src`, if it's
/// one that applies to it now (a copy of an object that doesn't exist
/// doesn't). `chosen`: the object chosen for it, once it is.
fn token_replacement_kind(
    s: &GameState,
    src: &crate::object::GameObject,
    instead: &Instead,
    chosen: Option<ObjectId>,
) -> Option<TokenModifier> {
    Some(match instead {
        Instead::Double => TokenModifier::Times(2),
        // Rule 614.1a: "three times that many of those tokens".
        Instead::Triple => TokenModifier::Times(3),
        // Rule 614.1a: "that many plus N".
        Instead::Plus(_) => TokenModifier::Plus(
            instead
                .clone()
                .evaluated(s, src.controller, src.id)
                .plus_n(),
        ),
        Instead::CreateTokens(def) => TokenModifier::Replace(def.clone()),
        Instead::AlsoCreateToken(def) => TokenModifier::AlsoCreate(def.clone()),
        Instead::AlsoCreateThatMany(def) => TokenModifier::AlsoCreateThatMany(def.clone()),
        Instead::CreateOneOfEach(defs) => TokenModifier::OneOfEach(defs.clone()),
        // Rules 614.1a / 707.2: copies of the object, as it is now.
        Instead::CreateTokenCopies(of) => {
            let ctx = ResolutionContext::new(src.controller, src.id);
            let id = object_ids(s, &ctx, of).first().copied()?;
            TokenModifier::Replace(Box::new(token_copy_of(s, id, false)?))
        }
        // "[...] choose [an object] and create that many tokens that are
        // copies of [it]": with none to choose, it can't be applied.
        Instead::CreateCopiesOfChosen(among) => {
            let ctx = ResolutionContext::new(src.controller, src.id);
            let id = chosen.or_else(|| {
                object_ids(s, &ctx, &Objects::Matching(among.clone()))
                    .first()
                    .copied()
            })?;
            TokenModifier::Replace(Box::new(token_copy_of(s, id, false)?))
        }
        _ => return None,
    })
}

/// The tokens created once the replacement effects that apply have changed
/// the creation of `event`, what one player would create by one instruction
/// under one player's control (`whose`: the two of them).
/// `answers`: the optional ones, and the way each is applied (0 for not).
fn tokens_created_instead(
    s: &mut GameState,
    mut event: Vec<TokenBatch>,
    whose: (PlayerId, PlayerId),
    answers: &[OptionalAnswer],
) -> Vec<TokenBatch> {
    // Rules 701.7 / 701.7b: creating tokens; replacement effects apply
    // before the token exists and any continuous effect applies to it
    // (614.1a: "it creates twice that many of those tokens instead", or
    // "that many [other tokens] are created instead"). The event is every
    // kind of token it would create ("those tokens plus a Frog": 111.1,
    // created at once), each modified by an effect whose filter it matches.
    // Rule 614.1a, and the rulings on "those tokens plus ..." and "that
    // many ... instead": what the instruction says besides the tokens'
    // characteristics (tapped, attached, with counters) is true of those
    // an effect creates in their place or along with them.
    let (player, under) = whose;
    // Which of the event's kinds of tokens a "tokens created" effect's
    // filter matches (rule 111.4: as the effect would create them).
    let kind_matches = |s: &GameState,
                        src: (ObjectId, PlayerId),
                        what: Option<&crate::target::ObjectFilter>,
                        token: &CardDefinition| {
        what.is_none_or(|f| {
            let asker = Asker::new(src.1, Some(src.0));
            targets::matches_token_created(s, f, token, player, under, asker)
        })
    };
    crate::engine::replacement::apply_all(
        s,
        &mut event,
        under,
        crate::target::Target::Player(player),
        |s, event| creation_event(s, player, event),
        |s, event| {
            if event.iter().all(|b| b.count == 0) {
                return vec![];
            }
            crate::engine::replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::TokensCreated { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| {
                let StaticAbility::Replace {
                    event: ProposedEvent::TokensCreated { by, what },
                    instead,
                } = st
                else {
                    return None;
                };
                let applies = GameState::who_ok(by, under, src.controller)
                    && event.iter().any(|b| {
                        let asker = (src.id, src.controller);
                        b.count > 0 && kind_matches(s, asker, what.as_ref(), &b.token)
                    });
                if !applies {
                    return None;
                }
                let mut chosen = None;
                let instead = match instead {
                    // Rule 614.1a: "you may": applied only if its
                    // controller chose to (asked before the event).
                    Instead::Optional(inner) => {
                        let answer = answers
                            .iter()
                            .find(|a| a.effect == (src.id, index) && a.way > 0)?;
                        chosen = answer.chosen;
                        match *inner {
                            // Rule 614.1a: the way chosen.
                            Instead::OneOf(ways) => ways.into_iter().nth(answer.way - 1)?,
                            inner => inner,
                        }
                    }
                    other => other,
                };
                let kind = token_replacement_kind(s, src, &instead, chosen)?;
                Some(crate::engine::replacement::Applicable::of_static(
                    src,
                    index,
                    (kind, what, (src.id, src.controller)),
                ))
            })
            .collect()
        },
        |s, event, (kind, what, src)| {
            let matching = |b: &TokenBatch| kind_matches(s, src, what.as_ref(), &b.token);
            match kind {
                TokenModifier::Times(n) => {
                    for b in event.iter_mut().filter(|b| matching(b)) {
                        b.count *= n;
                    }
                }
                // Of each kind, however many batches it's in.
                TokenModifier::Plus(n) => {
                    let mut kinds: Vec<CardDefinition> = vec![];
                    for b in event.iter_mut().filter(|b| b.count > 0 && matching(b)) {
                        if !kinds.contains(&b.token) {
                            kinds.push(b.token.clone());
                            b.count = (b.count as i32 + n).max(0) as u32;
                        }
                    }
                }
                // "That many [other tokens]": as many as those it replaces.
                TokenModifier::Replace(def) => {
                    for b in event.iter_mut().filter(|b| matching(b)) {
                        b.token = (*def).clone();
                    }
                }
                // Rule 614.1a: "those tokens plus [a token] are created
                // instead" (111.1: all of them at once; 614.5: this effect
                // doesn't apply again to the added one).
                TokenModifier::AlsoCreate(def) => {
                    let those = event.iter().find(|b| b.count > 0 && matching(b));
                    let plus = those.map(|b| TokenBatch {
                        token: *def,
                        count: 1,
                        ..b.clone()
                    });
                    event.extend(plus);
                }
                // "Those tokens plus that many [other tokens]".
                TokenModifier::AlsoCreateThatMany(def) => {
                    let plus: Vec<TokenBatch> = event
                        .iter()
                        .filter(|b| matching(b))
                        .map(|b| TokenBatch {
                            token: (*def).clone(),
                            ..b.clone()
                        })
                        .collect();
                    event.extend(plus);
                }
                // "Instead create one of each": for each one it replaces.
                TokenModifier::OneOfEach(defs) => {
                    let (those, others) = std::mem::take(event).into_iter().partition(matching);
                    let those: Vec<TokenBatch> = those;
                    *event = others;
                    for b in those {
                        event.extend(defs.iter().map(|def| TokenBatch {
                            token: def.clone(),
                            ..b.clone()
                        }));
                    }
                }
            }
        },
    );
    event
}

/// Puts the tokens of `batch` onto the battlefield.
fn put_tokens(s: &mut GameState, batch: &TokenBatch) -> Vec<ObjectId> {
    let TokenBatch { token, .. } = batch;
    // Rule 111.2: who creates them, and whose control they enter under.
    let whose = (batch.player, batch.under);
    let enter = &batch.enter;
    // Rules 301.5 / 303.4: only an Equipment or an Aura is attached to
    // something; another kind of token enters unattached.
    let attach = batch.attach.filter(|_| {
        token.enchant_filter().is_some()
            || token.enchant_player().is_some()
            || token.subtypes.iter().any(|t| t == "Equipment")
    });
    let mut ids = vec![];
    for _ in 0..batch.count {
        let token = token.clone();
        let counters = enter.counters.clone();
        ids.extend(match attach {
            Some(host) => {
                zones::create_token_attached(s, token, whose, enter.tapped, counters, host)
            }
            None => zones::create_token(s, token, whose, enter.tapped, counters),
        });
    }
    ids
}
