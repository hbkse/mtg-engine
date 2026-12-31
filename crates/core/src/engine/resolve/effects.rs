//! Executing each instruction of a resolving spell or ability (rules
//! 608.2c, 609.1) and the helpers they share.

use super::context::{
    amount, cards_to_move, condition_holds_with, first_object, follow_target, looked_cards,
    matching, moved, object_ids, objects, objects_as_known, per_instructed_player, per_player,
    players, searched_libraries,
};
use super::{Progress, leave_stack, take_spell_off_stack};
use crate::ability::{Ability, CausedAction, Instead, ProposedEvent, StaticAbility};
use crate::action::GameAction;
use crate::card::CardDefinition;
use crate::effect::{
    Amount, CardDestination, CopyStage, CopyTargets, CounteredDestination, DamageShield, DamageTo,
    Effect, EntersAttachedTo, LibraryPosition, ManaProduce, Objects, PlayerRef, ResolutionCost,
    RestDestination, ShieldAction, That,
};
use crate::engine::ask::{Shown, ask, option_of, yes_or_no};
use crate::engine::asker::Asker;
use crate::engine::damage::{DamageTarget, gain_life, lose_life};
use crate::engine::zones::discard;
use crate::engine::{control, status, targets, triggers, zones};
use crate::error::InvalidAction;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaSymbol, ManaType, ManaUnit};
use crate::mechanics::double_faced;
use crate::mechanics::face_down::FaceDown;
use crate::name::Name;
use crate::object::CounterKind;
use crate::stack::{StackEntry, StackSource};
use crate::state::{
    ContinuousEffect, ContinuousEffectKind, Decision, DelayedAt, DelayedTrigger, Duration,
    EffectChoice, GameState, Outcome, PlayPermission, ResolutionContext,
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

/// Rules 120.1 / 120.4a / 608.2h: each group's source deals each of its
/// parts' damage to its recipients in one instruction (several sources
/// each dealing theirs, and other sources' damage in the same instruction,
/// `DealDamageAtOnce::also`), all at the same time; every amount is
/// determined before any is dealt (`Effect::DealDamage`,
/// `Effect::DealDamageAtOnce`).
fn deal_damage_at_once(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    groups: &[(&Objects, Vec<(DamageTo, Amount)>)],
) {
    let mut sources = vec![];
    let mut dealt = vec![];
    for (from, parts) in groups {
        let mine = damage_sources(s, ctx, from);
        group_damage(s, ctx, &mine, parts, &mut dealt);
        sources.extend(mine);
    }
    if sources.is_empty() {
        return;
    }
    let first_event = s.history.this_turn.len();
    // Rules 120.4a / 120.10: excess damage is what the damage actually
    // dealt goes beyond lethal damage to a creature or beyond a
    // planeswalker's loyalty: that of the last part.
    ctx.last_excess = deal_measuring_excess(s, dealt);
    crate::engine::damage::dealt_at_once(s, first_event);
    ctx.last_damaged = damaged_since(s, first_event);
    // Rules 120.3 / 608.2h: "the damage dealt this way" is the damage these
    // sources actually dealt (none that was prevented, 615.6), wherever a
    // redirection sent it (614.9).
    ctx.last_count = Some(damage_dealt_since(s, first_event, &sources));
}

/// The damage `sources` each deal to each part's recipients (rule 120.1),
/// every amount determined now (608.2h), added to `dealt` as (source,
/// recipient, amount).
fn group_damage(
    s: &GameState,
    ctx: &mut ResolutionContext,
    sources: &[ObjectId],
    parts: &[(DamageTo, Amount)],
    dealt: &mut Vec<(ObjectId, DamageTarget, i32)>,
) {
    let recipients: Vec<_> = parts
        .iter()
        .map(|(to, a)| (damage_recipients(s, ctx, to), a))
        .collect();
    let it = ctx.affected;
    let that_player = ctx.that_player;
    for &source in sources {
        ctx.damage_source = Some(source);
        for ((targets_, a), (to, _)) in recipients.iter().zip(parts) {
            // Rule 120.1: "deals damage to itself" / "to its controller"
            // (120.3, 608.2h: the controller as the source is or last
            // existed).
            let own;
            let targets_: &[(DamageTarget, i32)] = match to {
                DamageTo::Itself => {
                    own = vec![(DamageTarget::Object(source), 1)];
                    &own
                }
                DamageTo::ItsController => {
                    own = s
                        .last_known_object(source)
                        .map(|o| (DamageTarget::Player(o.controller), 1))
                        .into_iter()
                        .collect();
                    &own
                }
                DamageTo::WhatItsAttachedTo => {
                    own = s
                        .last_known_object(source)
                        .and_then(|o| o.attached_to)
                        .map(|host| (DamageTarget::Object(host), 1))
                        .into_iter()
                        .collect();
                    &own
                }
                _ => targets_,
            };
            for &(target, listings) in targets_ {
                ctx.listings = listings;
                // "To each creature for each Aura attached to that
                // creature": each amount is about its own recipient, unless
                // "it" is already something else (`ForEachObject`).
                if let (None, DamageTarget::Object(id)) = (it, target) {
                    ctx.affected = Some(id);
                }
                // "To each player who ..., equal to the number they chose":
                // likewise, each amount is about its own player.
                if let (None, DamageTo::Players(_), DamageTarget::Player(p)) =
                    (that_player, to, target)
                {
                    ctx.that_player = Some(p);
                }
                dealt.push((source, target, amount(s, ctx, a)));
                ctx.affected = it;
                ctx.that_player = that_player;
            }
        }
    }
    ctx.damage_source = None;
    ctx.listings = 1;
}

/// Rule 500.8: an additional combat phase directly after this phase (the
/// most recently created first), with its identity
/// (`TurnState::extra_combat_ids`) and attack restriction
/// (`TurnState::extra_combat_attackers`, 508.1c). It is one of the phases
/// added after this one (`TurnState::phases_after`), so it keeps its place
/// among the others whatever created them; then the turn goes on as it
/// would have after this phase. (The ending phase has no phase after it
/// in this turn to come before.)
fn add_combat_phase(s: &mut GameState, attackers: Option<crate::target::ObjectFilter>) {
    if add_phase(s, crate::turn::Step::BeginningOfCombat) {
        push_added_combat(s, attackers);
    }
}

/// Rule 500.8: an additional phase, the one that begins with the step
/// `first`, directly after this phase. Whether there is one: not after the
/// ending phase.
fn add_phase(s: &mut GameState, first: crate::turn::Step) -> bool {
    let Some(then) = crate::lookups::step_now(s, |step| step.after_phase()) else {
        return false;
    };
    if s.turn.phases_after.is_empty() {
        s.turn.phases_after.push(then);
    }
    s.turn.phases_after.push(first);
    true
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

/// Rule 101.2: those of `ids` this spell or ability can exile
/// (`StaticAbility::CantCauseYouTo`), judged before any of them leaves.
fn exilable(s: &mut GameState, ids: Vec<ObjectId>) -> Vec<ObjectId> {
    let (stay, go): (Vec<_>, Vec<_>) = ids
        .into_iter()
        .partition(|id| s.cant_be_exiled_by_this(*id));
    for id in stay {
        s.log(msg!("log-cant-be-exiled", card = s.name_arg(id)));
    }
    go
}

/// Rules 500.8 / 508.1c: the identity and attack restriction of the
/// additional combat phase just put in `TurnState::phases_after`.
fn push_added_combat(s: &mut GameState, attackers: Option<crate::target::ObjectFilter>) {
    let id = s.next_timestamp;
    s.next_timestamp += 1;
    s.turn.extra_combat_ids.push(id);
    s.turn.extra_combat_attackers.push(attackers);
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

/// Rule 702.24a: `cost` paid `n` times, as one cost (`ResolutionCost::Times`),
/// for the forms that multiply; `None` for another.
fn times_cost(cost: &ResolutionCost, n: i32) -> Option<ResolutionCost> {
    let n = n.max(0);
    Some(match cost {
        ResolutionCost::Mana { mana, life } => ResolutionCost::Mana {
            mana: (0..n)
                .flat_map(|_| mana.symbols.iter().cloned())
                .collect::<Vec<_>>()
                .into(),
            life: life * n,
        },
        ResolutionCost::ManaAmount { amount } => ResolutionCost::ManaAmount {
            amount: Amount::Scaled(Box::new(amount.clone()), n),
        },
        ResolutionCost::Life { amount } => ResolutionCost::Life {
            amount: Amount::Scaled(Box::new(amount.clone()), n),
        },
        ResolutionCost::Discard { count } => ResolutionCost::Discard {
            count: count * n as u32,
        },
        ResolutionCost::Sacrifice { filter } => ResolutionCost::SacrificeSeveral {
            filter: filter.clone(),
            count: n as u32,
        },
        ResolutionCost::SacrificeSeveral { filter, count } => ResolutionCost::SacrificeSeveral {
            filter: filter.clone(),
            count: count * n as u32,
        },
        ResolutionCost::Perform { effect, payable } => ResolutionCost::Perform {
            effect: Box::new(Effect::Sequence(vec![(**effect).clone(); n as usize])),
            payable: payable.clone(),
        },
        _ => return None,
    })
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

/// Rule 113.6g: the spell has "this spell can't be copied".
fn cant_be_copied(s: &GameState, spell: ObjectId) -> bool {
    s.ability_list(spell).iter().any(|a| {
        matches!(
            a,
            crate::ability::Ability::Static(crate::ability::StaticAbility::CantBeCopied)
        )
    })
}

/// Rule 701.24a: shuffle a library, as an effect instructs.
pub(super) fn shuffle_library(s: &mut GameState, player: PlayerId) {
    zones::shuffle_library(s, player);
    s.log(msg!("log-shuffles", player = s.player_arg(player)));
}

/// Rule 608.2c: who puts a permanent onto the battlefield under
/// `controller`'s control: the player performing the instruction (the
/// effect's controller, unless it names another), or, of several players
/// each doing their part, `controller`.
fn put_by(ctx: &ResolutionContext, controller: PlayerId) -> PlayerId {
    if ctx.performers.contains(&controller) {
        controller
    } else {
        ctx.performer.unwrap_or(ctx.controller)
    }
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

/// Rules 701.3a / 702.5d: as `to` instructs, the Aura `aura` becomes
/// attached to a player who qualifies and whom it can enchant. Returns
/// whether it did: 701.3b: attaching it to the player it's already attached
/// to does nothing.
fn attach_as_instructed(
    s: &mut GameState,
    ctx: &ResolutionContext,
    aura: ObjectId,
    to: &crate::effect::PlayerToEnchant,
) -> bool {
    let now = s.object(aura).and_then(|o| o.attached_to_player);
    let mut candidates: Vec<PlayerId> = s
        .players
        .iter()
        .map(|p| p.id)
        .filter(|p| GameState::who_ok(to.to, *p, ctx.controller))
        .filter(|p| !(to.another && now == Some(*p)))
        .filter(|p| zones::can_enchant_player(s, aura, *p))
        .collect();
    if to.at_random && candidates.len() > 1 {
        candidates = vec![candidates[s.rng.below(candidates.len() as u64) as usize]];
    }
    let chooser = ctx.chooser.or(ctx.performer).unwrap_or(ctx.controller);
    attach_to_a_player(s, aura, chooser, &candidates).is_some_and(|p| now != Some(p))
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

/// The kinds of counter on `o` (rule 122.1).
fn kinds_on(o: &crate::object::GameObject) -> Vec<crate::object::CounterKind> {
    o.counters
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(kind, _)| kind.clone())
        .collect()
}

/// Rule 122.1: the kinds of counter on the permanents matching `among`, each
/// once.
fn counter_kinds_among(
    s: &GameState,
    ctx: &ResolutionContext,
    among: &ObjectFilter,
) -> Vec<crate::object::CounterKind> {
    let mut kinds = vec![];
    for id in &s.battlefield {
        if !targets::object_matches(s, among, *id, Asker::of(ctx)) {
            continue;
        }
        for kind in s.object(*id).map(kinds_on).unwrap_or_default() {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
    }
    kinds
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

/// Rule 115.7b: one target of the spell or ability `id` (its object id or
/// `ability_id`) becomes `new`, if that's a legal target for it (115.7a);
/// with several targets it could replace, its controller chooses which.
fn change_a_target_to(
    s: &mut GameState,
    queue: &mut VecDeque<Effect>,
    id: ObjectId,
    new: ObjectId,
) {
    let Some(entry) = s
        .stack
        .iter()
        .find(|e| matches!(e.source, StackSource::Spell(x) if x == id) || e.ability_id == Some(id))
    else {
        return;
    };
    let mut target_ctx = ResolutionContext::new(entry.controller, entry.source_object());
    target_ctx.x = entry.x;
    target_ctx.event_amount = entry.event_amount;
    let specs = &targets::settled_specs(entry);
    // Rule 115.7f: a target of a divided effect changes with all its units.
    let slots: Vec<usize> = targets::chosen_places(specs, &entry.targets)
        .into_iter()
        .filter(|place| {
            let mut targets = entry.targets.clone();
            for &i in place {
                targets[i] = Target::Object(new);
            }
            targets != entry.targets
                && targets::validate_new_targets(
                    s,
                    specs,
                    &targets,
                    &entry.targets,
                    entry.controller,
                    Some(entry.source_object()),
                    entry.targeted_by(),
                )
                .is_ok()
                && targets::division_kept(specs, &entry.targets, &targets)
                && targets::check_target_set(s, specs, &targets, &target_ctx).is_ok()
        })
        .map(|place| place[0])
        .collect();
    let set = |index: usize| Effect::SetTargetOf {
        entry: id,
        index,
        to: new,
    };
    match slots.as_slice() {
        [] => s.log(msg!("log-targets-cant-change", card = s.entry_name(entry))),
        [one] => queue.push_front(set(*one)),
        // The controller chooses which target changes.
        several => queue.push_front(Effect::ChoiceOf(several.iter().map(|i| set(*i)).collect())),
    }
}

/// "If you would copy a spell one or more times, instead copy it that many
/// times plus an additional time" (rules 614.1a, 614.5): how many
/// additional copies `p` makes of `spell`, which they're to copy `copies`
/// times.
fn additional_copies(s: &mut GameState, p: PlayerId, spell: ObjectId, copies: u32) -> u32 {
    if copies == 0 || cant_be_copied(s, spell) {
        return 0;
    }
    let mut count = copies;
    crate::engine::replacement::apply_all(
        s,
        &mut count,
        p,
        crate::target::Target::Player(p),
        |s, count| {
            msg!(
                "replacement-event-copy-spell",
                player = s.player_arg(p),
                card = s.name_arg(spell),
                count = *count
            )
        },
        |s, _| {
            count_modifying_effects(
                s,
                |event, src| matches!(event, ProposedEvent::SpellCopied { by } if GameState::who_ok(*by, p, src.controller)),
            )
        },
        |_, count, instead| *count = modified_counter_count(*count, &instead),
    );
    count.saturating_sub(copies)
}

/// Rule 707.10d: copies of one spell put onto the stack together, with
/// different targets, are in the order of their controller's choice: a
/// default order, tagged as one reorderable batch like simultaneous
/// triggers (`StackEntry::trigger_batch`).
fn tag_copies(s: &mut GameState, copies: &[ObjectId]) {
    let is_one = |e: &StackEntry| matches!(e.source, StackSource::Spell(x) if copies.contains(&x));
    let mut targets = s.stack.iter().filter(|e| is_one(e)).map(|e| &e.targets);
    let first = targets.next();
    if targets.all(|t| Some(t) == first) {
        return;
    }
    let batch = triggers::next_batch_number(s);
    for e in s.stack.iter_mut().filter(|e| is_one(e)) {
        e.trigger_batch = Some(batch);
    }
}

/// The copies an instruction has made so far, `copy` among them: "the
/// copies" for what follows.
fn copied_too(s: &GameState, ctx: &mut ResolutionContext, copy: ObjectId) {
    let mut copies = std::mem::take(&mut ctx.last_moved);
    copies.push(copy);
    moved(s, ctx, copies);
}

/// The spell or ability on the stack that `id` (a spell's object id or an
/// ability's `ability_id`) is; rule 608.2h: or was as it last existed there,
/// if this spell or ability countered it or it has left the stack since
/// (Repeated Reverberation's ruling: the copies are still created).
fn entry_to_copy(s: &GameState, ctx: &ResolutionContext, id: ObjectId) -> Option<StackEntry> {
    let is_it = |e: &&StackEntry| match e.source {
        StackSource::Spell(x) => x == id,
        _ => e.ability_id == Some(id),
    };
    s.stack
        .iter()
        .find(is_it)
        .or_else(|| ctx.countered.iter().find(is_it))
        .or_else(|| s.left_stack.iter().rev().find(is_it))
        .cloned()
}

/// Rules 707.10 / 707.10b: puts a copy of the ability `entry` on the stack,
/// with the same source and the same choices, controlled by `copier`, and
/// `targets` instead of its own if they're given; it wasn't activated or
/// triggered, so nothing triggers on it. Returns the copy's `ability_id`,
/// or `None` for an ability that can't be copied (113.6g).
fn copy_ability(
    s: &mut GameState,
    entry: &StackEntry,
    copier: PlayerId,
    targets: Option<Vec<Target>>,
) -> Option<ObjectId> {
    if entry.cant_be_copied {
        return None;
    }
    let ability_id = s.new_stack_ability_id();
    s.log(msg!(
        "log-copies",
        player = s.player_arg(copier),
        card = s.entry_name(entry)
    ));
    s.stack.push(StackEntry {
        controller: copier,
        ability_id: Some(ability_id),
        targets: targets.unwrap_or_else(|| entry.targets.clone()),
        trigger_batch: None,
        // Rule 707.10: the copy wasn't activated; no mana was spent on it
        // (the choices made for it are copied, not that).
        mana_spent: vec![],
        mana_spent_snow: vec![],
        mana_spent_sources: vec![],
        ..entry.clone()
    });
    triggers::fire_put_on_stack(s, ability_id);
    Some(ability_id)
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

/// Rule 115.7: the target at `place` of the spell or ability `id` becomes one
/// picked at random among its legal targets, the one it has included, that
/// are neither `not_objects` nor `not_players`; it's unchanged if there are
/// none.
fn reselect_at_random(
    s: &mut GameState,
    ctx: &ResolutionContext,
    id: ObjectId,
    place: &[usize],
    not_objects: Option<&ObjectFilter>,
    not_players: Option<crate::target::ControllerFilter>,
) -> bool {
    let Some(entry) = targets::stack_entry(s, id).cloned() else {
        return false;
    };
    let mut legal = targets::target_options(s, &entry, place);
    let by = Asker::of(ctx);
    legal.retain(|t| match t {
        Target::Object(o) => !not_objects.is_some_and(|f| targets::object_matches(s, f, *o, by)),
        Target::Player(p) => !not_players.is_some_and(|f| targets::player_matches(s, f, *p, by)),
        Target::Unchosen => false,
    });
    if legal.is_empty() {
        return false;
    }
    let new = legal[s.rng.below(legal.len() as u64) as usize];
    let changed = entry.targets[place[0]] != new;
    if let Some(e) = s
        .stack
        .iter_mut()
        .find(|e| e.ability_id == Some(id) || (e.is_spell() && e.source_object() == id))
    {
        for &i in place {
            e.targets[i] = new;
        }
    }
    let to: Arg = match new {
        Target::Object(o) => s.name_arg(o),
        Target::Player(p) => s.player_arg(p),
        Target::Unchosen => return false,
    };
    s.log(msg!(
        "log-target-becomes",
        card = s.entry_name(&entry),
        index = place[0],
        to = to
    ));
    // Rule 115.1: it becomes the target, if it wasn't.
    if changed {
        triggers::fire_became_targets(s, &[new], id, entry.controller, !entry.is_spell(), &[]);
    }
    true
}

/// Rules 707.10 / 112.1a: puts a copy of the spell `id` on the stack (a
/// spell too), with the same choices (mode, targets, X, kicks; 700.2g: the
/// copy's controller can't choose a different mode), created and
/// controlled by `copier`, with the effect's exceptions (707.9b). The
/// spell is the one on the stack, or one this spell or ability countered,
/// as it last existed there (608.2h). Returns the copy; `None` if nothing
/// was copied. `targets`: what the copy targets instead of the original's
/// targets (707.10d-e).
fn copy_spell(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    id: ObjectId,
    copier: PlayerId,
    except: &crate::ability::CopyExceptions,
    targets: Option<Vec<Target>>,
) -> Option<ObjectId> {
    let entry = entry_to_copy(s, ctx, id).filter(|e| e.is_spell())?;
    let original = s
        .object(id)
        .filter(|o| o.zone == Zone::Stack)
        .or_else(|| s.last_known.get(&id).map(|o| &**o))?
        .clone();
    // Rule 113.6g: "this spell can't be copied".
    if s.object(id).is_some() && cant_be_copied(s, id) {
        return None;
    }
    // Rules 707.10 / 707.9b: the copy's copiable values, with the
    // effect's exceptions ("except the copy isn't legendary").
    let mut card = (*original.copiable_values()).clone();
    let _ = zones::copy_with_exceptions(&mut card, &original.card, except, &|c| c.types.clone());
    let copy = s.new_object(card, copier, Zone::Stack);
    if let Some(obj) = s.object_mut(copy) {
        obj.controller = copier;
        obj.is_copy = true;
        obj.x = original.x;
        obj.kicked = original.kicked;
        obj.kicked_with = original.kicked_with;
        // Rule 707.10: the copy copies the choices made for its
        // additional and alternative costs.
        obj.costs_paid = original.costs_paid.clone();
        obj.alternative_cost_paid = original.alternative_cost_paid;
        // Rule 702.190b: its sneak cost was paid too, by returning the same
        // creature.
        obj.enters_attacking = original.enters_attacking;
        obj.chosen_creature_type = original.chosen_creature_type.clone();
        // Rule 702.103c: a copy of a bestowed Aura spell is bestowed.
        obj.bestowed = original.bestowed;
        // Rule 702.140a: and one of a mutating creature spell is mutating.
        obj.mutating = original.mutating;
    }
    copied_too(s, ctx, copy);
    s.log(msg!(
        "log-copies",
        player = s.player_arg(copier),
        card = original.name_arg()
    ));
    s.stack.push(StackEntry {
        source_transformations: None,
        source_found: None,
        granted_by: None,
        text: None,
        created_by: None,
        trigger_batch: None,
        controller: copier,
        source: StackSource::Spell(copy),
        target_specs: entry.target_specs,
        targets: targets.unwrap_or(entry.targets),
        extra_targets: entry.extra_targets,
        roles: entry.roles,
        x: entry.x,
        kicked: entry.kicked,
        mode: entry.mode,
        modes: entry.modes,
        event_amount: entry.event_amount,
        event_excess: entry.event_excess,
        event_mana: entry.event_mana.clone(),
        votes: entry.votes.clone(),
        event_counters: entry.event_counters.clone(),
        flashback: false,
        sacrificed_for_cost: entry.sacrificed_for_cost,
        ability_index: None,
        ability_identity: None,
        ability_id: None,
        triggered: false,
        loyalty: false,
        mana_spent: vec![],
        mana_spent_snow: vec![],
        mana_spent_sources: vec![],
        cant_be_copied: false,
        backup: false,
        triggering_targets: None,
        durations_begun: Vec::new(),
    });
    // Rule 707.10: the copy was put onto the stack ("whenever you cast or
    // copy", 207.2c).
    triggers::fire(
        s,
        crate::event::GameEvent::SpellCopied {
            spell: copy,
            controller: copier,
            original: Some(id),
        },
    );
    triggers::fire_put_on_stack(s, copy);
    Some(copy)
}

/// Rule 707.10c: the question which new targets the copy just put onto the
/// stack gets, if it has any.
fn new_targets_of_copy(s: &GameState) -> Option<EffectChoice> {
    let at = s.stack.len().checked_sub(1)?;
    targets::new_targets(s, at, targets::settled_specs(&s.stack[at]), false, true)
}

/// Rules 707.10d / 707.10e: the targets of a copy of `entry` that targets
/// only `new`: `new` for each of the original's; `None` if `new` isn't a
/// legal target for each instance of the word "target", for `chooser`
/// (judged with the original as the source, whose characteristics the copy
/// has).
fn targeting_only(
    s: &GameState,
    entry: &StackEntry,
    chooser: PlayerId,
    new: Target,
) -> Option<Vec<Target>> {
    let targets: Vec<Target> = entry
        .targets
        .iter()
        .map(|t| match t {
            Target::Unchosen => Target::Unchosen,
            _ => new,
        })
        .collect();
    let source = entry.source_object();
    let specs = targets::settled_specs(entry);
    let mut target_ctx = ResolutionContext::new(chooser, source);
    target_ctx.x = entry.x;
    target_ctx.event_amount = entry.event_amount;
    let legal = targets::validate_targets(
        s,
        &specs,
        &targets,
        chooser,
        Some(source),
        entry.targeted_by(),
    )
    .is_ok()
        && targets::check_target_set(s, &specs, &targets, &target_ctx).is_ok();
    legal.then_some(targets)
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

/// Rule 120.3: the permanents dealt damage since this turn's event number
/// `first` (by the damage instruction being followed: nothing else happens
/// while it is), in the order they were dealt it. Damage that was
/// prevented was never dealt (615.6), so it isn't among them.
fn damaged_since(s: &GameState, first: usize) -> Vec<ObjectId> {
    let mut damaged = vec![];
    for e in s.history.this_turn.since(first).iter() {
        if let crate::event::GameEvent::DamageDealt {
            object: Some(id), ..
        } = e
            && !damaged.contains(id)
        {
            damaged.push(*id);
        }
    }
    damaged
}

/// The damage `sources` dealt since this turn's event `first`.
fn damage_dealt_since(s: &GameState, first: usize, sources: &[ObjectId]) -> i32 {
    s.history
        .this_turn
        .since(first)
        .iter()
        .map(|e| match e {
            crate::event::GameEvent::DamageDealt { source, amount, .. }
                if sources.contains(source) =>
            {
                *amount
            }
            _ => 0,
        })
        .sum()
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

/// Rules 701.14a / 608.2d: "each of [fighters] fights a different one of
/// [others]": `player` pairs them off, choosing for each of those there are
/// fewer of (the others, when there are as many) which of the rest it
/// fights; the ones left over don't fight. `None` while a choice is still
/// to be made.
fn pair_off(
    s: &mut GameState,
    player: PlayerId,
    fighters: Vec<ObjectId>,
    others: Vec<ObjectId>,
) -> Option<Vec<(ObjectId, ObjectId)>> {
    let others_choose = others.len() <= fighters.len();
    let (each, mut candidates) = if others_choose {
        (others, fighters)
    } else {
        (fighters, others)
    };
    let mut pairs = vec![];
    for with in each {
        let chosen = match candidates[..] {
            [only] => only,
            _ => {
                let question = Decision::EffectChoice {
                    player,
                    choice: EffectChoice::Fight {
                        with,
                        candidates: candidates.clone(),
                    },
                };
                ask(s, question, Shown::Now, |_, answer| match answer {
                    GameAction::ChooseObjects { objects, .. } if matches!(objects[..], [one] if candidates.contains(&one)) => {
                        Ok(objects[0])
                    }
                    _ => Err(InvalidAction::InvalidChoice {
                        reason: msg!("errors-choose-exactly-one-candidate"),
                    }),
                })?
            }
        };
        candidates.retain(|c| *c != chosen);
        pairs.push(if others_choose {
            (chosen, with)
        } else {
            (with, chosen)
        });
    }
    Some(pairs)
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

/// Rule 701.6a: counters the spell or ability `id` on the stack (an
/// ability by its `ability_id`); returns whether it was countered. Rule
/// 701.6b: costs paid for it aren't refunded. A countered spell's card is
/// `Objects::LastMoved` for later instructions (rule 400.7j).
fn counter_on_stack(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
    id: ObjectId,
    instead: Option<(&crate::target::ObjectFilter, CounteredDestination)>,
) -> bool {
    if let Some(pos) = s.stack.iter().position(|e| e.ability_id == Some(id)) {
        // Rule 101.2: "abilities can't be countered" wins.
        if abilities_cant_be_countered(s) {
            s.log(msg!(
                "log-cant-be-countered",
                card = s.entry_name(&s.stack[pos])
            ));
            return false;
        }
        // Rule 701.6a: a countered ability is removed from the stack
        // (no refund of its costs, 701.6b); it does nothing.
        let entry = s.stack.remove(pos);
        s.left_stack.push(entry.clone());
        s.log(msg!("log-countered", card = s.entry_name(&entry)));
        // Rule 701.20a: cards revealed to activate it stop being revealed.
        crate::visibility::spell_left_stack(s, id);
        // Rule 608.2h: "if an ability of [a permanent] is countered this
        // way" (`Objects::CounteredAbilitySources`).
        ctx.countered.push(entry);
        return true;
    }
    if cant_be_countered(s, id, ctx) {
        s.log(msg!("log-cant-be-countered", card = s.name_arg(id)));
        return false;
    }
    let Some(pos) = s
        .stack
        .iter()
        .position(|e| matches!(e.source, StackSource::Spell(x) if x == id))
    else {
        return false;
    };
    // Rule 614.1a: "if a spell or ability you control would counter a
    // spell, instead [effect]": the spell isn't countered; the effect is
    // followed as part of this resolution, which then goes on.
    if let Some(rctx_effect) = countering_replaced(s, ctx.controller, id) {
        let (effect, rctx) = rctx_effect;
        queue.push_front(Effect::InContext {
            ctx: Box::new(rctx),
            effect: Box::new(effect),
        });
        return false;
    }
    // Rule 701.6a: a countered spell goes to its owner's graveyard (or
    // exile, for flashback: 702.34a).
    let flashback = s.stack[pos].flashback;
    // Rule 614.1a: "if a [permanent] spell is countered this way, [put it
    // somewhere] instead", judged by the spell.
    let instead = instead
        .filter(|(f, _)| targets::object_matches(s, f, id, Asker::of(ctx)))
        .map(|(_, to)| to);
    // Rule 608.2h: "the spell countered this way" as it last was.
    let entry = s.take_spell_entry(id).expect("the spell is on the stack");
    ctx.countered.push(entry);
    s.log(msg!("log-countered", card = s.name_arg(id)));
    match instead {
        // Rule 702.34a: a flashback spell is exiled wherever it would go.
        _ if flashback => leave_stack(s, id, flashback),
        Some(CounteredDestination::Exile) => {
            s.log(msg!("log-exiled-instead", card = s.name_arg(id)));
            zones::move_object(s, id, Zone::Exile);
        }
        Some(CounteredDestination::TopOfLibrary) => {
            s.log(msg!("log-goes-on-top-instead", card = s.name_arg(id)));
            let owner = s.object(id).map(|o| o.owner).unwrap_or(ctx.controller);
            zones::move_object(s, id, Zone::Library(owner));
        }
        Some(CounteredDestination::BottomOfLibrary) => {
            s.log(msg!("log-bottom-of-library-instead", card = s.name_arg(id)));
            zones::move_to_library_bottom(s, id);
        }
        Some(CounteredDestination::OwnersHand) => {
            s.log(msg!("log-to-hand-instead", card = s.name_arg(id)));
            let owner = s.object(id).map(|o| o.owner).unwrap_or(ctx.controller);
            zones::move_object(s, id, Zone::Hand(owner));
        }
        Some(CounteredDestination::BattlefieldUnderYourControl) => {
            s.log(msg!("log-onto-battlefield-instead", card = s.name_arg(id)));
            zones::move_to_battlefield(s, id, ctx.controller, false);
        }
        None => leave_stack(s, id, flashback),
    }
    // Rule 400.7j: later instructions find the card the countered spell
    // became ("that card"); the target stays the spell as it last existed
    // ("the mana spent to cast that spell", 608.2h).
    let card = s.current_id(id);
    moved(s, ctx, card.into_iter().collect());
    // Rule 603.10e: "whenever ... counters a spell" looks back at the spell
    // as it was on the stack (a copy too, which is no card now).
    triggers::fire(
        s,
        crate::event::GameEvent::SpellCountered {
            spell: id,
            by: ctx.controller,
        },
    );
    true
}

/// Rules 614.1a / 616.1: the replacement effect that replaces countering the
/// spell `id` by a spell or ability `by` controls ("if a spell or ability you
/// control would counter a spell, instead ...",
/// `ProposedEvent::SpellCountered`), in the order the spell's controller
/// would choose (the earliest timestamp by default): its effect, with the
/// context it's followed in (its controller and source, the spell as
/// `Objects::Triggering`).
fn countering_replaced(
    s: &mut GameState,
    by: PlayerId,
    id: ObjectId,
) -> Option<(Effect, ResolutionContext)> {
    let chooser = s.object(id).map(|o| o.controller)?;
    let mut replaced: Option<(Effect, ResolutionContext)> = None;
    crate::engine::replacement::apply_all(
        s,
        &mut replaced,
        chooser,
        Target::Object(id),
        |s, _| msg!("replacement-event-countered", card = s.name_arg(id)),
        |s, replaced| {
            if replaced.is_some() {
                return vec![];
            }
            crate::engine::replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::SpellCountered { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event: ProposedEvent::SpellCountered { by: who, what, .. },
                    instead: Instead::Effect(effect),
                } if GameState::who_ok(who.for_source(s, src.id), by, src.controller)
                    && targets::object_matches(
                        s,
                        &what,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    ) =>
                {
                    Some(
                        crate::engine::replacement::Applicable::of_static(
                            src,
                            index,
                            (*effect, src.controller, src.id),
                        )
                        .with_side_effects(true),
                    )
                }
                _ => None,
            })
            .collect()
        },
        |s, replaced, (effect, controller, source)| {
            s.log(msg!(
                "log-not-countered-effect-instead",
                card = s.name_arg(id),
                source = s.name_arg(source)
            ));
            let mut rctx = ResolutionContext::new(controller, source);
            rctx.roles = crate::state::Roles::about(Target::Object(id));
            *replaced = Some((effect, rctx));
        },
    );
    replaced
}

/// What an `Effect::EachPlayerMay` offers, as put to one of the players:
/// "each player who does" is them.
fn as_asked(effect: &Effect) -> Effect {
    struct You;
    impl crate::walk::Visitor for You {
        fn effect(&mut self, e: &mut Effect) -> bool {
            if let Effect::ForEachPlayer {
                players: PlayerRef::EachWhoDoes,
                effect,
            } = e
            {
                *e = (**effect).clone();
            }
            true
        }
        fn player(&mut self, p: &mut PlayerRef) -> bool {
            if matches!(p, PlayerRef::EachWhoDoes | PlayerRef::ThatPlayer) {
                *p = PlayerRef::Controller;
            }
            true
        }
    }
    let mut asked = effect.clone();
    crate::walk::Walk::walk(&mut asked, &mut You);
    asked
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

/// Rule 701.9a: `player` discards `cards`, named by an effect rather than
/// chosen by them. Rule 614.1a: when an effect lets them put cards
/// discarded by an effect on top of their library instead ("discard it, but
/// you may put it on top of your library instead of into your graveyard"),
/// they choose which first.
fn discard_named(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    player: PlayerId,
    cards: Vec<ObjectId>,
) -> Progress {
    if !cards.is_empty()
        && super::choices::may_put_discards_on_library(s, player, &cards, ctx.controller)
    {
        return Progress::Pause {
            player,
            choice: EffectChoice::DiscardToLibrary {
                discarded: cards,
                then: None,
                otherwise: None,
            },
        };
    }
    player_discards(s, ctx, player, cards, vec![]);
    Progress::Continue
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

/// The objects that deal the damage of an `Effect::DealDamage`. Rules 113.7a /
/// 603.10a / 608.2h: an ability exists apart from its source, so a permanent
/// that has left the battlefield ("when this creature dies, it deals 2
/// damage", a token that has ceased to exist included) still deals the damage,
/// as it last existed there, not as the card it became (400.7); likewise the
/// permanent a triggering event was about ("whenever a creature is turned face
/// up, it deals damage"). Its id on the battlefield is kept, so the damage
/// reads its last known information (`engine::damage`).
fn damage_sources(s: &GameState, ctx: &ResolutionContext, from: &Objects) -> Vec<ObjectId> {
    // The permanent `id` was, if it was one and is no longer on the
    // battlefield under that id.
    let left_battlefield = |id: ObjectId| {
        s.last_known
            .get(&id)
            .map(|o| o.id)
            .filter(|&was| !s.object(was).is_some_and(|o| o.is_on_battlefield()))
    };
    match from {
        Objects::This if !ctx.spell => match s.last_known.get(&ctx.source) {
            // An ability of the permanent itself, activated or triggered
            // while it was on the battlefield (the snapshot is under its
            // own id).
            Some(lk) if lk.id == ctx.source => match left_battlefield(ctx.source) {
                Some(was) => vec![was],
                None => object_ids(s, ctx, from),
            },
            // A leaves-the-battlefield trigger looking back (603.10a): its
            // source is the card the permanent became, or nothing once a
            // token has ceased to exist (111.7). An ability that works from
            // the graveyard is the card's there, not the permanent's.
            Some(lk) => {
                let looks_back = s.object(ctx.source).is_none()
                    || ctx
                        .ability_index
                        .and_then(|i| lk.card.abilities.get(i))
                        .is_some_and(|a| matches!(a, Ability::Triggered(t) if t.functions_in.covers(crate::ability::FunctionsIn::Battlefield)));
                match left_battlefield(ctx.source) {
                    Some(was) if looks_back => vec![was],
                    _ => object_ids(s, ctx, from),
                }
            }
            None => object_ids(s, ctx, from),
        },
        what if names_event_object(ctx, what) => object_ids(s, ctx, from)
            .into_iter()
            .map(|id| left_battlefield(id).unwrap_or(id))
            .collect(),
        _ => object_ids(s, ctx, from),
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

/// Rules 603.12 / 603.7 / 707.9a: `effect`, which a reflexive or delayed
/// triggered ability this one creates will follow: "becomes a copy of
/// [...], except it has this ability" means the ability that created it.
fn keeping_this_ability(s: &GameState, ctx: &ResolutionContext, effect: &Effect) -> Effect {
    struct Keep(Option<Ability>);
    impl crate::walk::Visitor for Keep {
        // An ability it quotes says "this ability" of itself.
        fn ability(&mut self, _: &mut Ability) -> bool {
            false
        }
        fn effect(&mut self, e: &mut Effect) -> bool {
            if let Effect::BecomeCopy {
                except,
                keep_this_ability: keep @ true,
                ..
            } = e
                && let Some(a) = &self.0
            {
                *keep = false;
                except.add_abilities.push(a.clone());
            }
            true
        }
    }
    let mut effect = effect.clone();
    crate::walk::Walk::walk(&mut effect, &mut Keep(this_ability(s, ctx)));
    effect
}

/// The type chosen as this resolved, or the source's (as it last was, rule
/// 608.2h, if it's gone).
pub(super) fn chosen_type(s: &GameState, ctx: &ResolutionContext) -> Option<String> {
    ctx.chosen_creature_type.clone().or_else(|| {
        s.last_known_object(ctx.source)
            .and_then(|o| o.chosen_creature_type.clone())
    })
}

/// Rule 120.1: the players and permanents a damage instruction deals damage
/// to, each with how many times it was listed as a target (divided
/// damage, 601.2d). Rule 120.4d: `DamageTo::Several` lists them all for one
/// instruction; one listed twice is dealt damage once.
fn damage_recipients(
    s: &GameState,
    ctx: &ResolutionContext,
    to: &DamageTo,
) -> Vec<(DamageTarget, i32)> {
    let mut targets_: Vec<(DamageTarget, i32)> = vec![];
    match to {
        DamageTo::Target(_) | DamageTo::That(_) => match match to {
            DamageTo::Target(i) => ctx.target(*i),
            DamageTo::That(That::Triggering) => ctx.roles.object,
            DamageTo::That(that @ That::Called(_)) => ctx.that(*that).map(Target::Object),
            _ => ctx.roles.other,
        } {
            Some(Target::Object(id)) => targets_.push((DamageTarget::Object(id), 1)),
            Some(Target::Player(p)) => targets_.push((DamageTarget::Player(p), 1)),
            Some(Target::Unchosen) | None => {}
        },
        DamageTo::EachTarget | DamageTo::EachTargetFrom(_) => {
            let from = match to {
                DamageTo::EachTargetFrom(n) => *n,
                _ => 0,
            };
            for t in ctx.chosen_targets().iter().skip(from).flatten() {
                let target = match t {
                    Target::Object(id) => DamageTarget::Object(*id),
                    Target::Player(p) => DamageTarget::Player(*p),
                    Target::Unchosen => continue,
                };
                match targets_.iter_mut().find(|(x, _)| *x == target) {
                    Some(entry) => entry.1 += 1,
                    None => targets_.push((target, 1)),
                }
            }
        }
        DamageTo::Players(who) => {
            for p in players(s, ctx, *who) {
                targets_.push((DamageTarget::Player(p), 1));
            }
        }
        // Rule 508.1b: what the creature is attacking, as it is now
        // or was when it last was attacking: a player or planeswalker
        // only, never a battle.
        DamageTo::WhatItAttacks(creature) => {
            let attacking = objects_as_known(s, ctx, creature)
                .first()
                .and_then(|id| s.last_known_object(*id))
                .and_then(|o| o.attacking);
            match attacking {
                Some(crate::object::AttackTarget::Player(p)) => {
                    targets_.push((DamageTarget::Player(p), 1))
                }
                Some(crate::object::AttackTarget::Planeswalker(pw)) => {
                    targets_.push((DamageTarget::Object(pw), 1))
                }
                Some(
                    crate::object::AttackTarget::Battle(_)
                    | crate::object::AttackTarget::Nothing { .. },
                )
                | None => {}
            }
        }
        DamageTo::Each(filter) => {
            for id in matching(s, ctx, filter) {
                targets_.push((DamageTarget::Object(id), 1));
            }
        }
        // Relative to each source: `DealDamage` handles it.
        DamageTo::Itself | DamageTo::ItsController | DamageTo::WhatItsAttachedTo => {}
        DamageTo::Several(all) => {
            for to in all {
                for (target, listings) in damage_recipients(s, ctx, to) {
                    if !targets_.iter().any(|(x, _)| *x == target) {
                        targets_.push((target, listings));
                    }
                }
            }
        }
    }
    targets_
}

/// Rules 615.7-615.9 / 614.9: creates the prevention or redirection
/// shields a `DamageShield` describes, until end of turn.
fn create_damage_shields(s: &mut GameState, ctx: &mut ResolutionContext, spec: &DamageShield) {
    // Rule 609.7: "a source of your choice" was chosen by an earlier
    // instruction; no source chosen, no shield.
    let source = match &spec.source {
        Some(what) => match object_ids(s, ctx, what).first().copied() {
            Some(id) => Some(id),
            None => return,
        },
        None => None,
    };
    // Rule 615.9: the properties rechecked are the ones stated now ("of
    // the chosen color": the color chosen as this resolves).
    let recheck = spec.recheck.as_ref().map(|f| ctx.capture(s, f));
    // Rule 614.9: the recipient of redirected damage is determined now.
    let redirect_to = match &spec.action {
        // The source's controller, as the damage would be dealt.
        ShieldAction::RedirectTo(DamageTo::ItsController) => None,
        ShieldAction::RedirectTo(to) => match damage_recipients(s, ctx, to).first() {
            Some((t, _)) => Some(t.as_target()),
            None => return,
        },
        _ => None,
    };
    // Rule 611.2c: a shield on the damage that would be dealt to
    // [permanents] changes no characteristics, so it isn't fixed to the
    // ones there now: they're judged as the damage would be dealt. Rule
    // 615.11: but "the next N damage that would be dealt to each of [them]"
    // is a shield for each one there as it resolves.
    let each_its_own =
        matches!(spec.to, DamageTo::Each(_)) && (spec.amount.is_some() || spec.next_only);
    let (to, matching_filters) = if !each_its_own {
        judged_as_dealt(s, ctx, &spec.to)
    } else {
        (spec.to.clone(), vec![])
    };
    let recipients = damage_recipients(s, ctx, &to);
    // Rule 615.11: one shield each, unless one shield covers them all.
    let groups: Vec<Vec<(DamageTarget, i32)>> = match to {
        DamageTo::Several(_) => vec![recipients],
        _ => recipients.into_iter().map(|r| vec![r]).collect(),
    };
    // Rules 615.8 / 120.3: a shield on whatever the source would deal
    // damage to has no recipients to list.
    let groups = if spec.any_recipient {
        vec![vec![]]
    } else {
        groups
    };
    for group in groups {
        let listings = match group.first() {
            Some(&(_, listings)) => listings,
            None if spec.any_recipient || !matching_filters.is_empty() => 1,
            None => continue,
        };
        ctx.listings = listings;
        let amount = spec
            .amount
            .as_ref()
            .map(|a| amount(s, ctx, a).max(0) as u32);
        ctx.listings = 1;
        if amount == Some(0) {
            continue;
        }
        let mut players = vec![];
        let mut objects = vec![];
        for (t, _) in group {
            match t {
                DamageTarget::Player(p) => players.push(p),
                DamageTarget::Object(id) => objects.push(id),
            }
        }
        let shield = crate::state::PreventionShield {
            players,
            objects: objects.clone(),
            source,
            recheck: recheck.clone(),
            controller: ctx.controller,
            origin: Some(ctx.source),
            targets: ctx.chosen_targets().to_vec(),
            combat: spec.combat,
            next_only: spec.next_only,
            amount,
            action: spec.action.clone(),
            redirect_to,
            then: spec.then.clone(),
            any_recipient: spec.any_recipient,
            matching: matching_filters.clone(),
        };
        let timestamp = s.next_timestamp;
        s.next_timestamp += 1;
        // Rule 400.7: the shield is about these objects; it's forgotten
        // once none of them exists any more.
        let origin = Some(s.origin_in(ctx));
        s.continuous_effects.push(crate::state::ContinuousEffect {
            origin,
            kind: ContinuousEffectKind::PreventionShield(shield),
            affected: source.into_iter().chain(objects).collect(),
            duration: Duration::UntilEndOfTurn,
            timestamp,
            key: None,
        });
    }
}

/// Rule 107.1b: how much "+X" or "-X" changes a power or toughness. An X
/// read off an object ("where X is its power") or worked out ("-X/-X, where
/// X is 7 minus ...": `Amount::Scaled` by -1) is 0 when it's negative,
/// except in doubling (701.10c), which reads each creature's own value
/// (`Objects::Affected`, `Effect::double_power`).
fn pump_change(s: &GameState, ctx: &ResolutionContext, change: &Amount) -> i32 {
    match change {
        Amount::Quantity {
            of: Objects::Affected,
            ..
        } => amount(s, ctx, change),
        Amount::Quantity { .. } | Amount::Aggregate { .. } => amount(s, ctx, change).max(0),
        Amount::Scaled(x, times) => {
            let x = match x.as_ref() {
                Amount::Minus(..) | Amount::Plus(..) => amount(s, ctx, x).max(0),
                x => pump_change(s, ctx, x),
            };
            x * times
        }
        _ => amount(s, ctx, change),
    }
}

/// Rule 611.2c: `to` without its `Each(filter)` parts, and those filters
/// (resolved now: "you", the chosen values), for a shield that judges them
/// as the damage would be dealt.
fn judged_as_dealt(
    s: &GameState,
    ctx: &ResolutionContext,
    to: &DamageTo,
) -> (DamageTo, Vec<crate::target::ObjectFilter>) {
    let resolve = |f: &crate::target::ObjectFilter| ctx.capture(s, f);
    match to {
        DamageTo::Each(filter) => (DamageTo::Several(vec![]), vec![resolve(filter)]),
        DamageTo::Several(all) if all.iter().any(|t| matches!(t, DamageTo::Each(_))) => {
            let mut rest = vec![];
            let mut filters = vec![];
            for t in all {
                match t {
                    DamageTo::Each(filter) => filters.push(resolve(filter)),
                    other => rest.push(other.clone()),
                }
            }
            (DamageTo::Several(rest), filters)
        }
        other => (other.clone(), vec![]),
    }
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
        // Rule 608.2c: follow the instructions in the order written.
        Effect::Sequence(effects) => {
            for e in effects.iter().rev() {
                queue.push_front(e.clone());
            }
        }
        // Rule 608.2a (intervening if) and conditional text ("if kicked").
        Effect::If {
            condition,
            then,
            otherwise,
        } => {
            if condition_holds_with(s, condition, ctx) {
                queue.push_front((**then).clone());
            } else if let Some(otherwise) = otherwise {
                queue.push_front((**otherwise).clone());
            }
        }
        // Rule 608.2d: "your choice of" is made now, by the controller.
        Effect::ChoiceOf(options) => {
            // An option that's impossible can't be chosen: counters that
            // can't be removed, a draw by a player who can't draw (121.3a).
            let barred = |e: &Effect| {
                let e = match e {
                    Effect::Worded { effect, .. } => effect,
                    e => e,
                };
                let Effect::RemoveCounters { from, counter, .. } = e else {
                    return false;
                };
                let ids = object_ids(s, ctx, from);
                !ids.is_empty() && ids.iter().all(|id| s.cant_lose_counters(*id, counter))
            };
            let options: Vec<Effect> = options
                .iter()
                .filter(|e| !barred(e) && !impossible(s, ctx, e))
                .cloned()
                .collect();
            if options.len() <= 1 {
                if let Some(only) = options.first() {
                    queue.push_front(only.clone());
                }
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.chooser.or(ctx.that_player).unwrap_or(ctx.controller),
                choice: EffectChoice::ChoiceOf { options },
            };
        }
        // Rule 603.5 / 608.2d: "you may" is decided now, by the controller
        // (121.3: "you may draw" may be chosen with an empty library).
        // "You may" — or, inside "each player ...", "that player may".
        Effect::Optional { effect } => {
            // An option that's impossible can't be chosen.
            if impossible(s, ctx, effect) {
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.chooser.or(ctx.that_player).unwrap_or(ctx.controller),
                choice: EffectChoice::Optional {
                    text: ctx.text.clone(),
                    effect: effect.clone(),
                },
            };
        }
        // "Each player ..." with "that player" bound for the inner effect
        // (rule 101.4: in APNAP order).
        // Rule 101.4: each player in APNAP order, each making their own
        // choices in turn (701.23i: players searching at once choose in
        // APNAP order).
        Effect::ForEachPlayer {
            players: who,
            effect,
        } => {
            let previous = ctx.that_player;
            for p in players(s, ctx, *who).into_iter().rev() {
                queue.push_front(Effect::BindPlayer(previous));
                queue.push_front(crate::name::one_pass(effect));
                queue.push_front(Effect::BindPlayer(Some(p)));
            }
        }
        // Rules 101.4 / 608.2e: everyone decides before anything is done.
        Effect::EachPlayerMay {
            players: who,
            effect,
        } => {
            ctx.who_do.clear();
            let previous = ctx.that_player;
            for p in players(s, ctx, *who) {
                // Rules 701.23 / 101.2, as for `Effect::Optional`.
                ctx.that_player = Some(p);
                if impossible(s, ctx, effect) {
                    continue;
                }
                let question = Decision::EffectChoice {
                    player: p,
                    choice: EffectChoice::Optional {
                        text: ctx.text.clone(),
                        effect: Box::new(as_asked(effect)),
                    },
                };
                match ask(s, question, Shown::Now, |_, answer| yes_or_no(answer)) {
                    Some(true) => ctx.who_do.push(p),
                    Some(false) => {}
                    None => return Progress::Continue,
                }
            }
            ctx.that_player = previous;
            queue.push_front((**effect).clone());
        }
        Effect::BindPlayer(p) => ctx.that_player = *p,
        // Rule 101.4: every player chooses before anything happens.
        Effect::OnceAllHaveChosen(effect) => {
            let theirs = Effect::Sequence(vec![
                Effect::BindPlayer(ctx.that_player),
                (**effect).clone(),
            ]);
            match queue.iter_mut().find_map(|e| match e {
                Effect::WhatTheyChose(chosen) => Some(chosen),
                _ => None,
            }) {
                Some(chosen) => chosen.push(theirs),
                None => queue.push_front((**effect).clone()),
            }
        }
        Effect::WhatTheyChose(chosen) => {
            queue.push_front(Effect::BindPlayer(ctx.that_player));
            for theirs in chosen.iter().rev() {
                queue.push_front(theirs.clone());
            }
        }
        // Rule 701.38.
        Effect::Vote { on, secretly, step } => {
            if let Some((player, choice)) =
                crate::mechanics::vote::step(s, ctx, queue, on, *secretly, step)
            {
                return Progress::Pause { player, choice };
            }
        }
        Effect::ForEachVote { choice, effect } => {
            let previous = ctx.that_player;
            let votes = ctx.votes.iter().rev();
            for vote in votes.filter(|v| v.vote == crate::mechanics::vote::VoteFor::Choice(*choice))
            {
                queue.push_front(Effect::BindPlayer(previous));
                queue.push_front(crate::name::one_pass(effect));
                queue.push_front(Effect::BindPlayer(Some(vote.voter)));
            }
        }
        // Rule 608.2c: once per object, "it" bound to each in turn.
        Effect::ForEachObject { what, effect } => {
            let previous = ctx.affected;
            for id in object_ids(s, ctx, what).into_iter().rev() {
                queue.push_front(Effect::BindAffected(previous));
                queue.push_front(crate::name::one_pass(effect));
                queue.push_front(Effect::BindAffected(Some(id)));
            }
        }
        Effect::BindAffected(id) => ctx.affected = *id,
        // Rules 608.2d / 700.2e: another player makes the choices the
        // effect offers; with no such player (one who left the game), the
        // effect's usual chooser does.
        Effect::ChosenBy { chooser, effect } => {
            let previous = ctx.chooser;
            let p = players(s, ctx, *chooser).first().copied();
            queue.push_front(Effect::BindChooser(previous));
            queue.push_front((**effect).clone());
            queue.push_front(Effect::BindChooser(p.or(previous)));
        }
        Effect::BindChooser(p) => ctx.chooser = *p,
        // Rule 608.2d: the guess is made; what follows it is the
        // controller's to choose.
        Effect::ChooseKind { then, .. } => queue.push_front((**then).clone()),
        Effect::Guess { then, .. } => {
            guessed_or_made_piles(s, ctx, ctx.chooser.unwrap_or(ctx.controller));
            queue.push_front((**then).clone());
            queue.push_front(Effect::BindChooser(None));
        }
        // Rule 608.2c: the player the instruction names performs it, and
        // makes its choices (608.2d).
        Effect::PerformedBy { player, effect } => {
            let (previous, previous_chooser) = (ctx.performer, ctx.chooser);
            let named = players(s, ctx, *player);
            let p = named.first().copied();
            queue.push_front(Effect::BindChooser(previous_chooser));
            queue.push_front(Effect::BindPerformer(previous));
            queue.push_front(Effect::BindPerformers(ctx.performers.clone()));
            queue.push_front((**effect).clone());
            queue.push_front(Effect::BindPerformers(if named.len() > 1 {
                named
            } else {
                vec![]
            }));
            queue.push_front(Effect::BindPerformer(p.or(previous)));
            queue.push_front(Effect::BindChooser(p.or(previous_chooser)));
        }
        Effect::BindPerformer(p) => ctx.performer = *p,
        Effect::BindPerformers(all) => ctx.performers = all.clone(),
        // Rules 608.2d / 105.1: "choose a color".
        // Rule 607.2: the source remembers what was chosen last, while it's
        // the object that chose it (400.7).
        Effect::AttachToPlayer(to) => {
            let mut attached = 0;
            for id in object_ids(s, ctx, &to.what) {
                attached += attach_as_instructed(s, ctx, id, to) as i32;
            }
            ctx.last_count = Some(attached);
        }
        // Rules 701.3a / 303.4j: one that can't enchant them stays where it
        // is; 701.3b: nor does one move that's already on them.
        Effect::AttachToThatPlayer { what, player } => {
            let Some(player) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            for id in object_ids(s, ctx, what) {
                if zones::can_enchant_player(s, id, player)
                    && s.object(id).and_then(|o| o.attached_to_player) != Some(player)
                {
                    zones::attach_to_player(s, id, player);
                }
            }
        }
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
                if *not_chosen_before && let Some(o) = super::source_to_note_on(s, ctx.source) {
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
        // Rule 608.2d: the controller divides the counters among any number
        // of the untargeted objects, each chosen one getting at least one.
        // Rule 608.2d: the damage is divided among untargeted objects as it
        // resolves, each chosen one dealt at least 1.
        Effect::DivideDamage {
            from,
            among,
            amount: a,
        } => {
            let Some(source) = object_ids(s, ctx, from).first().copied() else {
                return Progress::Continue;
            };
            let n = amount(s, ctx, a).max(0) as u32;
            let candidates: Vec<ObjectId> = object_ids(s, ctx, among)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
                .collect();
            match candidates.as_slice() {
                _ if n == 0 => {}
                [] => {}
                // Only one way to divide it.
                [only] => {
                    let first_event = s.history.this_turn.len();
                    let to = DamageTarget::Object(*only);
                    crate::engine::damage::deal_simultaneously(
                        s,
                        vec![(source, to, n as i32, false)],
                    );
                    crate::engine::damage::dealt_at_once(s, first_event);
                }
                _ => {
                    return Progress::Pause {
                        player: ctx.chooser.unwrap_or(ctx.controller),
                        choice: EffectChoice::DivideDamage {
                            source,
                            candidates,
                            amount: n,
                            wanted: ctx.wanted_among(s, among),
                        },
                    };
                }
            }
        }
        Effect::DistributeCounters {
            among,
            counter,
            count,
        } => {
            let n = amount(s, ctx, count).max(0) as u32;
            let candidates = matching(s, ctx, among);
            match candidates.as_slice() {
                _ if n == 0 => ctx.last_chosen = vec![],
                [] => ctx.last_chosen = vec![],
                // Only one way to divide them.
                [only] => {
                    crate::engine::resolve::put_counters(s, *only, counter, n, ctx.controller);
                    ctx.last_chosen = vec![*only];
                }
                _ => {
                    return Progress::Pause {
                        player: ctx.chooser.unwrap_or(ctx.controller),
                        choice: EffectChoice::DistributeCounters {
                            candidates,
                            counter: counter.clone(),
                            count: n,
                            wanted: ctx.wanted(s, among, ctx.controller),
                        },
                    };
                }
            }
        }
        Effect::Repeat { times, effect } => {
            for _ in 0..amount(s, ctx, times).max(0) {
                queue.push_front(crate::name::one_pass(effect));
            }
        }
        // Rule 608.2c: the process, then whether to repeat it.
        // Rule 404.2: each named player arranges their graveyard, in turn.
        Effect::ArrangeGraveyard(who) => {
            let mut players = super::context::players(s, ctx, *who).into_iter();
            if let Some(p) = players.next() {
                let rest: Vec<PlayerId> = players.collect();
                for q in rest.into_iter().rev() {
                    queue.push_front(Effect::ArrangeGraveyard(PlayerRef::Specific(q)));
                }
                let cards = s.player(p).graveyard.clone();
                if cards.len() > 1 {
                    return Progress::Pause {
                        player: p,
                        choice: EffectChoice::ArrangeGraveyard { cards },
                    };
                }
            }
        }
        // Rule 404.2: no player chooses the order.
        Effect::ReorderGraveyardAtRandom(who) => {
            for p in players(s, ctx, *who) {
                let mut cards = std::mem::take(&mut s.player_mut(p).graveyard);
                s.rng.shuffle(&mut cards);
                s.player_mut(p).graveyard = cards;
                s.log(msg!(
                    "log-arranges-graveyard-at-random",
                    player = s.player_arg(p)
                ));
            }
        }
        Effect::RepeatWhile {
            effect: inner,
            condition,
        } => {
            // Rule 608.2c: a pass of the process begins (`Window::ThisProcess`).
            ctx.process_from = Some(s.history.this_turn.len() as u32);
            queue.push_front(Effect::when(condition.clone(), effect.clone()));
            queue.push_front(crate::name::one_pass(inner));
        }
        // Rule 608.2c: a process that says itself when to repeat.
        Effect::Process(inner) => {
            ctx.process = Some(inner.clone());
            ctx.process_from = Some(s.history.this_turn.len() as u32);
            queue.push_front(crate::name::one_pass(inner));
        }
        Effect::RepeatProcess => {
            if let Some(process) = ctx.process.clone() {
                queue.push_front(Effect::Process(process));
            }
        }
        // Rules 608.2c / 608.2d: the process, then the choice to do it
        // again (by paying, 118.12, when it says so).
        Effect::MayRepeat { effect: inner, pay } => {
            let again = Box::new(effect.clone());
            let ask = match pay {
                None => Effect::Optional { effect: again },
                Some(cost) => Effect::PayOrElse {
                    payer: crate::effect::PlayerRef::Controller,
                    cost: cost.clone(),
                    then: Some(again),
                    otherwise: None,
                },
            };
            queue.push_front(ask);
            queue.push_front(crate::name::one_pass(inner));
        }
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
        Effect::StartNaming => ctx.start_naming(),
        Effect::Name(_) | Effect::JoinName(_) => ctx.name_done(effect),
        Effect::Call { name, what } => {
            let objects = object_ids(s, ctx, what);
            ctx.call(*name, Outcome::of(objects));
        }
        // Rule 608.2h: determined once.
        Effect::CallAmount { name, amount: n } => {
            let outcome = Outcome {
                count: amount(s, ctx, n),
                ..Outcome::default()
            };
            ctx.call(*name, outcome);
        }
        Effect::Known(known) => {
            for (name, outcome) in known {
                ctx.call(*name, outcome.clone());
            }
        }
        Effect::LastMovedAre(ids) => ctx.last_moved = ids.clone(),
        Effect::LastChosenAre(ids) => ctx.last_chosen = ids.clone(),
        Effect::TrackedAre(ids) => ctx.tracked = ids.clone(),
        Effect::PaidForCostAre(ids) => ctx.paid_for_cost = ids.clone(),
        Effect::LastSacrificedIs(id) => ctx.last_sacrificed = Some(*id),
        Effect::TargetWindow(window) => {
            let all = ctx
                .all_targets
                .take()
                .unwrap_or_else(|| ctx.targets.clone());
            match window {
                Some((start, len)) => {
                    ctx.targets = all.iter().skip(*start).take(*len).cloned().collect();
                    ctx.all_targets = Some(all);
                    ctx.target_window_start = *start;
                }
                None => {
                    ctx.targets = all;
                    ctx.target_window_start = 0;
                }
            }
        }
        // Rules 608.2d / 120.1: the controller chooses the player or one of
        // their planeswalkers.
        Effect::DealDamageToPlayerOrPlaneswalker {
            from,
            player,
            amount: a,
        } => {
            let Some(player) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            let planeswalkers: Vec<ObjectId> = s
                .battlefield
                .iter()
                .copied()
                .filter(|id| {
                    s.object(*id).is_some_and(|o| o.controller == player)
                        && s.characteristics_arc(*id)
                            .is_some_and(|c| c.has_type(crate::card::CardType::Planeswalker))
                })
                .collect();
            if planeswalkers.is_empty() {
                queue.push_front(Effect::DealDamage {
                    from: from.clone(),
                    to: DamageTo::Players(PlayerRef::Specific(player)),
                    amount: a.clone(),
                });
            } else {
                return Progress::Pause {
                    player: ctx.chooser.unwrap_or(ctx.controller),
                    choice: EffectChoice::DamageRecipient {
                        player,
                        planeswalkers,
                        from: from.clone(),
                        amount: a.clone(),
                    },
                };
            }
        }
        Effect::DealDamage {
            from,
            to,
            amount: a,
        } => {
            deal_damage_at_once(s, ctx, &[(from, vec![(to.clone(), a.clone())])]);
        }
        Effect::DealDamageAtOnce { from, parts, also } => {
            let groups: Vec<(&Objects, Vec<(DamageTo, Amount)>)> =
                std::iter::once((from, parts.clone()))
                    .chain(
                        also.iter()
                            .map(|(f, to, a)| (f, vec![(to.clone(), a.clone())])),
                    )
                    .collect();
            deal_damage_at_once(s, ctx, &groups);
        }
        Effect::DealDamageWithExcessTo {
            from,
            to,
            amount: a,
            excess_to,
        } => {
            let Some(source) = damage_sources(s, ctx, from).first().copied() else {
                return Progress::Continue;
            };
            let first_event = s.history.this_turn.len();
            let n = amount(s, ctx, a).max(0);
            // Rules 120.4a / 120.10: the damage beyond lethal is the
            // excess, dealt to the other recipient instead, at the same
            // time (one damage event).
            ctx.last_excess = 0;
            let mut dealt = vec![];
            for id in object_ids(s, ctx, to) {
                let lethal = excess_threshold(s, source, id).map_or(n, |t| n.min(t.max(0)));
                dealt.push((DamageTarget::Object(id), lethal));
                if n > lethal
                    && let Some(p) = players(s, ctx, *excess_to).first().copied()
                {
                    dealt.push((DamageTarget::Player(p), n - lethal));
                    ctx.last_excess += n - lethal;
                }
            }
            crate::engine::damage::deal_simultaneously(
                s,
                dealt
                    .into_iter()
                    .map(|(target, n)| (source, target, n, false))
                    .collect(),
            );
            crate::engine::damage::dealt_at_once(s, first_event);
            ctx.last_damaged = damaged_since(s, first_event);
            ctx.last_count = Some(damage_dealt_since(s, first_event, &[source]));
        }
        Effect::Fight { a, b } => {
            let first_event = s.history.this_turn.len();
            if let (Some(a), Some(b)) = (
                object_ids(s, ctx, a).first().copied(),
                object_ids(s, ctx, b).first().copied(),
            ) {
                // Rule 120.4b: the excess damage the second one was dealt.
                ctx.last_excess = fight(s, &[(a, b)]);
            } else {
                ctx.last_excess = 0;
            }
            crate::engine::damage::dealt_at_once(s, first_event);
            ctx.last_damaged = damaged_since(s, first_event);
        }
        Effect::FightDifferentOnes { fighters, others } => {
            let fighters = object_ids(s, ctx, fighters);
            let others = object_ids(s, ctx, others);
            let Some(pairs) = pair_off(s, ctx.controller, fighters, others) else {
                return Progress::Continue;
            };
            let first_event = s.history.this_turn.len();
            ctx.last_excess = fight(s, &pairs);
            crate::engine::damage::dealt_at_once(s, first_event);
            ctx.last_damaged = damaged_since(s, first_event);
        }
        Effect::GainLife { player, amount: a } => {
            let n = amount(s, ctx, a);
            let mut total = 0;
            for p in players(s, ctx, *player) {
                total += gain_life(s, p, n, Some(ctx.source), Some(ctx.controller));
            }
            ctx.last_count = Some(total);
        }
        // Rules 119.3 / 119.9: one life gain per player, a player listed
        // twice gaining twice as much at once.
        Effect::GainLifeEach {
            players: who,
            amount: a,
        } => {
            let n = amount(s, ctx, a);
            let mut gains: Vec<(PlayerId, i32)> = vec![];
            for p in who.iter().flat_map(|w| players(s, ctx, *w)) {
                match gains.iter_mut().find(|(q, _)| *q == p) {
                    Some(g) => g.1 += n,
                    None => gains.push((p, n)),
                }
            }
            let mut total = 0;
            for (p, n) in gains {
                total += gain_life(s, p, n, Some(ctx.source), Some(ctx.controller));
            }
            ctx.last_count = Some(total);
        }
        Effect::LoseLife { player, amount: a } => {
            // Rule 608.2c: told to each of several players, each one's
            // number is their own ("each player loses half their life"),
            // all computed before anyone loses any.
            let each: Vec<(PlayerId, i32)> = players(s, ctx, *player)
                .into_iter()
                .map(|p| {
                    if player.is_each() {
                        let mut bound = ctx.clone();
                        bound.that_player = Some(p);
                        (p, amount(s, &bound, a))
                    } else {
                        (p, amount(s, ctx, a))
                    }
                })
                .collect();
            let mut total = 0;
            for (p, n) in each {
                total += lose_life(s, p, n, ctx.controller);
            }
            ctx.last_count = Some(total);
        }
        Effect::DrawCards { player, count } => {
            let n = amount(s, ctx, count).max(0);
            // Rule 121.2c: several players draw in APNAP order (`players`
            // lists them that way), each finishing before the next.
            // Rule 121.2: one at a time, so a replaced draw (121.6b) is
            // completed before the next. The cards drawn are "it" / "those
            // cards" for what follows; 121.6c / 614.11b: a replaced draw
            // draws none, so nothing more happens to a card for it.
            // How many "cards drawn this way" there are does count the ones
            // the player drew because of an effect in place of the draws.
            let mut drawn = vec![];
            let mut count = 0;
            for p in players(s, ctx, *player) {
                let before = s.cards_drawn_this_turn(p);
                drawn.extend(zones::draw_cards(s, p, n as u32, &ctx.applied_replacements));
                count += s.cards_drawn_this_turn(p).saturating_sub(before);
            }
            moved(s, ctx, drawn);
            ctx.last_count = Some(count as i32);
        }
        Effect::DrawAndReveal { player } => {
            let mut drawn = vec![];
            for p in players(s, ctx, *player) {
                drawn.extend(zones::draw_and_reveal(s, p, &ctx.applied_replacements));
            }
            moved(s, ctx, drawn);
        }
        // Rule 614.1a: a replacement effect's instructions, in its context.
        Effect::InContext { ctx: inner, effect } => {
            let mut inner = (**inner).clone();
            inner.immediate = ctx.immediate;
            let outer = std::mem::replace(ctx, inner);
            queue.push_front(Effect::RestoreContext(Box::new(outer)));
            queue.push_front((**effect).clone());
        }
        Effect::RestoreContext(outer) => *ctx = (**outer).clone(),
        Effect::Discard { player, count } => {
            // Rule 101.4: each player chooses in APNAP order, then the cards
            // are all discarded at once.
            begin_simultaneous(s, ctx, *player, crate::state::SimultaneousAction::Discard);
            let Some(p) = per_instructed_player(s, ctx, *player, queue, |p| Effect::Discard {
                player: PlayerRef::Specific(p),
                count: count.clone(),
            }) else {
                return Progress::Continue;
            };
            let hand = s.player(p).hand.clone();
            let count = count
                .as_ref()
                .map(|n| amount(s, ctx, n).max(0) as usize)
                .unwrap_or(hand.len());
            // Rule 101.2: "your opponents can't cause you to discard".
            if count == 0 || s.cant_cause(p, ctx.controller, CausedAction::Discard, None) {
                player_discards(s, ctx, p, vec![], vec![]);
                return Progress::Continue;
            }
            if hand.len() <= count {
                // "The discarded cards" (400.7j) for what follows.
                return discard_named(s, ctx, p, hand);
            } else {
                // Rule 701.9b: the discarding player chooses.
                return Progress::Pause {
                    player: p,
                    choice: EffectChoice::Discard {
                        count,
                        optional: false,
                        up_to: false,
                        then: None,
                        otherwise: None,
                    },
                };
            }
        }
        Effect::DiscardAnyNumber { player, max } => {
            begin_simultaneous(s, ctx, *player, crate::state::SimultaneousAction::Discard);
            let Some(p) =
                per_instructed_player(s, ctx, *player, queue, |p| Effect::DiscardAnyNumber {
                    player: PlayerRef::Specific(p),
                    max: max.clone(),
                })
            else {
                return Progress::Continue;
            };
            let hand = s.player(p).hand.len();
            // Rule 701.9b: "up to N", N computed now (608.2h).
            let most = max
                .as_ref()
                .map_or(hand, |m| (amount(s, ctx, m).max(0) as usize).min(hand));
            if most == 0 {
                player_discards(s, ctx, p, vec![], vec![]);
                return Progress::Continue;
            }
            // Rule 701.9b: the player chooses any number of their cards.
            return Progress::Pause {
                player: p,
                choice: EffectChoice::Discard {
                    count: most,
                    optional: true,
                    up_to: true,
                    then: None,
                    otherwise: None,
                },
            };
        }
        Effect::DiscardAtRandom { player, count }
        | Effect::DiscardMatchingAtRandom { player, count, .. } => {
            begin_simultaneous(s, ctx, *player, crate::state::SimultaneousAction::Discard);
            let filter = match effect {
                Effect::DiscardMatchingAtRandom { filter, .. } => Some(filter.clone()),
                _ => None,
            };
            let for_one = |p| {
                let (player, count) = (PlayerRef::Specific(p), count.clone());
                match filter.clone() {
                    Some(filter) => Effect::DiscardMatchingAtRandom {
                        player,
                        filter,
                        count,
                    },
                    None => Effect::DiscardAtRandom { player, count },
                }
            };
            let Some(p) = per_instructed_player(s, ctx, *player, queue, for_one) else {
                return Progress::Continue;
            };
            // Rule 701.9b: a random discard; nobody chooses. Rule 608.2h:
            // how many is computed now.
            let count = amount(s, ctx, count).max(0);
            let mut hand = s.player(p).hand.clone();
            if let Some(f) = &filter {
                let asker = Asker::of(ctx);
                hand.retain(|id| targets::object_matches(s, f, *id, asker));
            }
            let mut picked = vec![];
            for _ in 0..count {
                if hand.is_empty() {
                    break;
                }
                picked.push(hand.remove(s.rng.below(hand.len() as u64) as usize));
            }
            let before = s.history.this_turn.len();
            let progress = discard_named(s, ctx, p, picked);
            // Rule 701.9b: recorded if any card was (one the player may put
            // on top of their library instead is discarded all the same).
            let discarded = s.history.this_turn.since(before);
            if matches!(progress, Progress::Pause { .. })
                || discarded
                    .iter()
                    .any(|e| matches!(e, crate::event::GameEvent::Discarded { .. }))
            {
                chose_at_random(s, p, crate::event::RandomChoice::Discard);
            }
            return progress;
        }
        Effect::DiscardChosen { player, cards } => {
            let hand = &s.player(*player).hand;
            let cards = cards.iter().copied().filter(|c| hand.contains(c)).collect();
            return discard_named(s, ctx, *player, cards);
        }
        Effect::PlayerSacrifices {
            player,
            filter,
            count,
        } => {
            // Rule 101.4: each player chooses in APNAP order, then the
            // permanents are all sacrificed at once.
            begin_simultaneous(s, ctx, *player, crate::state::SimultaneousAction::Sacrifice);
            let Some(p) =
                per_instructed_player(s, ctx, *player, queue, |p| Effect::PlayerSacrifices {
                    player: PlayerRef::Specific(p),
                    filter: filter.clone(),
                    count: count.clone(),
                })
            else {
                return Progress::Continue;
            };
            let count = amount(s, ctx, count).max(0) as usize;
            if count == 0 {
                player_sacrifices(s, ctx, p, vec![]);
                return Progress::Continue;
            }
            // Rule 701.21a: a player sacrifices only permanents they control;
            // 101.2: not one that can't be sacrificed.
            let candidates: Vec<ObjectId> =
                targets::matching_objects(s, filter, Asker::of(ctx).as_player(p))
                    .into_iter()
                    .filter(|id| s.object(*id).is_some_and(|o| o.controller == p))
                    .filter(|id| !s.cant_be_sacrificed(*id))
                    .collect();
            if candidates.len() <= count {
                player_sacrifices(s, ctx, p, candidates);
            } else {
                return Progress::Pause {
                    player: p,
                    choice: EffectChoice::Sacrifice {
                        count,
                        candidates,
                        optional: false,
                        then: None,
                        otherwise: None,
                        wanted: ctx.wanted(s, filter, p),
                    },
                };
            }
        }
        Effect::Sacrifice { what, player } => {
            // Rule 701.21a: a player can sacrifice only a permanent they
            // control; the instructed players skip the others.
            let instructed = player.map(|p| players(s, ctx, p));
            let what = object_ids(s, ctx, what);
            // Rule 608.2c: only what this instruction sacrifices is "that
            // creature" afterwards.
            ctx.last_sacrificed = None;
            let mut gone = vec![];
            // Rule 101.2: judged before any of them leaves.
            let (stay, what): (Vec<_>, Vec<_>) =
                what.into_iter().partition(|id| s.cant_be_sacrificed(*id));
            for id in stay {
                s.log(msg!("log-cant-be-sacrificed", card = s.name_arg(id)));
            }
            for id in what {
                if let Some(instructed) = &instructed
                    && !s
                        .object(id)
                        .is_some_and(|o| instructed.contains(&o.controller))
                {
                    continue;
                }
                if let Some(new) = zones::sacrifice(s, id) {
                    ctx.last_sacrificed = Some(new);
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::Destroy(what) => {
            // Rule 701.8: all destroyed simultaneously (collected first).
            let mut gone = vec![];
            for id in zones::regenerating_last(s, object_ids(s, ctx, what)) {
                if let Some(new) = zones::destroy_by_effect(s, id) {
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::Exile {
            what,
            until_source_leaves,
        } => {
            // Rule 701.13a: exile from whatever zone it's in. Later
            // instructions about "that card" find it in exile (400.7j).
            let mut gone = vec![];
            // Rule 400.7j: "[exile] the creatures sacrificed this way" finds
            // the cards the cost's permanents became.
            let ids = match what {
                Objects::PermanentsPaidForCost => ctx.paid_for_cost.clone(),
                _ => cards_to_move(s, ctx, what),
            };
            for id in exilable(s, ids) {
                if *until_source_leaves
                    && !s.object(ctx.source).is_some_and(|o| o.is_on_battlefield())
                {
                    // Rules 610.3a-b: "until this leaves the battlefield"
                    // when it already has (after the spell or ability was
                    // put on the stack or triggered): the object doesn't
                    // move. The source's id is gone even if the card came
                    // back, since that is a new object (400.7).
                    continue;
                }
                s.log(msg!("log-exiled", card = s.name_arg(id)));
                // Rule 405.1: a spell exiled from the stack takes its stack
                // entry with it (it isn't countered, 701.6a).
                take_spell_off_stack(s, id);
                if let Some(new) = zones::move_object(s, id, Zone::Exile) {
                    follow_target(ctx, what, id, new);
                    // Rule 713.8c: both cards of a melded permanent.
                    let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                    if *until_source_leaves && let Some(src) = s.object_mut(ctx.source) {
                        src.exiled_until_leaves.extend(cards);
                    }
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::ExileUntilLeaves { what, until } => {
            // Rule 610.3: the permanent whose leaving returns them, on the
            // battlefield now; 610.3a: if it has already left, nothing is
            // exiled.
            let host = object_ids(s, ctx, until)
                .first()
                .copied()
                .filter(|h| s.object(*h).is_some_and(|o| o.is_on_battlefield()));
            let Some(host) = host else {
                moved(s, ctx, vec![]);
                return Progress::Continue;
            };
            let mut gone = vec![];
            let ids = cards_to_move(s, ctx, what);
            for id in exilable(s, ids) {
                s.log(msg!("log-exiled", card = s.name_arg(id)));
                take_spell_off_stack(s, id);
                if let Some(new) = zones::move_object(s, id, Zone::Exile) {
                    follow_target(ctx, what, id, new);
                    let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                    if let Some(h) = s.object_mut(host) {
                        h.exiled_until_leaves.extend(cards);
                    }
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::ExileUntilEvent { what, until } => {
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                s.log(msg!("log-exiled", card = s.name_arg(id)));
                take_spell_off_stack(s, id);
                if let Some(new) = zones::move_object(s, id, Zone::Exile) {
                    follow_target(ctx, what, id, new);
                    let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                    s.exiled_until.push(crate::state::ExiledUntil {
                        cards,
                        until: until.clone(),
                        source: ctx.source,
                        controller: ctx.controller,
                    });
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::FromOutsideGame {
            filter,
            to,
            or_choose,
            count,
        } => {
            // Rule 400.11c: cards outside the game are looked at only by an
            // effect that can bring them in, by their characteristics.
            let player = ctx.controller;
            // Rule 406.3: "or choose a face-up [card] you own in exile".
            let objects: Vec<ObjectId> = or_choose
                .as_ref()
                .map(|f| matching(s, ctx, f))
                .unwrap_or_default();
            let candidates: Vec<usize> = s
                .outside_to_choose(player)
                .iter()
                .enumerate()
                .filter(|(_, card)| {
                    targets::card_matches(s, filter, card, Asker::of(ctx).as_player(player))
                })
                .map(|(i, _)| i)
                .collect();
            if !candidates.is_empty() || !objects.is_empty() {
                return Progress::Pause {
                    player,
                    choice: EffectChoice::FromOutsideGame {
                        player,
                        candidates,
                        to: *to,
                        objects,
                        remaining: (*count).max(1),
                        wanted: ctx.wanted(s, filter, player),
                    },
                };
            }
        }
        // Rule 701.48a: learning, or what replaces it (614.1a).
        Effect::Learn => {
            let learning = crate::mechanics::learn::learn(s, ctx);
            queue.push_front(learning);
        }
        Effect::RevealFromOutsideGame { count, chooser } => {
            return reveal_from_outside_game(s, ctx, *count, *chooser);
        }
        Effect::SearchLibraryAndOutsideGame { .. } => {
            return search_with_outside_game(s, ctx, effect, queue);
        }
        Effect::Reveal(what) => {
            let ids = object_ids(s, ctx, what);
            for id in &ids {
                // Rule 701.20a: a face-down permanent is shown for what it
                // is (708.12).
                match s.object(*id).filter(|o| o.face_down) {
                    Some(o) => s.log(msg!(
                        "log-revealed-as",
                        what = o.name_arg(),
                        card = Arg::name(o.card.name.clone())
                    )),
                    None => s.log(msg!("log-revealed", card = s.name_arg(*id))),
                }
            }
            crate::visibility::show(s, &ids, None, RevealEnds::Effect);
            // Rule 608.2c: "the cards revealed this way".
            ctx.last_revealed = ids;
        }
        // Rule 701.20e: a look shows the cards to that player only (the
        // log doesn't name them).
        // Rule 406.3: they may keep looking while the cards stay exiled.
        Effect::MayLookWhileExiled { what, player } => {
            let ids = object_ids(s, ctx, what);
            if let Some(p) = players(s, ctx, *player).first().copied() {
                crate::visibility::show(s, &ids, Some(p), RevealEnds::LeavesZone);
            }
        }
        Effect::LookAt { what, player } => {
            let ids = object_ids(s, ctx, what);
            if let Some(p) = players(s, ctx, *player).first().copied() {
                s.log(msg!(
                    "log-looks-at",
                    player = s.player_arg(p),
                    count = ids.len()
                ));
                crate::visibility::show(s, &ids, Some(p), RevealEnds::Effect);
            }
        }
        Effect::ExileFaceDown(what) | Effect::ExileFaceDownWithSource(what) => {
            // Rules 406.3 / 406.3a: exiled face down, the card has no
            // characteristics while it stays there; any zone change makes
            // it a new, face-up object (400.7).
            let with_source = matches!(effect, Effect::ExileFaceDownWithSource(_));
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                // Rule 406.3: the player instructed or allowed to look at
                // the card in a hidden zone (a library card they looked
                // at, a hand an effect showed them) and exiling it face
                // down may keep looking at it while it remains exiled; not
                // for having seen their own hand (no player may look at a
                // hand exiled face down), nor a public card.
                let looked = s
                    .object(id)
                    .is_some_and(|o| matches!(o.zone, Zone::Hand(_) | Zone::Library(_)))
                    && s.looked_at_by_instruction(id, ctx.controller);
                if let Some(new) = zones::exile_face_down(s, id) {
                    if looked {
                        crate::visibility::show(
                            s,
                            &[new],
                            Some(ctx.controller),
                            RevealEnds::LeavesZone,
                        );
                    }
                    // Rules 607.1 / 607.2a: the source remembers it for its
                    // linked ability.
                    if with_source {
                        // Rule 713.8c: both cards of a melded permanent.
                        let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                        link_to_source(s, ctx.source, |src| {
                            src.exiled_with.extend(cards.iter().copied())
                        });
                    }
                    gone.push(new);
                }
            }
            s.log(msg!("log-exiled-face-down", count = gone.len()));
            moved(s, ctx, gone);
        }
        Effect::ShufflePile(what) => {
            // Rule 406.3: once part of a pile that's shuffled, a face-down
            // card can't be looked at for having been looked at before.
            let mut pile = cards_to_move(s, ctx, what);
            if !pile.is_empty() {
                guessed_or_made_piles(s, ctx, ctx.controller);
            }
            s.rng.shuffle(&mut pile);
            for id in &pile {
                if let Some(o) = s.object_mut(*id).filter(|o| o.face_down) {
                    o.revealed
                        .retain(|r| r.until != RevealEnds::LeavesZone || r.to.is_none());
                }
            }
            s.log(msg!("log-face-down-pile-shuffled", count = pile.len()));
            moved(s, ctx, pile);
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
        Effect::PutIntoGraveyard(what) => {
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                if let Some(owner) = s.object(id).map(|o| o.owner)
                    && let Some(new) = zones::move_object(s, id, Zone::Graveyard(owner))
                {
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::ExileWithSource(what) => {
            // Rules 607.1 / 607.2a: the source remembers the cards so its
            // linked ability can find "the exiled card".
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                s.log(msg!("log-exiled", card = s.name_arg(id)));
                // Rule 405.1: a spell exiled from the stack takes its stack
                // entry with it ("whenever a player casts ..., exile it").
                take_spell_off_stack(s, id);
                if let Some(new) = zones::move_object(s, id, Zone::Exile) {
                    // Rule 713.8c: both cards of a melded permanent.
                    let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                    link_to_source(s, ctx.source, |src| {
                        src.exiled_with.extend(cards.iter().copied());
                    });
                    ctx.follow(id, new);
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
            // Rule 611.2a: "until you exile another card with [this]".
            zones::end_lapsed_durations(s);
        }
        Effect::PutIntoCombatAttacking(what)
        | Effect::PutIntoCombatAttackingPlayerOrPlaneswalker { what, .. } => {
            let of = match effect {
                Effect::PutIntoCombatAttackingPlayerOrPlaneswalker { player, .. } => {
                    let Some(p) = players(s, ctx, *player).first().copied() else {
                        s.entering_attacking = None;
                        return Progress::Continue;
                    };
                    Some(p)
                }
                _ => None,
            };
            // Rule 508.4: those that entered attacking with a choice of
            // what to attack are asked now, with the rest.
            let entered = s.entering_attacking.take().unwrap_or_default().to_choose;
            let creatures: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| {
                    can_enter_combat_attacking(s, *id)
                        || (entered.contains(id) && s.object(*id).is_some_and(|o| o.is_attacking()))
                })
                .collect();
            if let Some((player, choice)) = attack_into_combat(s, creatures, of) {
                return Progress::Pause { player, choice };
            }
        }
        Effect::PutIntoCombatBlocking { what, attacker } => {
            let Some(attacker) = object_ids(s, ctx, attacker).first().copied() else {
                return Progress::Continue;
            };
            let mut blocks = vec![];
            let mut newly_blocked = vec![];
            for blocker in object_ids(s, ctx, what) {
                // Rule 509.4a: the attacker must still be attacking the
                // blocker's controller (or their planeswalker); 506.3e: a
                // creature that can't block it this way never blocks.
                let defending = s
                    .object(attacker)
                    .and_then(|o| o.attacking)
                    .and_then(|t| crate::engine::combat::attack_target_controller(s, t));
                // Rule 506.3g: a battle never becomes a blocking creature
                // (that part of the effect does nothing).
                let battle = s
                    .characteristics_arc(blocker)
                    .is_some_and(|c| c.has_type(crate::card::CardType::Battle));
                let ok = s.is_creature(blocker)
                    && !battle
                    && !s.object(blocker).is_some_and(|o| o.in_combat())
                    && defending.is_some()
                    && defending == s.object(blocker).map(|o| o.controller);
                if !ok {
                    continue;
                }
                // Rule 509.4b: requirements and restrictions on declaring
                // blockers don't apply.
                s.object_mut(blocker).unwrap().blocking = vec![attacker];
                let obj = s.object_mut(attacker).unwrap();
                if !obj.blocked {
                    obj.blocked = true;
                    newly_blocked.push(attacker);
                }
                s.log(msg!(
                    "log-is-blocking",
                    blocker = s.name_arg(blocker),
                    attacker = s.name_arg(attacker)
                ));
                blocks.push((blocker, attacker));
            }
            if !blocks.is_empty() {
                // Rule 702.22h.
                crate::mechanics::banding::spread_blocks(s, &mut blocks, &mut newly_blocked);
                crate::engine::combat::fire_blocks(s, blocks, false, newly_blocked);
            }
        }
        Effect::Counter {
            target,
            exile_instead,
        } => {
            if let Some(id) = first_object(ctx, target) {
                counter_on_stack(
                    s,
                    ctx,
                    queue,
                    id,
                    exile_instead
                        .as_ref()
                        .map(|f| (f, CounteredDestination::Exile)),
                );
            }
        }
        Effect::CounterInstead { target, spells, to } => {
            if let Some(id) = ctx.object_target(*target) {
                counter_on_stack(s, ctx, queue, id, Some((spells, *to)));
            }
        }
        Effect::ChangeATargetTo { target, to } => {
            // Rule 115.7b: one target of that spell or ability becomes the
            // object, if that's a legal target for it (115.7a).
            let Some(id) = first_object(ctx, target) else {
                return Progress::Continue;
            };
            let Some(new) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            change_a_target_to(s, queue, id, new);
        }
        // Rule 115.7: the new target is picked at random among all the legal
        // ones, the one it has included (ruling); with no legal one, it
        // keeps the target it has.
        Effect::ReselectTargetAtRandom {
            target,
            every,
            not_objects,
            not_players,
        } => {
            let Some(id) = first_object(ctx, target) else {
                return Progress::Continue;
            };
            let Some(entry) = targets::stack_entry(s, id).cloned() else {
                return Progress::Continue;
            };
            let places = targets::chosen_places(&entry.target_specs, &entry.targets);
            if places.len() != 1 && !every {
                return Progress::Continue;
            }
            // Rule 115.7: each instance of the word "target" on its own.
            let mut chose = false;
            for place in places {
                chose |= reselect_at_random(s, ctx, id, &place, not_objects.as_ref(), *not_players);
            }
            if chose {
                chose_at_random(s, ctx.controller, crate::event::RandomChoice::Targets);
            }
        }
        Effect::SetTargetOf { entry, index, to } => {
            if let Some(e) = s.stack.iter_mut().find(|e| {
                matches!(e.source, StackSource::Spell(x) if x == *entry)
                    || e.ability_id == Some(*entry)
            }) && let Some(place) = targets::chosen_places(&e.target_specs, &e.targets)
                .into_iter()
                .find(|place| place.contains(index))
            {
                for i in place {
                    e.targets[i] = Target::Object(*to);
                }
                let what = e.clone();
                s.log(msg!(
                    "log-target-becomes",
                    card = s.entry_name(&what),
                    index = *index,
                    to = s.name_arg(*to)
                ));
                // Rule 115.1: it becomes the target.
                triggers::fire_became_targets(
                    s,
                    &[Target::Object(*to)],
                    *entry,
                    what.controller,
                    !what.is_spell(),
                    &[],
                );
            }
        }
        Effect::CounterAll {
            spells,
            abilities,
            unless_pays,
        } => {
            // Rule 701.6a: every matching spell and ability on the stack,
            // judged as this instruction begins.
            let mut chosen: Vec<ObjectId> = vec![];
            let mut controllers: Vec<PlayerId> = vec![];
            for e in &s.stack {
                match &e.source {
                    StackSource::Spell(id) => {
                        if spells
                            .as_ref()
                            .is_some_and(|f| targets::object_matches(s, f, *id, Asker::of(ctx)))
                        {
                            chosen.push(*id);
                            controllers.push(e.controller);
                        }
                    }
                    StackSource::Ability { .. } => {
                        if let Some(id) = e.ability_id
                            && abilities.is_some_and(|who| {
                                GameState::who_ok(who, e.controller, ctx.controller)
                            })
                        {
                            chosen.push(id);
                            controllers.push(e.controller);
                        }
                    }
                }
            }
            // Rules 118.12 / 101.4: "unless its controller pays": each
            // controller in APNAP order decides for each of theirs (the
            // topmost first), then those not paid for are countered at the
            // same time.
            if let Some(cost) = unless_pays {
                let order = s.apnap_order();
                let mut items: Vec<(ObjectId, PlayerId)> =
                    chosen.into_iter().zip(controllers).rev().collect();
                items.sort_by_key(|(_, p)| order.iter().position(|q| q == p));
                ctx.last_chosen = vec![];
                queue.push_front(Effect::CounterUnpaid);
                for (id, p) in items.into_iter().rev() {
                    queue.push_front(Effect::PayOrElse {
                        payer: PlayerRef::Specific(p),
                        cost: cost.clone(),
                        then: None,
                        otherwise: Some(Box::new(Effect::MarkUnpaid(id))),
                    });
                }
                return Progress::Continue;
            }
            let mut countered = 0;
            let mut cards = vec![];
            for id in chosen {
                if counter_on_stack(s, ctx, queue, id, None) {
                    countered += 1;
                    cards.extend(ctx.last_moved.iter().copied());
                }
            }
            moved(s, ctx, cards);
            ctx.last_count = Some(countered);
        }
        Effect::MarkUnpaid(id) => ctx.last_chosen.push(*id),
        Effect::CounterUnpaid => {
            let mut countered = 0;
            let mut cards = vec![];
            for id in std::mem::take(&mut ctx.last_chosen) {
                if counter_on_stack(s, ctx, queue, id, None) {
                    countered += 1;
                    cards.extend(ctx.last_moved.iter().copied());
                }
            }
            moved(s, ctx, cards);
            ctx.last_count = Some(countered);
        }
        Effect::ExileAsItResolves {
            spells,
            counters,
            plotted,
            if_you_do,
            optional,
        } => {
            // Rule 614.1a: the replacement exists from now on; it applies
            // to the spell only while it's that object on the stack (400.7).
            let affected: Vec<ObjectId> = object_ids(s, ctx, spells)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Stack))
                .collect();
            if !affected.is_empty() {
                add_continuous_with(
                    s,
                    ContinuousEffectKind::ExileAsItResolves {
                        counters: counters.clone(),
                        plotted: *plotted,
                        if_you_do: if_you_do.clone().map(|e| (ctx.controller, e)),
                        may: optional.then_some(ctx.controller),
                    },
                    affected,
                    Duration::Permanent,
                );
            }
        }
        // Rule 702.62a: "[it] gains suspend".
        Effect::GainSuspend(what) => {
            for id in object_ids(s, ctx, what) {
                crate::mechanics::suspend::gain_suspend(s, id);
            }
        }
        Effect::RemoveMarkedDamage(what) => {
            for id in object_ids(s, ctx, what) {
                // Rule 120.6: the damage marked on it is removed (and with
                // it the deathtouch damage it included, 702.2b).
                if let Some(obj) = s.object_mut(id).filter(|o| o.is_on_battlefield())
                    && obj.damage > 0
                {
                    obj.damage = 0;
                    obj.damage_by_source.clear();
                    obj.deathtouch_damage = false;
                    s.log(msg!("log-damage-removed", card = s.name_arg(id)));
                }
            }
        }
        Effect::Tap(what) => {
            // Rule 701.26a: only an untapped permanent becomes tapped; those
            // are "tapped this way".
            let tap = object_ids(s, ctx, what);
            ctx.last_tapped = status::tap_and_untap(s, &tap, &[]);
        }
        Effect::Untap(what) => {
            let untap = object_ids(s, ctx, what);
            status::tap_and_untap(s, &[], &untap); // rule 701.26b
        }
        Effect::TapAndUntap { tap, untap } => {
            let tap = object_ids(s, ctx, tap);
            let untap = object_ids(s, ctx, untap);
            ctx.last_tapped = status::tap_and_untap(s, &tap, &untap);
        }
        // Rules 709.5f-g: the resolving player chooses which door (608.2d).
        Effect::ChangeDoor { what, change } => {
            let rooms = object_ids(s, ctx, what);
            let player = ctx.chooser.or(ctx.that_player).unwrap_or(ctx.controller);
            if let Some(choice) = crate::mechanics::room::change_doors(s, &rooms, *change, player) {
                queue.push_front(choice);
            }
        }
        Effect::UntapUpTo { filter, max } => {
            let candidates: Vec<ObjectId> = matching(s, ctx, filter)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.tapped))
                .collect();
            if candidates.is_empty() {
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.controller,
                choice: EffectChoice::Untap {
                    candidates,
                    max: *max as usize,
                    wanted: ctx.wanted(s, filter, ctx.controller),
                },
            };
        }
        // Rules 603.6a / 603.10a / 614.12: the batch of permanents entering
        // stays open while `with` happens; `FinishEntering` closes it.
        Effect::AsOthersEnter { enter, with } => {
            s.simultaneous_entries.get_or_insert_default();
            queue.push_front(Effect::FinishEntering);
            queue.push_front((**with).clone());
            queue.push_front((**enter).clone());
        }
        Effect::FinishEntering => zones::finish_simultaneous_entries(s),
        Effect::ReturnToHand(what) => {
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                // "Return target spell to its owner's hand": the spell leaves
                // the stack (rule 405.1: the card was put there as it was
                // cast), its stack entry with it; 702.34a: a flashback spell
                // is exiled instead; 707.10a: a copy ceases to exist.
                if let Some(flashback) = take_spell_off_stack(s, id) {
                    let owner = s.object(id).map(|o| o.owner);
                    if flashback {
                        leave_stack(s, id, true);
                    } else if let Some(owner) = owner
                        && let Some(new) = zones::move_object(s, id, Zone::Hand(owner))
                    {
                        gone.push(new);
                    }
                    continue;
                }
                // From the battlefield, a graveyard, exile or a library
                // (a revealed card, "put that card into your hand"), a card
                // in the command zone (408.1), or the resolving spell itself
                // (rule 608.2n: "return [this card] to its owner's hand";
                // its entry has left the stack).
                let movable = |o: &crate::object::GameObject| {
                    o.is_on_battlefield()
                        || matches!(o.zone, Zone::Graveyard(_) | Zone::Exile | Zone::Library(_))
                        || o.is_card_in_command_zone()
                        || (o.zone == Zone::Stack && o.id == ctx.source)
                };
                if let Some(owner) = s.object(id).filter(|o| movable(o)).map(|o| o.owner)
                    && let Some(new) = zones::move_object(s, id, Zone::Hand(owner))
                {
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::PutIntoCommandZone(what) => {
            let mut gone = vec![];
            for id in object_ids(s, ctx, what) {
                // A spell or the resolving card isn't put there by any
                // effect; an emblem or a card already there stays.
                let movable = s
                    .object(id)
                    .is_some_and(|o| !matches!(o.zone, Zone::Stack | Zone::Command));
                if movable && let Some(new) = zones::move_object(s, id, Zone::Command) {
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::PutOntoBattlefield {
            what,
            owner_controls,
            tapped,
            counters,
            under,
            attached_to,
        } => {
            // Rule 305.4: a land put onto the battlefield this way isn't
            // played, so it doesn't count toward the turn's land plays.
            // The number of counters is computed before anything moves
            // (608.2h); cards come from graveyards or exile, never from the
            // battlefield, the stack or hidden zones except by "this card".
            let n: Vec<(CounterKind, u32)> = counters
                .iter()
                .map(|(kind, count)| (kind.clone(), amount(s, ctx, count).max(0) as u32))
                .collect();
            let mut arrived = vec![];
            let ids = cards_to_move(s, ctx, what);
            // Rules 603.6a / 614.12: several put onto the battlefield at
            // once enter simultaneously: each sees the others enter, and
            // none gets the others' "enters with" effects.
            let together = ids.len() > 1 && s.simultaneous_entries.is_none();
            if together {
                s.simultaneous_entries = Some(vec![]);
            }
            for id in ids {
                let Some(obj) = s.object(id) else { continue };
                // Rule 408.3: a commander too, from the command zone.
                let from = matches!(
                    obj.zone,
                    Zone::Graveyard(_) | Zone::Exile | Zone::Hand(_) | Zone::Library(_)
                );
                if !from && !s.card_in_command_zone(id) {
                    continue;
                }
                // Rule 110.2a: under the effect's controller's control
                // unless it says otherwise.
                let controller = match under {
                    Some(player) => match players(s, ctx, *player).first() {
                        Some(p) => *p,
                        None => continue,
                    },
                    None if *owner_controls => obj.owner,
                    None => ctx.controller,
                };
                let is_aura = targets::enchant_filter_of(s, id).is_some();
                // Rule 303.4f: "attached to [object]": the effect specifies
                // what it's attached to (an Aura that can't legally enchant
                // it stays where it is, 303.4i). For an Aura, "attached to a
                // [filter]" (`Matching`) is one of those its controller
                // chooses as it enters (303.4g: with none, it stays).
                let among = match attached_to {
                    Some(Objects::Matching(f)) if is_aura => Some(ctx.capture(s, f)),
                    // The cards of a melded creature (713.8c) or the like:
                    // one of them that it can enchant.
                    Some(o) if is_aura => {
                        let they = object_ids(s, ctx, o);
                        (they.len() > 1).then(|| {
                            ObjectFilter::in_zone(crate::target::FilterZone::Any)
                                .with(crate::target::Predicate::ObjectIn(they))
                        })
                    }
                    _ => None,
                };
                let host = attached_to
                    .as_ref()
                    .filter(|_| among.is_none())
                    .and_then(|o| object_ids(s, ctx, o).first().copied());
                // Rules 303.4f / 707.6: nor is it chosen for a card that
                // becomes a copy of an Aura as it enters.
                let enchanting = match attached_to {
                    _ if among.is_some() => among.clone(),
                    Some(Objects::Matching(f)) => Some(ctx.capture(s, f)),
                    Some(_) if !is_aura => {
                        let there = crate::target::Predicate::ObjectIn(host.into_iter().collect());
                        Some(ObjectFilter::in_zone(crate::target::FilterZone::Any).with(there))
                    }
                    _ => None,
                };
                // Rule 110.5b: it enters tapped (as replacement effects
                // allow); 122.6a: with the counters it's given.
                if let Some(o) = s.object_mut(id) {
                    o.put_onto_battlefield_tapped = *tapped;
                    o.put_onto_battlefield_with = n.clone();
                    o.put_onto_battlefield_enchanting = enchanting;
                    // Rule 608.2c.
                    o.put_by = Some(put_by(ctx, controller));
                }
                let entered = match host {
                    Some(host) => zones::move_to_battlefield_attached(s, id, controller, host),
                    None if among.is_some() => zones::move_to_battlefield(s, id, controller, false),
                    None if attached_to.is_some() && is_aura => {
                        s.log(msg!("log-nothing-to-enchant-stays", card = s.name_arg(id)));
                        None
                    }
                    None => zones::move_to_battlefield(s, id, controller, false),
                };
                let Some(new) = entered else {
                    // Rule 611.2e: nor is it anything as it enters later.
                    s.entering_with.retain(|(o, _)| *o != id);
                    if let Some(o) = s.object_mut(id) {
                        o.put_by = None;
                        o.put_onto_battlefield_tapped = false;
                        o.put_onto_battlefield_enchanting = None;
                        o.put_onto_battlefield_with.clear();
                        o.put_onto_battlefield_with_if.clear();
                    }
                    continue;
                };
                follow_target(ctx, what, id, new);
                arrived.push(new);
            }
            if together {
                zones::finish_simultaneous_entries(s);
            }
            let groups = simultaneous_timestamps(s, &arrived);
            moved(s, ctx, arrived);
            if let Some(((player, objects), then)) = groups.split_first() {
                return Progress::Pause {
                    player: *player,
                    choice: EffectChoice::OrderTimestamps {
                        objects: objects.clone(),
                        then: then.to_vec(),
                    },
                };
            }
        }
        Effect::PutOntoBattlefieldFaceDown {
            what,
            face_down,
            under,
            tapped,
        } => {
            // Under the controller's control, or (110.2a) the player the
            // effect names.
            let controller = under
                .and_then(|r| players(s, ctx, r).first().copied())
                .unwrap_or(ctx.controller);
            let ids = cards_to_move(s, ctx, what);
            // Rules 701.40e / 701.58e: manifested and cloaked one at a
            // time; otherwise all at once (603.6a).
            let one_by_one = matches!(face_down, FaceDown::Manifest | FaceDown::Cloak);
            let together = ids.len() > 1 && !one_by_one && s.simultaneous_entries.is_none();
            if together {
                s.simultaneous_entries = Some(vec![]);
            }
            let mut arrived = vec![];
            for (i, id) in ids.into_iter().enumerate() {
                if one_by_one && i > 0 {
                    crate::engine::history::new_group(s);
                }
                arrived.extend(crate::mechanics::face_down::put_onto_battlefield(
                    s, id, controller, *face_down, *tapped,
                ));
            }
            if together {
                zones::finish_simultaneous_entries(s);
            }
            // Rule 613.7m: a face-down permanent has no static ability whose
            // timestamp could matter, so their order isn't asked.
            moved(s, ctx, arrived);
        }
        Effect::ManifestDread { player, times } => {
            let Some(p) = per_player(s, ctx, *player, queue, |p| Effect::ManifestDread {
                player: PlayerRef::Specific(p),
                times: times.clone(),
            }) else {
                return Progress::Continue;
            };
            // Rule 608.2h: how many times, computed as it begins.
            let n = amount(s, ctx, times).max(0) as u32;
            if n == 0 {
                moved(s, ctx, vec![]);
                return Progress::Continue;
            }
            queue.push_front(Effect::ManifestingDread {
                player: p,
                remaining: n - 1,
                manifested: vec![],
                began: None,
            });
        }
        Effect::ManifestingDread {
            player,
            remaining,
            manifested,
            began: None,
        } => {
            // Rule 701.62a: look at the top two cards, manifest one (under
            // this player's control, 701.40a), the rest into the graveyard.
            queue.push_front(Effect::ManifestingDread {
                player: *player,
                remaining: *remaining,
                manifested: manifested.clone(),
                began: Some(s.history.this_turn.len()),
            });
            queue.push_front(Effect::ChooseCards {
                chooser: PlayerRef::Specific(*player),
                from: crate::effect::CardSource::TopOfLibrary(2),
                filter: crate::target::ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::BattlefieldFaceDown(
                    crate::mechanics::face_down::FaceDown::Manifest,
                ),
                rest: RestDestination::Graveyard,
                together: vec![],
            });
        }
        Effect::ManifestingDread {
            player,
            remaining,
            manifested,
            began: Some(began),
        } => {
            let p = *player;
            // What this one did: the permanent it manifested and the cards
            // its owner put into their graveyard from their library.
            let now: Option<ObjectId> = ctx
                .last_moved
                .iter()
                .copied()
                .find(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()));
            let milled: Vec<ObjectId> = s
                .history
                .this_turn
                .since(*began)
                .iter()
                .filter_map(|e| match e {
                    crate::event::GameEvent::ZoneChange {
                        object,
                        from: Zone::Library(from),
                        to: Zone::Graveyard(to),
                        ..
                    } if *from == p && *to == p => Some(*object),
                    _ => None,
                })
                .collect();
            let mut all = manifested.clone();
            all.extend(now);
            // Rule 701.62b: the process is complete, even if some or all of
            // it was impossible.
            triggers::fire(
                s,
                crate::event::GameEvent::ManifestedDread {
                    player: p,
                    manifested: now,
                    milled,
                },
            );
            if *remaining > 0 {
                queue.push_front(Effect::ManifestingDread {
                    player: p,
                    remaining: remaining - 1,
                    manifested: all,
                    began: None,
                });
            } else {
                // "Each of those creatures": every one manifested this way.
                moved(s, ctx, all);
            }
        }
        Effect::PutOntoBattlefieldTransformed(what)
        | Effect::PutOntoBattlefieldTransformedUnder { what, .. } => {
            // Rule 712.11a: under the effect's controller's control ("under
            // your control"), or the player it names, back face up.
            let controller = match effect {
                Effect::PutOntoBattlefieldTransformedUnder { under, .. } => {
                    players(s, ctx, *under).first().copied()
                }
                _ => Some(ctx.controller),
            };
            let Some(controller) = controller else {
                return Progress::Continue;
            };
            // Rule 122.6a: "with [N] [kind] counters on it", the number
            // computed before anything moves (608.2h), as `PutOntoBattlefield`.
            let counters: Vec<_> = match effect {
                Effect::PutOntoBattlefieldTransformedUnder {
                    counters: Some((kind, count)),
                    ..
                } => vec![(kind.clone(), amount(s, ctx, count).max(0) as u32)],
                _ => vec![],
            };
            // Rule 110.5b: "tapped and transformed".
            let tapped = matches!(
                effect,
                Effect::PutOntoBattlefieldTransformedUnder { tapped: true, .. }
            );
            let mut arrived = vec![];
            // Rule 303.4f: what it enters attached to, found before anything
            // moves (608.2h).
            let attach = match effect {
                Effect::PutOntoBattlefieldTransformedUnder {
                    attached_to: Some(EntersAttachedTo::Object(o)),
                    ..
                } => match object_ids(s, ctx, o).first() {
                    Some(id) => Some(Target::Object(*id)),
                    None => return Progress::Continue,
                },
                Effect::PutOntoBattlefieldTransformedUnder {
                    attached_to: Some(EntersAttachedTo::Player(p)),
                    ..
                } => match players(s, ctx, *p).first() {
                    Some(p) => Some(Target::Player(*p)),
                    None => return Progress::Continue,
                },
                _ => None,
            };
            for id in cards_to_move(s, ctx, what) {
                if !s.object(id).is_some_and(|o| {
                    matches!(
                        o.zone,
                        Zone::Graveyard(_) | Zone::Exile | Zone::Hand(_) | Zone::Library(_)
                    )
                }) {
                    continue;
                }
                // Rule 608.2c.
                if let Some(o) = s.object_mut(id) {
                    o.put_by = Some(put_by(ctx, controller));
                }
                let Some(new) = double_faced::put_onto_battlefield_transformed(
                    s,
                    id,
                    controller,
                    tapped,
                    counters.clone(),
                    attach,
                ) else {
                    if let Some(o) = s.object_mut(id) {
                        o.put_by = None;
                        // Rule 712.11a: it stays where it is, not crafted.
                        o.crafted_with.clear();
                    }
                    continue;
                };
                arrived.push(new);
            }
            moved(s, ctx, arrived);
        }
        // Rule 702.167c: the crafted permanent remembers the cards exiled to
        // craft it, those still in exile.
        Effect::UsedToCraft { materials, crafted } => {
            let cards: Vec<ObjectId> = object_ids(s, ctx, materials)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Exile))
                .collect();
            for id in object_ids(s, ctx, crafted) {
                if let Some(o) = s.object_mut(id) {
                    o.crafted_with = cards.clone();
                }
            }
        }
        // Rule 607.2a: those still in exile, linked to that object.
        Effect::ExiledWith { cards, with } => {
            let cards: Vec<ObjectId> = object_ids(s, ctx, cards)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Exile))
                .collect();
            if let Some(with) = object_ids(s, ctx, with).first().copied()
                && let Some(o) = s.object_mut(with)
            {
                o.exiled_with.extend(cards);
            }
        }
        Effect::TurnFaceUp(what) => {
            let ids = object_ids(s, ctx, what);
            // Rule 406.3: a card exiled face down turned face up stays the
            // same object, in exile, with its characteristics again.
            let (exiled, others): (Vec<ObjectId>, Vec<ObjectId>) = ids
                .into_iter()
                .partition(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Exile));
            let mut turned = vec![];
            for id in exiled {
                if s.object(id).is_some_and(|o| o.face_down) {
                    if let Some(o) = s.object_mut(id) {
                        o.face_down = false;
                    }
                    s.log(msg!("log-turned-face-up", card = s.name_arg(id)));
                }
                turned.push(id);
            }
            turned.extend(crate::mechanics::face_down::turn_face_up_by_effect(
                s,
                ctx.controller,
                &others,
            ));
            moved(s, ctx, turned);
        }
        // Rule 708.2a: a 2/2 creature unless the effect lists something.
        Effect::TurnFaceDown(what) => {
            let ids = object_ids(s, ctx, what);
            let kind = crate::mechanics::face_down::FaceDown::stated(2, 2, None);
            let turned = crate::mechanics::face_down::turn_face_down(s, &ids, kind);
            moved(s, ctx, turned);
        }
        Effect::TurnFaceDownAs { what, face_down } => {
            let ids = object_ids(s, ctx, what);
            let turned = crate::mechanics::face_down::turn_face_down(s, &ids, *face_down);
            moved(s, ctx, turned);
        }
        Effect::Meld { partner, tapped } => {
            let partner = object_ids(s, ctx, partner).first().copied();
            let melded = partner.and_then(|p| {
                crate::mechanics::meld::meld(s, ctx.source, p, ctx.controller, *tapped)
            });
            moved(s, ctx, melded.into_iter().collect());
        }
        Effect::Transform(what) | Effect::Convert(what) => {
            let mut turned = vec![];
            for id in object_ids(s, ctx, what) {
                // Rule 701.27g: guarded only for an ability of the
                // permanent transforming itself.
                let since = ctx.source_transformations.filter(|_| id == ctx.source);
                // Rule 701.27i: a permanent transforming by its own ability
                // applies its "as this transforms into" effects as part of
                // this resolution, so they can ask choices ("a creature
                // card exiled with it"); "this" in them is this source.
                if id == ctx.source {
                    if let Some(effects) = double_faced::transform_deferring(s, id, since) {
                        turned.push(id);
                        queue.push_front(Effect::FinishTransforming(id));
                        for e in effects.into_iter().rev() {
                            queue.push_front(e);
                        }
                    }
                } else {
                    if double_faced::transform(s, id, since) {
                        turned.push(id);
                    }
                }
            }
            // Rule 608.2c: "if you do", for later text to refer back to.
            ctx.tracked = turned;
        }
        Effect::Flip(what) => {
            for id in object_ids(s, ctx, what) {
                crate::mechanics::flip::flip(s, id);
            }
        }
        Effect::PutOntoBattlefieldFlipped(what) => {
            let mut arrived = vec![];
            for id in cards_to_move(s, ctx, what) {
                // Only a card in another zone (400.7: one that's back on
                // the battlefield is a new object).
                if s.object(id)
                    .is_none_or(|o| matches!(o.zone, Zone::Battlefield | Zone::Stack))
                {
                    continue;
                }
                arrived.extend(crate::mechanics::flip::put_onto_battlefield_flipped(
                    s,
                    id,
                    ctx.controller,
                ));
            }
            moved(s, ctx, arrived);
        }
        Effect::FinishTransforming(id) => double_faced::finish_transforming(s, *id),
        // Rule 608.2c: named for later text to refer back to.
        Effect::TrackObjects(what) => {
            ctx.tracked = object_ids(s, ctx, what);
        }
        Effect::PutIntoLibrary { what, position } => {
            // Rule 400.12: an instruction about a whole zone ("shuffle your
            // graveyard into your library") affects the cards there now.
            let mut ids = cards_to_move(s, ctx, what);
            // Rule 405.1: a spell put into a library leaves the stack with
            // its entry (`take_spell_off_stack`, as each card moves).
            // 702.34a: one cast with flashback is exiled instead; 707.10a: a
            // copy ceases to exist, so where it would go isn't chosen.
            ids.retain(|&id| {
                let Some(flashback) = s
                    .stack
                    .iter()
                    .find(|e| e.source == StackSource::Spell(id))
                    .map(|e| e.flashback)
                else {
                    return true;
                };
                if flashback || s.object(id).is_some_and(|o| o.is_copy) {
                    take_spell_off_stack(s, id);
                    leave_stack(s, id, flashback);
                    return false;
                }
                true
            });
            // Rule 401.4: a random order nobody chooses.
            if let LibraryPosition::BottomInRandomOrder = position {
                s.rng.shuffle(&mut ids);
            }
            // Rule 401.4: several cards put together where the text says
            // nobody to order them: each owner arranges theirs, in APNAP
            // order; the cards of the owners after the first follow once
            // the first has ordered theirs.
            if matches!(
                position,
                LibraryPosition::TopArrangedByOwner | LibraryPosition::BottomArrangedByOwner
            ) {
                ids.retain(|id| s.object(*id).is_some());
                let bottom = *position == LibraryPosition::BottomArrangedByOwner;
                let mut groups: Vec<(PlayerId, Vec<ObjectId>)> = s
                    .apnap_order()
                    .into_iter()
                    .map(|p| {
                        let theirs: Vec<ObjectId> = ids
                            .iter()
                            .copied()
                            .filter(|id| s.object(*id).is_some_and(|o| o.owner == p))
                            .collect();
                        (p, theirs)
                    })
                    .filter(|(_, theirs)| !theirs.is_empty())
                    .collect();
                // Owners with a single card have nothing to arrange.
                let (several, single): (Vec<_>, Vec<_>) =
                    groups.drain(..).partition(|(_, theirs)| theirs.len() > 1);
                let single: Vec<ObjectId> = single.into_iter().flat_map(|(_, t)| t).collect();
                let plain = if bottom {
                    LibraryPosition::Bottom
                } else {
                    LibraryPosition::Top
                };
                let mut rest: Vec<(PlayerId, Vec<ObjectId>)> = several;
                if rest.is_empty() {
                    ids = single;
                } else {
                    let (owner, first) = rest.remove(0);
                    for (_, cards) in rest.into_iter().rev() {
                        queue.push_front(Effect::PutIntoLibrary {
                            what: Objects::LastMoved,
                            position: position.clone(),
                        });
                        queue.push_front(Effect::LastMovedAre(cards));
                    }
                    if !single.is_empty() {
                        queue.push_front(Effect::PutIntoLibrary {
                            what: Objects::LastMoved,
                            position: plain,
                        });
                        queue.push_front(Effect::LastMovedAre(single));
                    }
                    return Progress::Pause {
                        player: owner,
                        choice: EffectChoice::OrderCards {
                            cards: first,
                            bottom,
                        },
                    };
                }
            }
            // Rules 401.4 / 608.2d: "in any order": the text has the player
            // putting them there (the controller, or the player the text
            // names) order them, whoever owns them.
            if matches!(
                position,
                LibraryPosition::TopInAnyOrder | LibraryPosition::BottomInAnyOrder
            ) {
                ids.retain(|id| s.object(*id).is_some());
                // Rule 701.20e: "look at the top N cards ..., then put
                // them back in any order": the player ordering library
                // cards looks at them.
                let in_library: Vec<ObjectId> = ids
                    .iter()
                    .copied()
                    .filter(|id| {
                        s.object(*id)
                            .is_some_and(|o| matches!(o.zone, Zone::Library(_)))
                    })
                    .collect();
                let orderer = ctx.chooser.unwrap_or(ctx.controller);
                crate::visibility::show(s, &in_library, Some(orderer), RevealEnds::Effect);
                if ids.len() > 1 {
                    return Progress::Pause {
                        player: orderer,
                        choice: EffectChoice::OrderCards {
                            cards: ids,
                            bottom: *position == LibraryPosition::BottomInAnyOrder,
                        },
                    };
                }
            }
            // Rules 401.4 / 608.2c: "its owner puts it on their choice of the
            // top or bottom of their library" for several objects: each
            // owner chooses for theirs, then they all move at once.
            if *position == LibraryPosition::OwnerChooses {
                ids.retain(|id| s.object(*id).is_some());
                if ids.len() > 1 {
                    let ask = s
                        .apnap_order()
                        .into_iter()
                        .map(|p| {
                            let theirs: Vec<ObjectId> = ids
                                .iter()
                                .copied()
                                .filter(|id| s.object(*id).is_some_and(|o| o.owner == p))
                                .collect();
                            (p, theirs)
                        })
                        .filter(|(_, theirs)| !theirs.is_empty())
                        .collect();
                    queue.push_front(Effect::PutIntoLibrariesAsChosen {
                        ask,
                        top: vec![],
                        bottom: vec![],
                    });
                    return Progress::Continue;
                }
            }
            let mut gone = vec![];
            let mut owners = vec![];
            for id in ids {
                let Some(owner) = s.object(id).map(|o| o.owner) else {
                    continue;
                };
                // The owner's choice takes the spell off the stack once
                // it's made (`answer_option`, `TopOrBottom`).
                if !matches!(
                    position,
                    LibraryPosition::OwnerChooses
                        | LibraryPosition::OwnerChoosesNthFromTopOrBottom(_)
                ) {
                    take_spell_off_stack(s, id);
                }
                match position {
                    LibraryPosition::Top
                    | LibraryPosition::Shuffled
                    | LibraryPosition::TopInAnyOrder
                    | LibraryPosition::TopArrangedByOwner => {
                        gone.extend(zones::move_object(s, id, Zone::Library(owner)));
                    }
                    LibraryPosition::Bottom
                    | LibraryPosition::BottomInRandomOrder
                    | LibraryPosition::BottomInAnyOrder
                    | LibraryPosition::BottomArrangedByOwner => {
                        gone.extend(zones::move_to_library_bottom(s, id));
                    }
                    LibraryPosition::NthFromTop(n) => {
                        gone.extend(zones::move_to_library_nth_from_top(s, id, *n));
                    }
                    // Rule 401.7: N as the card is put there.
                    LibraryPosition::NthFromTopAmount(n) => {
                        let n = amount(s, ctx, n).max(1) as u32;
                        gone.extend(zones::move_to_library_nth_from_top(s, id, n));
                    }
                    LibraryPosition::OwnerChooses => {
                        return Progress::Pause {
                            player: owner,
                            choice: EffectChoice::TopOrBottom {
                                card: id,
                                from_top: None,
                                clash: false,
                            },
                        };
                    }
                    // Rule 401.4: the owner chooses the position.
                    LibraryPosition::OwnerChoosesNthFromTopOrBottom(n) => {
                        return Progress::Pause {
                            player: owner,
                            choice: EffectChoice::TopOrBottom {
                                card: id,
                                from_top: Some(*n),
                                clash: false,
                            },
                        };
                    }
                }
                if !owners.contains(&owner) {
                    owners.push(owner);
                }
            }
            if let LibraryPosition::Shuffled = position {
                // Rules 701.24c-d: the library is shuffled even if none of
                // the objects (or no objects at all) went into it.
                if owners.is_empty() {
                    let fallback = match what {
                        // "Target player shuffles up to three target
                        // cards from their graveyard into their library".
                        Objects::EachTarget => {
                            ctx.chosen_targets().iter().flatten().find_map(|t| match t {
                                Target::Player(p) => Some(*p),
                                _ => None,
                            })
                        }
                        Objects::This => s.last_known_object(ctx.source).map(|o| o.owner),
                        Objects::Target(i) => match ctx.targets.get(*i).copied().flatten() {
                            Some(Target::Object(id)) => s.last_known_object(id).map(|o| o.owner),
                            _ => None,
                        },
                        Objects::Triggering | Objects::TriggeringOther => first_object(ctx, what)
                            .and_then(|id| s.last_known_object(id))
                            .map(|o| o.owner),
                        // "Target player shuffles their graveyard into their
                        // library": the one player whose cards they'd be.
                        Objects::Matching(f) => {
                            use crate::target::{ControllerFilter, Predicate};
                            f.all.iter().find_map(|p| match p {
                                Predicate::Controller(c) | Predicate::Owner(c)
                                    if *c != ControllerFilter::Any =>
                                {
                                    let by = Asker::of(ctx);
                                    let mut theirs = s
                                        .players_in_game()
                                        .filter(|p| targets::player_matches(s, *c, *p, by));
                                    theirs.next().filter(|_| theirs.next().is_none())
                                }
                                _ => None,
                            })
                        }
                        _ => None,
                    };
                    // Inside "each player ...", the library is that
                    // player's ("each player shuffles their hand and
                    // graveyard into their library").
                    owners.push(fallback.or(ctx.that_player).unwrap_or(ctx.controller));
                }
                for owner in owners {
                    shuffle_library(s, owner);
                }
            }
            // Rule 401.4: who knows which of several cards is where.
            let arranged = match position {
                LibraryPosition::BottomInRandomOrder => crate::visibility::Arranged::Randomly,
                _ => crate::visibility::Arranged::ByOwner,
            };
            crate::visibility::placed_together(s, &gone, arranged);
            // Rules 713.8a / 731.3a: a melded or merged permanent put on the
            // top or the bottom of its owner's library is several cards
            // there, which the owner orders (without revealing the order).
            // In between, they're ordered where they are
            // (`move_to_library_nth_from_top`).
            let ordered = match position {
                LibraryPosition::Shuffled
                | LibraryPosition::BottomInRandomOrder
                | LibraryPosition::NthFromTop(_)
                | LibraryPosition::NthFromTopAmount(_) => None,
                LibraryPosition::Bottom
                | LibraryPosition::BottomInAnyOrder
                | LibraryPosition::BottomArrangedByOwner => Some(true),
                _ => Some(false),
            };
            if let Some(bottom) = ordered {
                order_cards_of_one_permanent(s, &gone, bottom);
            }
            moved(s, ctx, gone);
        }
        Effect::PutIntoLibrariesAsChosen { ask, top, bottom } => {
            if let Some(((owner, cards), rest)) = ask.split_first() {
                return Progress::Pause {
                    player: *owner,
                    choice: EffectChoice::LibraryPositions {
                        cards: cards.clone(),
                        top: None,
                        then: Box::new(Effect::PutIntoLibrariesAsChosen {
                            ask: rest.to_vec(),
                            top: top.clone(),
                            bottom: bottom.clone(),
                        }),
                    },
                };
            }
            // Rule 405.1: a spell among them leaves the stack with its entry.
            for id in top.iter().chain(bottom) {
                take_spell_off_stack(s, *id);
            }
            let mut gone = vec![];
            for id in top.iter().rev() {
                if let Some(owner) = s.object(*id).map(|o| o.owner) {
                    gone.extend(zones::move_object(s, *id, Zone::Library(owner)));
                }
            }
            let on_top = gone.clone();
            for id in bottom {
                gone.extend(zones::move_to_library_bottom(s, *id));
            }
            // Rule 401.4: each owner arranged theirs, on top and on the
            // bottom.
            let arranged = crate::visibility::Arranged::ByOwner;
            crate::visibility::placed_together(s, &on_top, arranged);
            crate::visibility::placed_together(s, &gone[on_top.len()..], arranged);
            moved(s, ctx, gone);
        }
        Effect::Pump {
            what,
            power,
            toughness,
        } => {
            // Rule 611.2c: the affected set is locked in as the effect begins;
            // 611.2d / 608.2h: so are the amounts (X is determined once,
            // now), each creature's computed for it where they say "its"
            // (`Objects::Affected`: 701.10b, "double the power and toughness
            // of each creature" gives each +X/+Y of its own). Every permanent
            // named gets the effect, a creature or not: a noncreature
            // Vehicle's applies once it becomes a creature (208.3a, 613.4c).
            let affected: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
                .collect();
            let outer = ctx.affected;
            let mut groups: Vec<((i32, i32), Vec<ObjectId>)> = vec![];
            for id in affected {
                ctx.affected = Some(id);
                let pt = (pump_change(s, ctx, power), pump_change(s, ctx, toughness));
                match groups.iter_mut().find(|(g, _)| *g == pt) {
                    Some((_, ids)) => ids.push(id),
                    None => groups.push((pt, vec![id])),
                }
            }
            ctx.affected = outer;
            for ((p, t), ids) in groups {
                for id in &ids {
                    s.log(msg!(
                        "log-pump",
                        card = s.name_arg(*id),
                        change = format!("{p:+}/{t:+}")
                    ));
                }
                add_continuous(
                    s,
                    ContinuousEffectKind::ModifyPowerToughness {
                        power: p,
                        toughness: t,
                    },
                    ids,
                );
            }
        }
        Effect::Continuous {
            what,
            kind,
            until_end_of_turn,
        } => {
            continuous_on(s, ctx, what, kind.clone(), *until_end_of_turn);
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
        Effect::GainControl {
            what,
            player,
            until_end_of_turn,
        } => {
            let Some(to) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            // Rules 611.2a / 613.1b: with no stated duration, it lasts until
            // the end of the game; gaining control of what one already
            // controls is an effect too.
            let what = object_ids(s, ctx, what);
            let duration = if *until_end_of_turn {
                Duration::UntilEndOfTurn
            } else {
                Duration::Permanent
            };
            control::gain(s, &what, to, duration);
            ctx.tracked.extend(what);
        }
        Effect::ProduceMana {
            mana,
            restriction,
            rider,
            persistent,
        } => {
            // Rules 608.2d / 106.1a: "add N mana in any combination of
            // colors" from a resolving spell or ability (not a mana ability,
            // whose colors came with its activation): the player adding it
            // chooses the color of each mana, one at a time.
            if let ManaProduce::AnyCombination {
                count,
                options,
                colors_of,
            } = mana
                && ctx.mana_combination.is_empty()
                && !ctx.immediate
            {
                // Rules 105.1 / 106.1a: "of its colors", fixed now for every
                // mana of it; 106.5: no color, no mana.
                let options = &s.combination_types(options, colors_of.as_ref(), Asker::of(ctx));
                let n = amount(s, ctx, count).max(0);
                if n == 0 || options.is_empty() {
                    return Progress::Continue;
                }
                let then = options
                    .iter()
                    .map(|m| {
                        let one = |mana| Effect::ProduceMana {
                            mana,
                            restriction: restriction.clone(),
                            rider: rider.clone(),
                            persistent: *persistent,
                        };
                        Effect::seq(vec![
                            one(ManaProduce::Fixed(vec![*m])),
                            one(ManaProduce::AnyCombination {
                                count: Amount::Fixed(n - 1),
                                options: options.clone(),
                                colors_of: None,
                            }),
                        ])
                    })
                    .collect();
                return Progress::Pause {
                    player: ctx.that_player.unwrap_or(ctx.controller),
                    choice: EffectChoice::HybridMana {
                        options: options.clone(),
                        then,
                    },
                };
            }
            // Rule 106.1a: "two mana of any one color and two mana of any
            // other color": the first type now, then the next among the
            // others.
            if let ManaProduce::DifferentColors { options, counts } = mana
                && ctx.mana_combination.is_empty()
            {
                let Some((first, rest)) = counts.split_first() else {
                    return Progress::Continue;
                };
                let then = options
                    .iter()
                    .map(|m| {
                        Effect::seq(vec![
                            Effect::ProduceMana {
                                mana: ManaProduce::Fixed(vec![*m; *first as usize]),
                                restriction: restriction.clone(),
                                rider: rider.clone(),
                                persistent: *persistent,
                            },
                            Effect::ProduceMana {
                                mana: ManaProduce::DifferentColors {
                                    options: options.iter().copied().filter(|o| o != m).collect(),
                                    counts: rest.to_vec(),
                                },
                                restriction: restriction.clone(),
                                rider: rider.clone(),
                                persistent: *persistent,
                            },
                        ])
                    })
                    .collect();
                return Progress::Pause {
                    player: ctx.that_player.unwrap_or(ctx.controller),
                    choice: EffectChoice::HybridMana {
                        options: options.clone(),
                        then,
                    },
                };
            }
            // Rules 608.2d / 106.1a: "add one mana of any color" from a
            // resolving spell or ability (not a mana ability, whose choice
            // came with its activation): its controller chooses the type
            // now.
            if ctx.mana_choice.is_none()
                && !ctx.immediate
                && let ManaProduce::Choice { options, .. }
                | ManaProduce::ChoiceCounted { options, .. } = mana
                && options.len() > 1
            {
                // Rule 608.2h: each option's amount computed as if chosen
                // ("equal to your devotion to that color").
                let n = |m: crate::mana::ManaType| match mana {
                    ManaProduce::Choice { count, .. } => *count as usize,
                    ManaProduce::ChoiceCounted { count, .. } => {
                        let mut chosen = ctx.clone();
                        chosen.mana_choice = Some(m);
                        amount(s, &chosen, count).max(0) as usize
                    }
                    _ => 0,
                };
                let then = options
                    .iter()
                    .map(|m| Effect::ProduceMana {
                        mana: ManaProduce::Fixed(vec![*m; n(*m)]),
                        restriction: restriction.clone(),
                        rider: rider.clone(),
                        persistent: *persistent,
                    })
                    .collect();
                return Progress::Pause {
                    player: ctx.that_player.unwrap_or(ctx.controller),
                    choice: EffectChoice::HybridMana {
                        options: options.clone(),
                        then,
                    },
                };
            }
            // Rules 106.8-106.10: mana represented by symbols; a hybrid
            // symbol waits for its half to be chosen.
            let mut hybrid: Option<(ManaType, ManaType, Vec<ManaSymbol>)> = None;
            let symbol_mana =
                |symbols: &[ManaSymbol],
                 hybrid: &mut Option<(ManaType, ManaType, Vec<ManaSymbol>)>| {
                    let mut kinds = vec![];
                    for (i, sym) in symbols.iter().enumerate() {
                        match *sym {
                            ManaSymbol::Colored(c) | ManaSymbol::Phyrexian(c) => {
                                kinds.push(ManaType::from_color(c))
                            }
                            ManaSymbol::Colorless => kinds.push(ManaType::Colorless),
                            // Rule 106.11: {S} added is colorless mana.
                            ManaSymbol::Snow => kinds.push(ManaType::Colorless),
                            // Only in costs paid under 609.4b; as its color.
                            ManaSymbol::Generic(n) => {
                                kinds.extend(std::iter::repeat_n(ManaType::Colorless, n as usize))
                            }
                            ManaSymbol::X | ManaSymbol::OfX(_) => {}
                            // Rules 106.8-106.9: a hybrid Phyrexian symbol
                            // adds one mana of the half chosen.
                            ManaSymbol::Hybrid(a, b) | ManaSymbol::HybridPhyrexian(a, b) => {
                                *hybrid = Some((
                                    ManaType::from_color(a),
                                    ManaType::from_color(b),
                                    symbols[i + 1..].to_vec(),
                                ));
                                break;
                            }
                            // Rule 106.8: a monocolored hybrid symbol's
                            // halves are its color and two colorless.
                            ManaSymbol::MonoHybrid(c) | ManaSymbol::ColorlessHybrid(c) => {
                                *hybrid = Some((
                                    ManaType::from_color(c),
                                    ManaType::Colorless,
                                    symbols[i + 1..].to_vec(),
                                ));
                                break;
                            }
                        }
                    }
                    kinds
                };
            let kinds: Vec<ManaType> = match mana {
                ManaProduce::ManaCostOf(what) => {
                    let symbols: Vec<ManaSymbol> = object_ids(s, ctx, what)
                        .first()
                        .and_then(|id| s.characteristics_arc(*id))
                        .and_then(|c| c.mana_cost.clone())
                        .map(|c| c.symbols)
                        .unwrap_or_default();
                    symbol_mana(&symbols, &mut hybrid)
                }
                ManaProduce::ColoredSymbolsOf(what) => {
                    let symbols: Vec<ManaSymbol> = object_ids(s, ctx, what)
                        .iter()
                        .filter_map(|id| s.characteristics_arc(*id))
                        .filter_map(|c| c.mana_cost.clone())
                        .flat_map(|c| c.symbols)
                        .filter_map(|symbol| match symbol {
                            // Rule 107.4e: {2/W} is a white mana symbol.
                            ManaSymbol::MonoHybrid(c) | ManaSymbol::ColorlessHybrid(c) => {
                                Some(ManaSymbol::Colored(c))
                            }
                            ManaSymbol::Colored(_)
                            | ManaSymbol::Phyrexian(_)
                            | ManaSymbol::Hybrid(..)
                            | ManaSymbol::HybridPhyrexian(..) => Some(symbol),
                            ManaSymbol::Colorless
                            | ManaSymbol::Snow
                            | ManaSymbol::Generic(_)
                            | ManaSymbol::X
                            | ManaSymbol::OfX(_) => None,
                        })
                        .collect();
                    symbol_mana(&symbols, &mut hybrid)
                }
                ManaProduce::Symbols(symbols) => symbol_mana(symbols, &mut hybrid),
                // Rule 106.1a: the colors chosen as it was activated.
                ManaProduce::AnyCombination { count, .. }
                | ManaProduce::AnyOfTypesProduced { count } => {
                    let n = amount(s, ctx, count).max(0) as usize;
                    ctx.mana_combination.iter().copied().take(n).collect()
                }
                // Rules 105.1 / 106.1a: one mana of each color among them.
                ManaProduce::EachColorAmong(filter) => {
                    let mut colors: Vec<crate::mana::Color> = matching(s, ctx, filter)
                        .into_iter()
                        .filter_map(|id| s.characteristics_arc(id))
                        .flat_map(|c| c.colors.clone())
                        .collect();
                    colors.sort();
                    colors.dedup();
                    colors.into_iter().map(ManaType::from_color).collect()
                }
                ManaProduce::Fixed(kinds) => kinds.clone(),
                // Rule 903.4f: no commander, no color identity: no mana.
                ManaProduce::CommanderColorIdentity => vec![],
                // Named as it was activated (else chosen above).
                ManaProduce::DifferentColors { .. } => ctx.mana_combination.clone(),
                ManaProduce::Choice { options, count } => {
                    // The choice was validated when the ability was activated.
                    let chosen = ctx
                        .mana_choice
                        .filter(|m| options.contains(m))
                        .unwrap_or(options[0]);
                    vec![chosen; *count as usize]
                }
                // "Of the chosen color": chosen as this resolves (608.2d),
                // else as the source entered (614.12a); no choice, no mana.
                ManaProduce::ChosenColor { count } => {
                    let n = amount(s, ctx, count).max(0) as usize;
                    ctx.chosen_color
                        .or_else(|| s.last_known_object(ctx.source).and_then(|o| o.chosen_color))
                        .map(|c| vec![ManaType::from_color(c); n])
                        .unwrap_or_default()
                }
                // Rule 607.2d: chosen as it was activated.
                ManaProduce::ChoiceOrChosenColor { options } => {
                    let options = crate::state::or_chosen_color(
                        options,
                        s.last_known_object(ctx.source).and_then(|o| o.chosen_color),
                    );
                    ctx.mana_choice
                        .filter(|m| options.contains(m))
                        .or(options.first().copied())
                        .into_iter()
                        .collect()
                }
                // Rule 207.5: chosen as it was activated.
                ManaProduce::CircledColors => {
                    let options = s.circled_mana(ctx.source);
                    ctx.mana_choice
                        .filter(|m| options.contains(m))
                        .or(options.first().copied())
                        .into_iter()
                        .collect()
                }
                // Rule 607.2e: the type its linked ability noted; none, no mana.
                ManaProduce::NotedType => s
                    .last_known_object(ctx.source)
                    .and_then(|o| o.noted_mana)
                    .into_iter()
                    .collect(),
                ManaProduce::NotedTypeAndAmount => s
                    .last_known_object(ctx.source)
                    .map(|o| o.noted_amount.clone())
                    .unwrap_or_default(),
                ManaProduce::ChoiceCounted { options, count } => {
                    let n = amount(s, ctx, count).max(0) as usize;
                    let chosen = ctx
                        .mana_choice
                        .filter(|m| options.contains(m))
                        .unwrap_or(options[0]);
                    vec![chosen; n]
                }
                // "Add {G} for each Elf you control".
                ManaProduce::Per { mana, filter } => {
                    vec![*mana; matching(s, ctx, filter).len()]
                }
                // Rule 106.7: one mana of a type the permanents could
                // produce, chosen on activation; 106.5: if no type can be
                // defined this way, no mana.
                // Rule 106.12a: a type the triggering mana ability produced
                // (the land's controller chose among several as they
                // activated it, `ManaSource::mana_choice`).
                ManaProduce::OneOfTypesProduced => {
                    let mut options = ctx.mana_produced.clone();
                    options.sort();
                    options.dedup();
                    ctx.mana_choice
                        .filter(|m| options.contains(m))
                        .or(options.first().copied())
                        .into_iter()
                        .collect()
                }
                ManaProduce::CouldProduce { of, count, .. } => {
                    let named = match of {
                        Objects::Matching(_) => vec![],
                        of => object_ids(s, ctx, of),
                    };
                    let options = s.could_produce_by(ctx.controller, ctx.source, mana, &named);
                    let n = amount(s, ctx, count).max(0) as usize;
                    ctx.mana_choice
                        .filter(|m| options.contains(m))
                        .or(options.first().copied())
                        .map(|m| vec![m; n])
                        .unwrap_or_default()
                }
            };
            let kinds = replaced_mana(s, ctx, kinds);
            ctx.mana_produced.extend(kinds.iter().copied());
            // Rule 106.6: the restriction is fixed as the mana is produced.
            let mut restriction = restriction.as_ref().map(|r| ctx.capture(s, r));
            if ctx.tapped_for_mana
                && crate::engine::casting::tapped_mana_is_for_spells(s, ctx.controller, ctx.source)
            {
                restriction = Some(crate::mana::ManaRestriction::for_spells_only(restriction));
            }
            // "Each player adds ..." (`ForEachPlayer`) or "its controller
            // adds" (a player the ability refers to) adds to that player's
            // pool; otherwise the controller's.
            let to = ctx.that_player.unwrap_or(ctx.controller);
            // Rules 106.3 / 107.4h / 205.4g: from a snow source (the spell,
            // or the ability's source as it is or last existed).
            let snow = s
                .characteristics_arc(ctx.source)
                .or_else(|| s.last_known_object(ctx.source).map(|o| o.card.clone()))
                .is_some_and(|c| c.supertypes.contains(&crate::card::Supertype::Snow));
            for kind in kinds {
                s.player_mut(to).mana_pool.add_unit(ManaUnit {
                    kind,
                    restriction: restriction.clone(),
                    rider: rider.clone(),
                    persistent: *persistent,
                    // Rule 106.3: the source of mana is the spell or the
                    // ability's source that produced it.
                    source: Some(ctx.source),
                    until_end_of_combat: false,
                    snow,
                });
            }
            log_mana(s, to);
            if let Some((a, b, rest)) = hybrid {
                // Rule 106.8: the player chooses one half of the symbol.
                let then = [a, b]
                    .iter()
                    .map(|kind| {
                        let half = match kind.color() {
                            Some(color) => ManaSymbol::Colored(color),
                            None => ManaSymbol::Generic(2),
                        };
                        let mut symbols = vec![half];
                        symbols.extend(rest.iter().cloned());
                        Effect::ProduceMana {
                            mana: ManaProduce::Symbols(symbols),
                            restriction: restriction.clone(),
                            rider: rider.clone(),
                            persistent: *persistent,
                        }
                    })
                    .collect();
                return Progress::Pause {
                    player: to,
                    choice: EffectChoice::HybridMana {
                        options: vec![a, b],
                        then,
                    },
                };
            }
        }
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
        Effect::Endure { what, n } => {
            // Rule 701.63b: endure 0 does nothing.
            let n = amount(s, ctx, n);
            if n <= 0 {
                return Progress::Continue;
            }
            let Some(id) =
                first_object(ctx, what).or_else(|| object_ids(s, ctx, what).first().copied())
            else {
                return Progress::Continue;
            };
            // Rules 701.63a / 113.7a: its controller, as it last existed if
            // it has left the battlefield.
            let on_battlefield = s.object(id).is_some_and(|o| o.is_on_battlefield());
            let Some(controller) = s.last_known_object(id).map(|o| o.controller) else {
                return Progress::Continue;
            };
            let Some(spirit) = crate::mechanics::endure::spirit(s, n) else {
                return Progress::Continue;
            };
            let token = Effect::CreateTokens {
                player: PlayerRef::Specific(controller),
                token: Box::new(spirit),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            };
            if !on_battlefield {
                // No counters can be put on it: the token.
                queue.push_front(token);
                return Progress::Continue;
            }
            return Progress::Pause {
                player: controller,
                choice: EffectChoice::ChoiceOf {
                    options: vec![
                        Effect::PutCounters {
                            on: what.clone(),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(n),
                        },
                        token,
                    ],
                },
            };
        }
        Effect::NextSpellThisTurn { spells, ability } => {
            // Rules 608.2h / 611.2f: a cost change's amount ("costs {X}
            // less, where X is this creature's power as this ability
            // resolves") is fixed now, for this ability's controller and
            // source, not judged for the spell it later applies to.
            let fixed = |a: &Amount| Amount::Fixed(amount(s, ctx, a));
            let ability = match &**ability {
                Ability::CostsLessBy(a) => Ability::CostsLessBy(fixed(a)),
                Ability::CostsMoreBy(a) => Ability::CostsMoreBy(fixed(a)),
                // "Of the chosen type" is what was chosen by now (607.2d).
                other => ctx.capture_live(s, other),
            };
            let spells = ctx.capture(s, spells);
            s.next_spell_effects.push((ctx.controller, spells, ability));
        }
        Effect::PutCounters { on, counter, count } => {
            // Rule 608.2h: the number is determined once, before any counter
            // is put (per listing of an object, `Amount::Listings`).
            // "For each creature ... equal to the difference": the number
            // for each object, with it as `Objects::Affected`.
            let affected = ctx.affected;
            let mut onto = objects(s, ctx, on);
            onto.retain(|(id, _)| !matches!(on, Objects::This) || still_what_it_was(s, ctx, *id));
            let each: Vec<(ObjectId, u32)> = onto
                .into_iter()
                .map(|(id, listings)| {
                    ctx.listings = listings;
                    ctx.affected = Some(id);
                    (id, amount(s, ctx, count).max(0) as u32)
                })
                .collect();
            ctx.listings = 1;
            ctx.affected = affected;
            // Rule 603.12: "when you do" / "that many": the counters
            // actually put (none on an object that's gone or can't have
            // them).
            let mut put = 0;
            // Rules 122.6 / 608.2c: put by the player performing it.
            let by = ctx.performer.unwrap_or(ctx.controller);
            ctx.last_put_on.clear();
            for (id, n) in each {
                let on_it = put_counters(s, id, counter, n, by);
                ctx.last_put_on
                    .extend(std::iter::repeat_n(id, on_it as usize));
                put += on_it;
            }
            ctx.last_count = Some(put as i32);
        }
        // Rule 702.110b: the creature sacrificed just now (the last
        // sacrifice recorded) was exploited by the source.
        Effect::Exploited => {
            let sacrifices = crate::event::EventKind::Sacrificed;
            let found = s.history.this_turn.find_last(sacrifices, |e| match e {
                crate::event::GameEvent::Sacrificed {
                    object,
                    player,
                    last_known,
                    ..
                } if *player == ctx.controller => Some((*object, last_known.clone())),
                _ => None,
            });
            if let Some((sacrificed, last_known)) = found {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Exploited {
                        exploiter: ctx.source,
                        sacrificed,
                        player: ctx.controller,
                        last_known,
                    },
                );
            }
        }
        // Rules 702.149a / 702.149c; 702.100a / 702.100d.
        Effect::Train(what) | Effect::Evolve(what) => {
            let evolve = matches!(effect, Effect::Evolve(_));
            let ids: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| !matches!(what, Objects::This) || still_what_it_was(s, ctx, *id))
                .collect();
            for id in ids {
                if put_counters(s, id, &CounterKind::PlusOnePlusOne, 1, ctx.controller) > 0 {
                    let event = if evolve {
                        crate::event::GameEvent::Evolved { object: id }
                    } else {
                        crate::event::GameEvent::Trained { object: id }
                    };
                    triggers::fire(s, event);
                }
            }
        }
        // Rules 702.134a / 702.134c.
        Effect::Mentor(what) => {
            for id in object_ids(s, ctx, what) {
                put_counters(s, id, &CounterKind::PlusOnePlusOne, 1, ctx.controller);
                let event = crate::event::GameEvent::Mentored {
                    mentor: ctx.source,
                    mentored: id,
                };
                triggers::fire(s, event);
            }
        }
        // Rule 702.131a.
        Effect::Ascend => crate::mechanics::ascend::spell_ascend(s, ctx.controller),
        Effect::PutThoseCounters { on } => {
            // Rules 122.6 / 608.2c: put by the player performing it.
            let by = ctx.performer.unwrap_or(ctx.controller);
            for id in object_ids(s, ctx, on) {
                // Rule 400.7: "on this creature" can't find a source that
                // has changed zones since (a new object).
                if matches!(on, Objects::This) && id != ctx.source {
                    continue;
                }
                for (kind, n) in &ctx.event_counters {
                    put_counters(s, id, kind, *n, by);
                }
            }
        }
        Effect::PutItsCounters { from, on } => {
            // Rule 122.8: not a move: the same number of each kind the
            // first object had as it last existed goes on the others.
            let Some(src) = objects_as_known(s, ctx, from).first().copied() else {
                return Progress::Continue;
            };
            let counters: Vec<(CounterKind, u32)> = s
                .last_known_object(src)
                .map(|o| o.counters.iter().map(|(k, n)| (k.clone(), *n)).collect())
                .unwrap_or_default();
            // Rules 122.6 / 608.2c: put by the player performing it.
            let by = ctx.performer.unwrap_or(ctx.controller);
            for id in object_ids(s, ctx, on) {
                for (kind, n) in &counters {
                    if *n > 0 {
                        put_counters(s, id, kind, *n, by);
                    }
                }
            }
        }
        // Rules 122.5 / 608.2d: "move a counter" of any kind: the kind is
        // chosen among those on the first object that can move.
        Effect::MoveCounters {
            from,
            to,
            counter: None,
            count,
        } => {
            let Some(dest) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            let Some(id) = object_ids(s, ctx, from).first().copied() else {
                return Progress::Continue;
            };
            if id == dest {
                return Progress::Continue;
            }
            let kinds: Vec<CounterKind> = s
                .removable_counters(id)
                .into_iter()
                .map(|(k, _)| k)
                .filter(|k| !s.cant_have_counters(dest, k))
                .collect();
            let with = |kind: CounterKind| Effect::MoveCounters {
                from: from.clone(),
                to: to.clone(),
                counter: Some(kind),
                count: count.clone(),
            };
            match kinds.as_slice() {
                [] => {}
                [kind] => queue.push_front(with(kind.clone())),
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::CounterKind {
                            object: id,
                            options: kinds,
                            onto: Some(dest),
                            moving: Some(Box::new(effect.clone())),
                            optional: false,
                        },
                    };
                }
            }
        }
        Effect::MoveCounters {
            from,
            to,
            counter: Some(counter),
            count,
        } => {
            let Some(dest) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            let most = count.as_ref().map(|c| amount(s, ctx, c).max(0) as u32);
            for id in object_ids(s, ctx, from) {
                let has = s.object(id).map_or(0, |o| o.counter(counter));
                let n = most.map_or(has, |m| m.min(has));
                move_counters(s, id, dest, counter, n, ctx.controller);
            }
        }
        Effect::MoveAllCounters { from, to } => {
            let Some(dest) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            for id in object_ids(s, ctx, from) {
                for (counter, n) in s.removable_counters(id) {
                    move_counters(s, id, dest, &counter, n, ctx.controller);
                }
            }
        }
        Effect::MoveAnyCounters { from, to } => {
            let Some(dest) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            move_any_counters(s, ctx, from, dest);
        }
        Effect::MoveCounterOfEachNewKind { from, to } => {
            if let (Some(id), Some(dest)) = (
                object_ids(s, ctx, from).first().copied(),
                object_ids(s, ctx, to).first().copied(),
            ) && id != dest
            {
                let has = |id| s.object(id).map(|o| o.counters.clone()).unwrap_or_default();
                let there = has(dest);
                let kinds: Vec<CounterKind> = has(id)
                    .into_iter()
                    .filter(|(k, n)| *n > 0 && there.get(k).is_none_or(|n| *n == 0))
                    .map(|(k, _)| k)
                    .collect();
                for kind in kinds {
                    // Rule 122.5: not onto one that can't have them.
                    if !s.cant_have_counters(dest, &kind) {
                        move_counters(s, id, dest, &kind, 1, ctx.controller);
                    }
                }
            }
        }
        Effect::MoveChosenCounters { from, to } => {
            ctx.last_count = Some(0);
            let (Some(id), Some(dest)) = (
                object_ids(s, ctx, from).first().copied(),
                object_ids(s, ctx, to).first().copied(),
            ) else {
                return Progress::Continue;
            };
            if id == dest {
                return Progress::Continue;
            }
            let kinds: Vec<(CounterKind, u32)> = s
                .removable_counters(id)
                .into_iter()
                .filter(|(k, _)| !s.cant_have_counters(dest, k))
                .collect();
            let mut options = counter_removals(&kinds, u32::MAX);
            options.retain(|o| o.iter().any(|(_, n)| *n > 0));
            match options.as_slice() {
                [] => {}
                [only] => {
                    let moved = move_chosen_counters(s, id, dest, only, ctx.controller);
                    ctx.last_count = Some(moved as i32);
                }
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::RemoveCounters {
                            from: Target::Object(id),
                            options,
                            onto: Some(dest),
                        },
                    };
                }
            }
        }
        Effect::PutCountersOfThoseKinds { on } => {
            for id in object_ids(s, ctx, on) {
                for (kind, _) in ctx.event_counters.clone() {
                    put_counters(s, id, &kind, 1, ctx.controller);
                }
            }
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
                && let Some(obj) = super::source_to_note_on(s, ctx.source)
            {
                obj.noted_types.push(kind);
            }
        }
        Effect::AtRandom(options) => {
            // Rule 608.2d: no player chooses; among those that apply now.
            let eligible: Vec<Effect> = options
                .iter()
                .filter(|(c, _)| condition_holds_with(s, c, ctx))
                .map(|(_, e)| e.clone())
                .collect();
            if !eligible.is_empty() {
                let i = s.rng.below(eligible.len() as u64) as usize;
                queue.push_front(eligible[i].clone());
            }
        }
        Effect::RemoveCounters {
            from,
            counter,
            count,
        } => {
            // Rule 608.2h: determined once, before any is removed (per
            // listing of an object, `Amount::Listings`: "for each counter
            // you put on a creature this way, remove one from it").
            let each: Vec<(ObjectId, u32)> = objects(s, ctx, from)
                .into_iter()
                .map(|(id, listings)| {
                    ctx.listings = listings;
                    (id, amount(s, ctx, count).max(0) as u32)
                })
                .collect();
            ctx.listings = 1;
            let mut removed = 0;
            for (id, n) in each {
                removed += remove_counters(s, id, counter, n, Some(ctx.controller));
            }
            ctx.last_count = Some(removed as i32);
        }
        Effect::RemoveUpToCounters { from, max } => {
            ctx.last_count = Some(0);
            // Rule 107.3a: "up to X", X as announced.
            let max = amount(s, ctx, max).max(0) as u32;
            return remove_up_to_counters(s, ctx, from, max, false);
        }
        // Rules 122.1 / 608.2d: asked object by object and kind by kind, the
        // total removed in `LastCount`.
        Effect::RemoveCountersFromAmong {
            from,
            counter,
            count,
            max,
        } => {
            // Rule 608.2h: how many is determined once.
            let count = count.as_ref().map(|n| amount(s, ctx, n).max(0) as u32);
            queue.push_front(Effect::RemoveCountersFromAmongNext {
                remaining: object_ids(s, ctx, from),
                counter: counter.clone(),
                after: None,
                removed: 0,
                max: max.as_ref().map(|n| amount(s, ctx, n).max(0) as u32),
                asked: false,
                count,
            });
        }
        Effect::RemoveCountersFromAmongNext {
            remaining,
            counter,
            after,
            removed,
            max,
            asked,
            count,
        } => {
            let mut removed = removed
                + if *asked {
                    ctx.last_count.unwrap_or(0).max(0) as u32
                } else {
                    0
                };
            // What's still to ask about: the kinds on each object, those of
            // the first of them after the one last asked about.
            let mut there: Vec<(usize, CounterKind, u32)> = vec![];
            for (i, id) in remaining.iter().enumerate() {
                let after = after.as_ref().filter(|_| i == 0);
                there.extend(
                    s.removable_counters(*id)
                        .into_iter()
                        .filter(|(kind, _)| {
                            counter.as_ref().is_none_or(|c| c == kind)
                                && after.is_none_or(|a| kind > a)
                        })
                        .map(|(kind, have)| (i, kind, have)),
                );
            }
            for (at, (i, kind, have)) in there.iter().enumerate() {
                // With a number to remove in all, no more than are still to
                // remove, and no fewer than the others leave to this kind.
                let (least, most) = match count {
                    // Rule 608.2d: "up to N" in all.
                    None => {
                        let left = max.map_or(u32::MAX, |max| max.saturating_sub(removed));
                        (0, left.min(*have))
                    }
                    Some(count) => {
                        let left = count.saturating_sub(removed);
                        let others = there[at + 1..].iter().map(|(.., n)| n).sum();
                        (left.saturating_sub(others).min(*have), left.min(*have))
                    }
                };
                let id = remaining[*i];
                if least == most {
                    if most > 0 {
                        removed += remove_counters(s, id, kind, most, Some(ctx.controller));
                    }
                    continue;
                }
                queue.push_front(Effect::RemoveCountersFromAmongNext {
                    remaining: remaining[*i..].to_vec(),
                    counter: counter.clone(),
                    after: Some(kind.clone()),
                    removed,
                    max: *max,
                    asked: true,
                    count: *count,
                });
                let options = counter_removals(&[(kind.clone(), most)], most);
                return Progress::Pause {
                    player: ctx.chooser.unwrap_or(ctx.controller),
                    choice: EffectChoice::RemoveCounters {
                        from: Target::Object(id),
                        onto: None,
                        options: options.into_iter().skip(least as usize).collect(),
                    },
                };
            }
            ctx.last_count = Some(removed as i32);
        }
        Effect::RemoveCountersOfAnyKind { from, count } => {
            ctx.last_count = Some(0);
            let n = amount(s, ctx, count).max(0) as u32;
            return remove_up_to_counters(s, ctx, from, n, true);
        }
        // Rule 122.1: every counter of every kind.
        Effect::RemoveAllCounters(what) => {
            let mut removed = 0;
            for id in object_ids(s, ctx, what) {
                let kinds: Vec<(CounterKind, u32)> = s
                    .object(id)
                    .map(|o| o.counters.iter().map(|(k, n)| (k.clone(), *n)).collect())
                    .unwrap_or_default();
                for (kind, n) in kinds {
                    removed += remove_counters(s, id, &kind, n, Some(ctx.controller));
                }
            }
            ctx.last_count = Some(removed as i32);
        }
        Effect::DoubleCounters { on, counter } => {
            // Rule 701.10e: for each kind, add as many as are already there.
            for id in object_ids(s, ctx, on) {
                let existing: Vec<(CounterKind, u32)> = s
                    .object(id)
                    .map(|o| {
                        o.counters
                            .iter()
                            .filter(|(k, _)| counter.as_ref().is_none_or(|c| c == *k))
                            .map(|(k, n)| (k.clone(), *n))
                            .collect()
                    })
                    .unwrap_or_default();
                for (kind, n) in existing {
                    put_counters(s, id, &kind, n, ctx.controller);
                }
            }
        }
        // Rules 701.22 and 701.25: scrying or surveilling with no cards to
        // look at asks nothing. Rules 701.22b / 701.25c: scry 0 and surveil 0
        // are no event; otherwise 701.22d / 701.25d: "whenever you scry"
        // triggers even when the library was empty.
        // Rule 701.22c: "each player scries" (`ForEachPlayer`): each in
        // APNAP order, the cards staying where they are until they move.
        Effect::Scry(n) => {
            let who = ctx.that_player.unwrap_or(ctx.controller);
            // How many, or what happens instead: the effect, for its
            // controller, from its source.
            type Scrying = (u32, Option<(Effect, PlayerId, ObjectId)>);
            let mut scrying: Scrying = (amount(s, ctx, n).max(0) as u32, None);
            // Rule 614.1a: "scry that many cards plus one instead", "draw
            // that many cards instead".
            crate::engine::replacement::apply_all(
                s,
                &mut scrying,
                who,
                crate::target::Target::Player(who),
                |s, (count, _)| {
                    msg!(
                        "replacement-event-scry",
                        player = s.player_arg(who),
                        count = *count
                    )
                },
                |s, (count, replaced)| {
                    // Rule 701.22b: scrying 0 is no event.
                    if *count == 0 || replaced.is_some() {
                        return vec![];
                    }
                    crate::engine::replacement::static_replacements(s, None, |e| {
                        matches!(e, ProposedEvent::Scry { .. })
                    })
                    .into_iter()
                    .filter_map(|(src, index, st)| match st {
                        StaticAbility::Replace {
                            event: ProposedEvent::Scry { who: p },
                            instead:
                                instead @ (Instead::Double | Instead::Plus(_) | Instead::Effect(_)),
                        } if GameState::who_ok(p, who, src.controller) => {
                            let instead = instead.evaluated(s, src.controller, src.id);
                            Some(crate::engine::replacement::Applicable::of_static(
                                src,
                                index,
                                (instead, src.controller, src.id),
                            ))
                        }
                        _ => None,
                    })
                    .collect()
                },
                |_, (count, replaced), (instead, controller, source)| match instead {
                    Instead::Effect(effect) => *replaced = Some((*effect, controller, source)),
                    instead => *count = modified_counter_count(*count, &instead),
                },
            );
            let (n, replaced) = scrying;
            if let Some((effect, controller, source)) = replaced {
                s.log(msg!(
                    "log-scry-replaced",
                    player = s.player_arg(who),
                    count = n
                ));
                // "That player" is the one who would have scried, "that
                // many" how many cards.
                let mut ctx = ResolutionContext::new(controller, source);
                ctx.that_player = Some(who);
                ctx.event_amount = n as i32;
                super::execute_replacement(s, &effect, &ctx);
                return Progress::Continue;
            }
            let looked: Vec<ObjectId> = s
                .player(who)
                .library
                .iter()
                .take(n as usize)
                .copied()
                .collect();
            if !looked.is_empty() {
                // Rules 701.22a / 701.20e: the scrying player looks at them.
                crate::visibility::show(s, &looked, Some(who), RevealEnds::Effect);
                return Progress::Pause {
                    player: who,
                    choice: EffectChoice::Scry { looked },
                };
            }
            if n > 0 {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Scried {
                        player: who,
                        looked: 0,
                    },
                );
            }
        }
        // Rule 701.29a: fateseal N: the controller looks at the top N of
        // another player's library and chooses which go to its bottom.
        Effect::Fateseal { amount: n, library } => {
            let n = amount(s, ctx, n).max(0) as usize;
            let chooser = ctx.controller;
            // One library at a time; a later one waits its turn.
            let mut owners = players(s, ctx, *library).into_iter();
            let Some(owner) = owners.next() else {
                return Progress::Continue;
            };
            for later in owners.rev() {
                queue.push_front(Effect::Fateseal {
                    amount: Amount::Fixed(n as i32),
                    library: PlayerRef::Specific(later),
                });
            }
            let looked: Vec<ObjectId> = s.player(owner).library.iter().take(n).copied().collect();
            if !looked.is_empty() {
                // Rule 701.29a: the fatesealing player looks at them.
                crate::visibility::show(s, &looked, Some(chooser), RevealEnds::Effect);
                return Progress::Pause {
                    player: chooser,
                    choice: EffectChoice::Fateseal { looked },
                };
            }
        }
        // Rule 701.46a: "if this permanent has no +1/+1 counters on it, put
        // N +1/+1 counters on it" — as though it had none if an effect
        // says so, which this adapt uses up (611.2a).
        Effect::Adapt(n) => {
            if let Some(id) = object_ids(s, ctx, &Objects::This).into_iter().next()
                && let Some(obj) = s.objects.get_mut(&id)
            {
                let ignore = std::mem::take(&mut obj.adapts_as_though_no_counters);
                if ignore || obj.counter(&crate::object::CounterKind::PlusOnePlusOne) == 0 {
                    queue.push_front(Effect::plus_one_counters_on_self(*n));
                }
            }
        }
        Effect::NextAdaptIgnoresCounters(what) => {
            for id in object_ids(s, ctx, what) {
                if let Some(obj) = s.objects.get_mut(&id) {
                    obj.adapts_as_though_no_counters = true;
                }
            }
        }
        Effect::Surveil(n) => {
            let who = ctx.that_player.unwrap_or(ctx.controller);
            let n = amount(s, ctx, n).max(0) as u32;
            moved(s, ctx, vec![]);
            // Rule 701.25a: "you may look at an additional N cards each
            // time you surveil" (`StaticAbility::SurveilLooksAtAdditional`).
            let additional: u32 = if n > 0 {
                let more = |st: &StaticAbility| {
                    matches!(st, StaticAbility::SurveilLooksAtAdditional { .. })
                };
                s.player_statics(who, more)
                    .iter()
                    .map(|st| match st {
                        StaticAbility::SurveilLooksAtAdditional { count } => *count,
                        _ => 0,
                    })
                    .sum()
            } else {
                0
            };
            let looked: Vec<ObjectId> = s
                .player(who)
                .library
                .iter()
                .take((n + additional) as usize)
                .copied()
                .collect();
            if !looked.is_empty() {
                // Rules 701.25a / 701.20e: the surveilling player looks at
                // them.
                crate::visibility::show(s, &looked, Some(who), RevealEnds::Effect);
                return Progress::Pause {
                    player: who,
                    choice: EffectChoice::Surveil { looked },
                };
            }
            // Nothing was put into the graveyard this way.
            moved(s, ctx, vec![]);
            if n > 0 {
                triggers::fire(s, crate::event::GameEvent::Surveilled { player: who });
            }
        }
        Effect::Mill { player, count } => {
            let count = amount(s, ctx, count).max(0) as u32;
            let mut milled = vec![];
            for p in players(s, ctx, *player) {
                milled.extend(mill(s, p, count).into_iter().map(|card| (p, card)));
            }
            let milled = fire_milled(s, milled);
            moved(s, ctx, milled);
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
        Effect::Search {
            shuffle,
            filter,
            max,
            together,
            destination,
        } => {
            // Rule 701.23a: the searching player looks at their whole
            // library; rule 608.2h: "up to N" is computed now.
            let chooser = ctx.that_player.unwrap_or(ctx.controller);
            let max = amount(s, ctx, max);
            // Rule 107.1c.
            let any_number = max == i32::MAX;
            let max = max.max(0) as usize;
            // Rule 701.24a: "then shuffle", unless the card shuffles once
            // after several searches.
            let rest = if *shuffle {
                RestDestination::ShuffleLibrary
            } else {
                RestDestination::Stay
            };
            // Rules 701.23 / 101.2: a player who can't search their
            // library ("players can't search libraries", an opponent's
            // "can't cause their controller to search their library"): no
            // search, though the library is still shuffled.
            if s.cant_search(chooser, chooser, ctx.controller) {
                if *destination == CardDestination::Stay {
                    ctx.last_chosen.clear();
                }
                moved(s, ctx, vec![]);
                if *shuffle {
                    shuffle_library(s, chooser);
                }
                return Progress::Continue;
            }
            let looked = looked_cards(s, ctx, chooser, &crate::effect::CardSource::Library);
            s.searching = Some(chooser);
            crate::visibility::show(s, &looked, Some(chooser), RevealEnds::Effect);
            if casts_while_searching(s, ctx, chooser, &looked, effect, queue) {
                return Progress::Continue;
            }
            searched_event(s, chooser, chooser);
            let candidates: Vec<ObjectId> = looked
                .iter()
                .copied()
                .filter(|id| {
                    targets::object_matches(s, filter, *id, Asker::of(ctx).as_player(chooser))
                })
                .collect();
            if candidates.is_empty() || max == 0 {
                s.searching = None;
                if *destination == CardDestination::Stay {
                    // Nothing found.
                    ctx.last_chosen.clear();
                }
                // Rule 608.2c: "that card" is none, not one an earlier
                // instruction moved; "that many" is 0.
                moved(s, ctx, vec![]);
                // Rule 701.24a: "then shuffle" happens all the same.
                let _ = put_rest(s, chooser, looked, rest);
                return Progress::Continue;
            }
            // Rule 701.23d: a search simply for a number of cards ("two
            // cards", no stated quality) must find that many, or as many as
            // there are; 701.23b: one for cards with a stated quality may
            // find fewer.
            let any_card = is_any_card(filter, together);
            // Rule 608.2c: "those permanents" are the ones named by now.
            let together = &fixed_together(s, ctx, together);
            let min = if any_card {
                max.min(candidates.len())
            } else {
                0
            };
            return Progress::Pause {
                player: chooser,
                choice: EffectChoice::ChooseCards {
                    min,
                    max,
                    candidates,
                    looked,
                    destination: *destination,
                    rest,
                    together: together.clone(),
                    shuffles: None,
                    reveals: reveals_chosen(destination, filter, together),
                    wanted: ctx.wanted_number(s, filter, chooser, any_number),
                },
            };
        }
        Effect::RevealUntil {
            player,
            filter,
            destination,
            rest,
            count,
            choose,
        } => {
            let Some(p) = per_player(s, ctx, *player, queue, |p| Effect::RevealUntil {
                player: PlayerRef::Specific(p),
                filter: filter.clone(),
                destination: *destination,
                rest: *rest,
                count: count.clone(),
                choose: choose.clone(),
            }) else {
                return Progress::Continue;
            };
            // Rule 701.20a: reveal from the top until enough match (608.2h:
            // how many computed now).
            let wanted = count
                .as_ref()
                .map_or(1, |n| amount(s, ctx, n).max(0) as usize);
            // Rule 608.2h: what the card must be ("with lesser mana value
            // [than the sacrificed creature]") is fixed as this resolves.
            let library = s.player(p).library.clone();
            let mut revealed = vec![];
            let mut found = vec![];
            for id in library {
                if found.len() >= wanted {
                    break;
                }
                if targets::object_matches(s, filter, id, Asker::of(ctx).as_player(p)) {
                    found.push(id);
                } else {
                    revealed.push(id);
                }
            }
            // Rule 701.20a: every card turned over is revealed.
            crate::visibility::show(s, &revealed, None, RevealEnds::Effect);
            crate::visibility::show(s, &found, None, RevealEnds::Effect);
            // Rule 608.2d: "put any number of those cards ...": chosen now.
            if let Some(choice) = choose {
                let looked: Vec<ObjectId> = s
                    .player(p)
                    .library
                    .iter()
                    .copied()
                    .filter(|id| found.contains(id) || revealed.contains(id))
                    .collect();
                let candidates: Vec<ObjectId> = looked
                    .iter()
                    .copied()
                    .filter(|id| {
                        targets::object_matches(s, &choice.filter, *id, Asker::of(ctx).as_player(p))
                    })
                    .collect();
                if candidates.is_empty() {
                    moved(s, ctx, vec![]);
                    let follow = put_rest(s, p, looked, *rest);
                    queue_follow_ups(queue, follow, vec![]);
                    return Progress::Continue;
                }
                return Progress::Pause {
                    player: ctx.controller,
                    choice: EffectChoice::ChooseCards {
                        min: 0,
                        max: candidates.len(),
                        candidates,
                        looked,
                        destination: *destination,
                        rest: *rest,
                        together: fixed_together(s, ctx, &choice.together),
                        shuffles: None,
                        reveals: false,
                        wanted: ctx.wanted_number(s, &choice.filter, p, true),
                    },
                };
            }
            // Rule 608.2c: with the revealed cards staying where they are,
            // "all revealed cards" for later instructions ("put all revealed
            // cards not cast this way on the bottom"): those still there.
            if *rest == RestDestination::Stay {
                let left = s
                    .player(p)
                    .library
                    .iter()
                    .copied()
                    .filter(|id| found.contains(id) || revealed.contains(id))
                    .collect();
                ctx.call(Name::ALL_REVEALED, Outcome::of(left));
            }
            // Rule 608.2c: "that card" is where it went.
            let mut arrived = vec![];
            // Rules 603.6a / 614.12: those put onto the battlefield enter at
            // the same time, each seeing the others enter. (A destination in
            // another zone enters nothing: the batch stays empty.)
            let together = found.len() > 1 && s.simultaneous_entries.is_none();
            if together {
                s.simultaneous_entries = Some(vec![]);
            }
            for id in found {
                arrived.extend(put_card(s, p, id, destination, ctx.source, ctx.controller));
            }
            if together {
                zones::finish_simultaneous_entries(s);
            }
            if *destination == CardDestination::Stay {
                ctx.last_chosen = arrived.clone();
            }
            moved(s, ctx, arrived.clone());
            let follow = put_rest(s, p, revealed, *rest);
            queue_follow_ups(queue, follow, arrived);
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
        // Rules 122.1 / 608.2h: the kinds among them as it begins, each
        // then put on one of those objects.
        Effect::CounterOfEachKindAmong { among, onto } => {
            let kinds = counter_kinds_among(s, ctx, among);
            let candidates = object_ids(s, ctx, onto);
            for counter in kinds.into_iter().rev() {
                queue.push_front(Effect::CounterOnOneOf {
                    counter,
                    candidates: candidates.clone(),
                });
            }
        }
        // Rules 122.1 / 608.2d: for each kind among them as it begins, one
        // of it or one of the other kind, or neither.
        Effect::MayCounterForEachKindAmong { among, onto, or } => {
            let put = |counter: &crate::object::CounterKind| Effect::PutCounters {
                on: onto.clone(),
                counter: counter.clone(),
                count: Amount::Fixed(1),
            };
            for kind in counter_kinds_among(s, ctx, among).into_iter().rev() {
                let one = if kind == *or {
                    put(or)
                } else {
                    Effect::ChoiceOf(vec![put(or), put(&kind)])
                };
                queue.push_front(Effect::Optional {
                    effect: Box::new(one),
                });
            }
        }
        // Rules 122.6 / 608.2d: the kind first, then one on each at once.
        Effect::CounterOfChosenKind {
            on,
            onto,
            only_if_lacking,
        } => {
            let Some(id) = object_ids(s, ctx, on).first().copied() else {
                return Progress::Continue;
            };
            let kinds: Vec<crate::object::CounterKind> =
                s.object(id).map(kinds_on).unwrap_or_default();
            let with = |counter: crate::object::CounterKind| {
                if *only_if_lacking {
                    Effect::CounterWhereLacking {
                        on: object_ids(s, ctx, onto),
                        counter,
                    }
                } else {
                    Effect::PutCounters {
                        on: onto.clone(),
                        counter,
                        count: Amount::Fixed(1),
                    }
                }
            };
            match kinds.as_slice() {
                [] => {}
                [kind] => queue.push_front(with(kind.clone())),
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::CounterKind {
                            object: id,
                            moving: Some(Box::new(with(kinds[0].clone()))),
                            options: kinds,
                            onto: None,
                            optional: false,
                        },
                    };
                }
            }
        }
        Effect::CounterWhereLacking { on, counter } => {
            let by = ctx.performer.unwrap_or(ctx.controller);
            for id in on {
                let lacks = s
                    .object(*id)
                    .is_some_and(|o| o.counters.get(counter).is_none_or(|n| *n == 0));
                if lacks {
                    put_counters(s, *id, counter, 1, by);
                }
            }
        }
        // Rules 122.6 / 608.2d: the controller chooses which one gets it.
        Effect::CounterOnOneOf {
            counter,
            candidates,
        } => {
            let alive: Vec<ObjectId> = candidates
                .iter()
                .copied()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
                .collect();
            match alive.as_slice() {
                [] => {}
                [only] => {
                    put_counters(s, *only, counter, 1, ctx.controller);
                }
                _ => {
                    queue.push_front(Effect::PutCounters {
                        on: Objects::LastChosen,
                        counter: counter.clone(),
                        count: Amount::Fixed(1),
                    });
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::ChooseObjects {
                            count: 1,
                            candidates: alive,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                            add_to_chosen: false,
                            counter: Some(counter.clone()),
                            counter_removed: false,
                            chosen_for: crate::state::ChosenFor::Nothing,
                            wanted: None,
                        },
                    };
                }
            }
        }
        Effect::Attach { what, to } => {
            // Rule 701.3a: each of them, in turn; "that many" /
            // "when one or more become attached this way" is how many did.
            let mut attached = 0;
            // Rule 702.6e: an equip planeswalker ability attaches as though
            // the planeswalker were a creature.
            let as_creature = crate::mechanics::equip::attaches_as_though_creature(
                s,
                ctx.source,
                ctx.ability_index,
            );
            // Rule 731.3c: "attach this to that creature" of the cards a
            // melded or merged permanent became: to one it can be attached
            // to (301.5c).
            let to = object_ids(s, ctx, to);
            for what in object_ids(s, ctx, what) {
                attached += to.iter().any(|to| attach(s, what, *to, as_creature)) as i32;
            }
            ctx.last_count = Some(attached);
        }
        // Rule 701.3d: each one it denotes that's attached to something.
        Effect::Unattach(what) => {
            let mut unattached = 0;
            for id in object_ids(s, ctx, what) {
                if s.object(id).is_some_and(|o| o.is_on_battlefield()) {
                    unattached += zones::unattach(s, id) as i32;
                }
            }
            ctx.last_count = Some(unattached);
        }
        // Rules 303.4f / 702.5d: under the effect's controller's control,
        // enchanting that player.
        Effect::PutOntoBattlefieldAttachedToPlayer { what, player } => {
            let Some(p) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            let mut arrived = vec![];
            for id in cards_to_move(s, ctx, what) {
                if !s.object(id).is_some_and(|o| {
                    matches!(
                        o.zone,
                        Zone::Graveyard(_) | Zone::Exile | Zone::Hand(_) | Zone::Library(_)
                    )
                }) {
                    continue;
                }
                if let Some(new) =
                    zones::move_to_battlefield_attached_to_player(s, id, ctx.controller, p)
                {
                    follow_target(ctx, what, id, new);
                    arrived.push(new);
                }
            }
            moved(s, ctx, arrived);
        }
        // Rules 702.95a / 702.95c-d.
        Effect::Pair {
            first,
            second,
            optional,
        } => {
            let a = object_ids(s, ctx, first).first().copied();
            let b = object_ids(s, ctx, second).first().copied();
            if let (Some(a), Some(b)) = (a, b)
                && crate::mechanics::soulbond::can_pair(s, a, b, ctx.controller)
            {
                if *optional {
                    queue.push_front(Effect::Optional {
                        effect: Box::new(Effect::Pair {
                            first: first.clone(),
                            second: second.clone(),
                            optional: false,
                        }),
                    });
                } else {
                    crate::mechanics::soulbond::pair(s, a, b, ctx.controller);
                }
            }
        }
        Effect::Blight {
            player,
            count,
            optional,
            then,
            otherwise,
        } => {
            let Some(p) = per_player(s, ctx, *player, queue, |p| Effect::Blight {
                player: PlayerRef::Specific(p),
                count: count.clone(),
                optional: *optional,
                then: then.clone(),
                otherwise: otherwise.clone(),
            }) else {
                return Progress::Continue;
            };
            let counters = amount(s, ctx, count).max(0) as u32;
            let candidates = crate::mechanics::blight::blightable(s, p);
            // Rule 701.68b: with none, a player can't blight.
            if candidates.is_empty() {
                if let Some(next) = otherwise {
                    queue.push_front((**next).clone());
                }
                return Progress::Continue;
            }
            // A required blight with a single creature has nothing to choose.
            if !*optional && candidates.len() == 1 {
                blight(s, ctx, p, candidates[0], counters);
                if let Some(next) = then {
                    queue.push_front((**next).clone());
                }
                return Progress::Continue;
            }
            return Progress::Pause {
                player: p,
                choice: EffectChoice::Blight {
                    counters,
                    candidates,
                    optional: *optional,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                },
            };
        }
        // Rules 118.12 / 101.4: each player in turn order may pay, also once
        // another has (Dash Hopes's ruling).
        Effect::AnyPlayerMayPay {
            cost,
            then,
            otherwise,
        } => {
            // What follows once a player has paid, and once none has.
            let (mut paid, mut declined) = (then.clone(), otherwise.clone());
            for p in s.apnap_order().into_iter().rev() {
                let ask = |then: &Option<Box<Effect>>, otherwise: &Option<Box<Effect>>| {
                    Some(Box::new(Effect::PayOrElse {
                        payer: PlayerRef::Specific(p),
                        cost: cost.clone(),
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }))
                };
                (paid, declined) = (ask(&paid, &paid), ask(&paid, &declined));
            }
            if let Some(first) = declined {
                queue.push_front(*first);
            }
        }
        Effect::PayOrElse {
            payer,
            cost,
            then,
            otherwise,
        } => {
            let Some(p) = per_player(s, ctx, *payer, queue, |p| Effect::PayOrElse {
                payer: PlayerRef::Specific(p),
                cost: cost.clone(),
                then: then.clone(),
                otherwise: otherwise.clone(),
            }) else {
                return Progress::Continue;
            };
            // Rules 118.12 / 608.2c: "if you do, ... the sacrificed
            // creature": what the payment does, from here to the start of
            // `then`, is `Name::PAID`.
            let named: Option<Box<Effect>>;
            let then = match then {
                Some(next) if crate::walk::reads_name(next, Name::PAID) => {
                    ctx.start_naming();
                    named = Some(Box::new(Effect::Sequence(vec![
                        Effect::Name(Name::PAID),
                        (**next).clone(),
                    ])));
                    &named
                }
                _ => then,
            };
            // Rules 702.30a / 118.9: an echo cost (the payment that is
            // followed by `EchoPaid`) the payer may pay another way.
            if matches!(then.as_deref(), Some(Effect::EchoPaid)) {
                let alternatives = alternative_echo_costs(s, p, ctx.source);
                if !alternatives.is_empty() {
                    queue.push_front(Effect::PayOrElse {
                        payer: PlayerRef::Specific(p),
                        cost: ResolutionCost::OneOf(
                            std::iter::once(cost.clone()).chain(alternatives).collect(),
                        ),
                        // Offered once: the cost chosen is asked for as a
                        // payment followed by this, not by `EchoPaid` alone.
                        then: Some(Box::new(Effect::Sequence(vec![Effect::EchoPaid]))),
                        otherwise: otherwise.clone(),
                    });
                    return Progress::Continue;
                }
            }
            // Rule 118.12: the player decides whether to pay as this resolves.
            let choice = match cost {
                ResolutionCost::Mana { mana, life } => EffectChoice::PayCost {
                    mana: mana.clone(),
                    life: *life,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: false,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: None,
                    any_number_of_times: false,
                    wanted: None,
                },
                // Rules 107.1c / 107.3: an X paid only with this color.
                ResolutionCost::AnyAmountOf(color) => EffectChoice::PayCost {
                    mana: vec![crate::mana::ManaSymbol::X].into(),
                    life: 0,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: false,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: Some(*color),
                    any_number_of_times: false,
                    wanted: None,
                },
                // Rule 118.12: the cost, as many times as the payer says.
                ResolutionCost::ManaAnyNumberOfTimes(mana) => EffectChoice::PayCost {
                    mana: mana.clone(),
                    life: 0,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: false,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: None,
                    any_number_of_times: true,
                    wanted: None,
                },
                // Rules 118.12 / 118.3: mana and cards from the graveyard,
                // paid together; too few cards there can't pay it.
                ResolutionCost::ManaAndExileFromGraveyard { mana, count } => {
                    if s.player(p).graveyard.len() < *count as usize {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::PayCost {
                        mana: mana.clone(),
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: *count,
                        collect_evidence: None,
                        exile: vec![],
                        sacrifice: vec![],
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: None,
                    }
                }
                // Rules 118.12 / 118.3 / 701.21a: mana and a permanent the
                // payer controls (not one that can't be sacrificed), paid
                // together; with none, it can't be paid.
                ResolutionCost::ManaAndSacrifice { mana, filter: f } => {
                    let candidates: Vec<ObjectId> = matching(s, ctx, f)
                        .into_iter()
                        .filter(|id| {
                            s.object(*id)
                                .is_some_and(|o| o.is_on_battlefield() && o.controller == p)
                        })
                        .filter(|id| !s.cant_be_sacrificed(*id))
                        .collect();
                    if candidates.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::PayCost {
                        mana: mana.clone(),
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: 0,
                        collect_evidence: None,
                        exile: vec![],
                        sacrifice: candidates,
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: ctx.wanted(s, f, ctx.controller),
                    }
                }
                // Rule 118.12: generic mana computed now (608.2h).
                ResolutionCost::ManaAmount { amount: n } => {
                    let n = amount(s, ctx, n).max(0) as u32;
                    let mut mana = crate::mana::ManaCost::default();
                    mana.add_generic(n);
                    EffectChoice::PayCost {
                        mana,
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: 0,
                        collect_evidence: None,
                        exile: vec![],
                        sacrifice: vec![],
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: None,
                    }
                }
                // Rules 118.12 / 202.1: an object's mana cost, reduced by
                // generic mana only (118.7a); 118.6: no mana cost can't be
                // paid. Rule 107.3h: X is 0 unless the object is a spell on
                // the stack, whose X is the one chosen as it was cast.
                ResolutionCost::ManaCostOf { of, reduced_by } => {
                    let cost = object_ids(s, ctx, of).first().and_then(|id| {
                        let spell_x = s.object(*id).filter(|o| o.zone == Zone::Stack).map(|o| o.x);
                        // Rules 202.1 / 708.2: its mana cost now (a
                        // face-down spell or permanent has none), or as it
                        // last existed.
                        s.object(*id)
                            .filter(|o| o.is_on_battlefield() || o.zone == Zone::Stack)
                            .and_then(|_| s.characteristics_arc(*id))
                            .or_else(|| {
                                s.last_known_object(*id)
                                    .or_else(|| s.object(*id))
                                    .map(|o| o.card.clone())
                            })
                            .and_then(|c| c.mana_cost.clone())
                            .map(|cost| (cost, spell_x.unwrap_or(0)))
                    });
                    let Some((mut mana, x)) = cost else {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    };
                    for m in &mut mana.symbols {
                        if *m == crate::mana::ManaSymbol::X {
                            *m = crate::mana::ManaSymbol::Generic(x);
                        }
                    }
                    mana.symbols
                        .retain(|m| *m != crate::mana::ManaSymbol::Generic(0));
                    crate::engine::casting::reduce_generic(&mut mana, *reduced_by);
                    EffectChoice::PayCost {
                        mana,
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: 0,
                        collect_evidence: None,
                        exile: vec![],
                        sacrifice: vec![],
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: None,
                    }
                }
                // Rules 118.12 / 701.9a: a matching card in hand, if any.
                ResolutionCost::DiscardMatching { filter: f } => {
                    let candidates: Vec<ObjectId> = s
                        .player(p)
                        .hand
                        .iter()
                        .copied()
                        .filter(|id| {
                            targets::matches_ignoring_zone(s, f, *id, Asker::of(ctx).as_player(p))
                        })
                        .collect();
                    if candidates.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::SacrificeOrDiscard {
                        candidates,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        sacrifice: None,
                        discard: ctx.wanted(s, f, p),
                    }
                }
                // Rule 119.4: life equal to an amount computed now.
                ResolutionCost::Life { amount: n } => EffectChoice::PayCost {
                    mana: crate::mana::ManaCost::default(),
                    life: amount(s, ctx, n).max(0),
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: false,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: None,
                    any_number_of_times: false,
                    wanted: None,
                },
                // Rules 701.9b / 118.3: a random discard needs the cards.
                ResolutionCost::DiscardAtRandom { count }
                    if s.player(p).hand.len() < *count as usize =>
                {
                    if let Some(next) = otherwise {
                        queue.push_front((**next).clone());
                    }
                    return Progress::Continue;
                }
                // Rules 107.14 / 118.3: energy computed now (608.2h); a
                // player with fewer counters can't pay it, so the choice is
                // only whether to pay.
                ResolutionCost::Energy { amount: n } => {
                    let n = amount(s, ctx, n).max(0);
                    if s.player(p).energy() < n as u32 {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::ChooseCost {
                        options: vec![ResolutionCost::Energy {
                            amount: Amount::Fixed(n),
                        }],
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 107.14 / 118.12: any amount of the payer's energy,
                // one option per amount; what follows has the amount paid
                // as X (the payment sets "that many", `Amount::LastCount`).
                // Paying none is not paying.
                ResolutionCost::AnyAmountOfEnergy => {
                    let has = s.player(p).energy() as i32;
                    if has == 0 {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::ChooseCost {
                        options: (1..=has)
                            .map(|n| ResolutionCost::Energy {
                                amount: Amount::Fixed(n),
                            })
                            .collect(),
                        then: Some(Box::new(Effect::Sequence(
                            std::iter::once(Effect::SetX(Amount::LastCount))
                                .chain(then.as_ref().map(|e| (**e).clone()))
                                .collect(),
                        ))),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 119.4 / 107.1c / 118.12: any amount of life up to
                // the payer's life total, one option per amount (119.8: none
                // if their life total can't change); paying none is not
                // paying.
                ResolutionCost::AnyAmountOfLife => {
                    let most = if crate::engine::costs::cant_pay_life(
                        s,
                        p,
                        crate::engine::costs::CostFor::Other,
                    ) {
                        0
                    } else {
                        s.player(p).life.max(0)
                    };
                    if most == 0 {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::ChooseCost {
                        options: (1..=most)
                            .map(|n| ResolutionCost::Life {
                                amount: Amount::Fixed(n),
                            })
                            .collect(),
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 118.12 / 122.1f: nothing more to choose than whether
                // to pay; 118.12a: or which of several costs.
                ResolutionCost::DiscardAtRandom { .. } | ResolutionCost::Poison { .. } => {
                    EffectChoice::ChooseCost {
                        options: vec![cost.clone()],
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 118.12 / 118.3: every part together, or none.
                ResolutionCost::All(parts) => match all_parts(s, ctx, p, parts, then, otherwise) {
                    Some(choice) => choice,
                    None => {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                },
                ResolutionCost::OneOf(options) => EffectChoice::ChooseCost {
                    options: options.clone(),
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                },
                // Rules 702.24a / 608.2h: the cost that many times, as one
                // cost paid whole or not at all.
                ResolutionCost::Times { cost: each, times } => {
                    let n = amount(s, ctx, times).max(0);
                    let next = match times_cost(each, n) {
                        // Paying it zero times is paying it.
                        _ if n == 0 => then.as_deref().cloned(),
                        Some(cost) => Some(Effect::PayOrElse {
                            payer: PlayerRef::Specific(p),
                            cost,
                            then: then.clone(),
                            otherwise: otherwise.clone(),
                        }),
                        // Rule 118.3: a form it can't multiply can't be paid.
                        None => otherwise.as_deref().cloned(),
                    };
                    if let Some(next) = next {
                        queue.push_front(next);
                    }
                    return Progress::Continue;
                }
                // Rules 118.1 / 118.3: an action the payer can take, or not.
                ResolutionCost::Perform { payable, effect } => {
                    // The payer is "that player" to the whole cost.
                    let mut payer = ctx.clone();
                    payer.that_player = Some(p);
                    if impossible(s, &payer, effect)
                        || payable
                            .as_ref()
                            .is_some_and(|c| !condition_holds_with(s, c, &payer))
                    {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::ChooseCost {
                        options: vec![cost.clone()],
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rule 701.67a: a waterbend cost, paid as it resolves.
                ResolutionCost::Waterbend { mana } => EffectChoice::PayCost {
                    mana: mana.clone(),
                    life: 0,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                    waterbend: true,
                    exile_from_graveyard: 0,
                    collect_evidence: None,
                    exile: vec![],
                    sacrifice: vec![],
                    sacrifice_count: 1,
                    perform: vec![],
                    discard: 0,
                    x_color: None,
                    any_number_of_times: false,
                    wanted: None,
                },
                ResolutionCost::Discard { count } => {
                    if s.player(p).hand.len() < *count as usize {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::Discard {
                        count: *count as usize,
                        optional: true,
                        up_to: false,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 701.21a / 701.9a: a matching permanent the payer
                // controls or card in their hand.
                ResolutionCost::SacrificeOrDiscard { sacrifice, discard } => {
                    let mut candidates: Vec<ObjectId> = matching(s, ctx, sacrifice)
                        .into_iter()
                        .filter(|id| {
                            s.object(*id)
                                .is_some_and(|o| o.is_on_battlefield() && o.controller == p)
                                && !s.cant_be_sacrificed(*id)
                        })
                        .collect();
                    candidates.extend(s.player(p).hand.iter().copied().filter(|id| {
                        targets::matches_ignoring_zone(s, discard, *id, Asker::of(ctx).as_player(p))
                    }));
                    if candidates.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::SacrificeOrDiscard {
                        candidates,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        sacrifice: ctx.wanted(s, sacrifice, ctx.controller),
                        discard: ctx.wanted(s, discard, p),
                    }
                }
                // Rule 701.4a: with nothing to behold, it can't be done.
                ResolutionCost::Behold { filter: f } => {
                    let candidates = crate::mechanics::behold::beholdable(s, p, f, ctx.source);
                    if candidates.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::Behold {
                        candidates,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        wanted: ctx.wanted(s, f, p),
                    }
                }
                // Rules 701.61a / 118.12a / 118.3: the ways the payer can
                // forage now; paying is foraging.
                ResolutionCost::Forage => {
                    let mut options = vec![];
                    if s.player(p).graveyard.len() >= crate::mechanics::forage::CARDS {
                        options.push(ResolutionCost::ManaAndExileFromGraveyard {
                            mana: crate::mana::ManaCost::default(),
                            count: crate::mechanics::forage::CARDS as u32,
                        });
                    }
                    let food = crate::mechanics::forage::food();
                    if matching(s, ctx, &food).into_iter().any(|id| {
                        s.object(id).is_some_and(|o| o.controller == p) && !s.cant_be_sacrificed(id)
                    }) {
                        options.push(ResolutionCost::Sacrifice { filter: food });
                    }
                    if options.is_empty() {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    let foraged = Effect::Foraged {
                        player: PlayerRef::Specific(p),
                    };
                    let then = match then {
                        Some(t) => Effect::seq(vec![foraged, (**t).clone()]),
                        None => foraged,
                    };
                    EffectChoice::ChooseCost {
                        options,
                        then: Some(Box::new(then)),
                        otherwise: otherwise.clone(),
                    }
                }
                // Rules 701.59a-b / 118.12: N computed now (608.2h); without
                // enough mana value in the payer's graveyard, or with an
                // object it also exiles gone, it can't be paid.
                ResolutionCost::CollectEvidence {
                    amount: n,
                    and_exile,
                } => {
                    let n = amount(s, ctx, n).max(0) as u32;
                    let exile: Vec<ObjectId> = and_exile
                        .as_ref()
                        .map(|o| object_ids(s, ctx, o))
                        .unwrap_or_default();
                    let exile_ok = and_exile.is_none()
                        || (!exile.is_empty()
                            && exile
                                .iter()
                                .all(|id| s.object(*id).is_some_and(|o| o.zone != Zone::Exile)));
                    if !exile_ok
                        || !crate::mechanics::collect_evidence::can_collect(s, p, n, &exile)
                    {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::PayCost {
                        mana: crate::mana::ManaCost::default(),
                        life: 0,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        waterbend: false,
                        exile_from_graveyard: 0,
                        collect_evidence: Some(n),
                        exile,
                        sacrifice: vec![],
                        sacrifice_count: 1,
                        perform: vec![],
                        discard: 0,
                        x_color: None,
                        any_number_of_times: false,
                        wanted: None,
                    }
                }
                ResolutionCost::Sacrifice { filter: f }
                | ResolutionCost::SacrificeSeveral { filter: f, .. } => {
                    let count = match cost {
                        ResolutionCost::SacrificeSeveral { count, .. } => (*count).max(1) as usize,
                        _ => 1,
                    };
                    // Rules 701.21a / 101.2: not one that can't be sacrificed.
                    let candidates: Vec<ObjectId> = matching(s, ctx, f)
                        .into_iter()
                        .filter(|id| s.object(*id).is_some_and(|o| o.controller == p))
                        .filter(|id| !s.cant_be_sacrificed(*id))
                        .collect();
                    // Rule 118.3: a cost can't be paid without the resources.
                    if candidates.len() < count {
                        if let Some(next) = otherwise {
                            queue.push_front((**next).clone());
                        }
                        return Progress::Continue;
                    }
                    EffectChoice::Sacrifice {
                        count,
                        candidates,
                        optional: true,
                        then: then.clone(),
                        otherwise: otherwise.clone(),
                        wanted: ctx.wanted(s, f, ctx.controller),
                    }
                }
            };
            return Progress::Pause { player: p, choice };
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
        Effect::CopyAbility { target } => {
            let Some(entry) = first_object(ctx, target)
                .and_then(|id| entry_to_copy(s, ctx, id))
                .filter(|e| !e.is_spell())
            else {
                return Progress::Continue;
            };
            if copy_ability(s, &entry, ctx.controller, None).is_none() {
                return Progress::Continue;
            }
            // Rule 707.10c: new targets may be chosen.
            if let Some(choice) = new_targets_of_copy(s) {
                return Progress::Pause {
                    player: ctx.controller,
                    choice,
                };
            }
        }
        Effect::DoubleX(what) => {
            for id in object_ids(s, ctx, what) {
                change_x(s, id, |x| x.saturating_mul(2));
            }
        }
        Effect::CopySpellForEachOtherTarget {
            target,
            among,
            copier,
            stage,
        } => {
            // Rule 707.10c: the player who copies it controls the copies.
            let Some(copier) = players(s, ctx, *copier).first().copied() else {
                return Progress::Continue;
            };
            let Some(id) = first_object(ctx, target) else {
                return Progress::Continue;
            };
            let Some(entry) = entry_to_copy(s, ctx, id) else {
                return Progress::Continue;
            };
            // Rule 707.10d: one copy per other permanent or player it could
            // target (for its own controller), each of the copy's targets
            // being that one.
            let others: Vec<Vec<Target>> = {
                let s: &GameState = s;
                let _layers = s.layer_session();
                let players = s.players.iter().map(|p| Target::Player(p.id));
                let permanents = s
                    .objects
                    .iter()
                    .filter(|(_, o)| o.is_on_battlefield())
                    .map(|(id, _)| Target::Object(*id));
                players
                    .chain(permanents)
                    .filter(|t| {
                        !entry
                            .targets
                            .iter()
                            .all(|x| x == t || *x == Target::Unchosen)
                    })
                    .filter(|t| match (t, among) {
                        (_, None) => true,
                        (Target::Object(o), Some(f)) => {
                            targets::object_matches(s, f, *o, Asker::of(ctx))
                        }
                        (_, Some(_)) => false,
                    })
                    .filter_map(|t| targeting_only(s, &entry, entry.controller, t))
                    .collect()
            };
            if entry.is_spell() && *stage == CopyStage::Begins {
                moved(s, ctx, vec![]);
                // Rule 614.1a: additional copies, with the original's targets
                // until new ones are chosen.
                let more = additional_copies(s, copier, id, others.len() as u32);
                if more > 0 {
                    queue.push_front(Effect::CopySpellForEachOtherTarget {
                        target: target.clone(),
                        among: among.clone(),
                        copier: PlayerRef::Specific(copier),
                        stage: CopyStage::GoesOn,
                    });
                    queue.push_front(Effect::CopySpell {
                        spells: target.clone(),
                        count: Amount::Fixed(more as i32),
                        except: Default::default(),
                        copy_targets: CopyTargets::MayChooseNew,
                        copier: PlayerRef::Specific(copier),
                        stage: CopyStage::Additional,
                    });
                    return Progress::Continue;
                }
            }
            // Their order is the controller's choice (707.10d): a default
            // order, tagged as one reorderable batch like simultaneous
            // triggers (`StackEntry::trigger_batch`).
            let batch =
                (others.len() > 1 && !entry.is_spell()).then(|| triggers::next_batch_number(s));
            for targets in others {
                let copy = if entry.is_spell() {
                    let except = crate::ability::CopyExceptions::default();
                    copy_spell(s, ctx, id, copier, &except, Some(targets.clone()))
                } else {
                    copy_ability(s, &entry, copier, Some(targets.clone()))
                };
                // Rule 113.6g: it can't be copied.
                let Some(copy) = copy else {
                    return Progress::Continue;
                };
                if let Some(e) = s.stack.last_mut() {
                    e.trigger_batch = batch;
                }
                // Rules 707.10c / 115.1: the copy is put onto the stack
                // targeting it.
                triggers::fire_became_targets(s, &targets, copy, copier, !entry.is_spell(), &[]);
            }
            // The additional copies are ordered with them.
            if entry.is_spell() {
                tag_copies(s, &ctx.last_moved);
            }
        }
        Effect::CopySpell {
            spells,
            count,
            except,
            copy_targets,
            copier,
            stage,
        } => {
            let n = amount(s, ctx, count).max(0);
            if n == 0 {
                return Progress::Continue;
            }
            let except = &except.computed(|a| amount(s, ctx, a));
            let ids = object_ids(s, ctx, spells);
            // Rule 707.10: "copy each of those spells": one spell at a time,
            // each copied `count` times before the next.
            if ids.len() > 1 {
                for id in ids.into_iter().rev() {
                    queue.push_front(Effect::CopySpell {
                        spells: Objects::Matching(
                            ObjectFilter::in_zone(crate::target::FilterZone::Stack)
                                .with(crate::target::Predicate::ObjectIn(vec![id])),
                        ),
                        count: Amount::Fixed(n),
                        except: except.clone(),
                        copy_targets: copy_targets.clone(),
                        copier: *copier,
                        stage: CopyStage::Begins,
                    });
                }
                return Progress::Continue;
            }
            let Some(id) = ids.first().copied() else {
                return Progress::Continue;
            };
            // Rule 707.10c: the player who copies it controls the copies.
            let who = *copier;
            let Some(copier) = players(s, ctx, who).first().copied() else {
                return Progress::Continue;
            };
            // Rule 707.10e: "the copy targets [object]": every target of the
            // copy is that object; if it isn't a legal target for each of
            // them, the copy isn't created.
            let named = match copy_targets {
                CopyTargets::Become(to) => {
                    let new = object_ids(s, ctx, to).first().copied();
                    let only = new.zip(entry_to_copy(s, ctx, id)).and_then(|(new, entry)| {
                        targeting_only(s, &entry, copier, Target::Object(new))
                    });
                    match only {
                        Some(targets) => Some(targets),
                        None => {
                            s.log(msg!("log-not-copied", card = s.name_arg(id)));
                            return Progress::Continue;
                        }
                    }
                }
                _ => None,
            };
            let left = |count: i32, stage: CopyStage| Effect::CopySpell {
                spells: spells.clone(),
                count: Amount::Fixed(count),
                except: except.clone(),
                copy_targets: copy_targets.clone(),
                copier: who,
                stage,
            };
            if *stage == CopyStage::Begins {
                moved(s, ctx, vec![]);
                // Rule 614.1a: "copy it that many times plus an additional
                // time" replaces the whole instruction.
                let more = additional_copies(s, copier, id, n as u32) as i32;
                if more > 0 {
                    queue.push_front(left(n, CopyStage::GoesOn));
                    queue.push_front(left(more, CopyStage::Additional));
                    return Progress::Continue;
                }
            }
            let stage = match stage {
                CopyStage::Begins => CopyStage::GoesOn,
                begun => *begun,
            };
            if n > 1 {
                queue.push_front(left(n - 1, stage));
            }
            if copy_spell(s, ctx, id, copier, except, named).is_none() {
                return Progress::Continue;
            }
            if *copy_targets != CopyTargets::MayChooseNew && stage != CopyStage::Additional {
                // Rule 707.10: the copy keeps the original's targets (or,
                // 707.10e, has the named one); nothing is chosen anew.
                let Some(entry) = s.stack.last() else {
                    return Progress::Continue;
                };
                let (fresh, copy) = (entry.targets.clone(), entry.source_object());
                // Rule 115.1: put onto the stack, it targets them.
                triggers::fire_became_targets(s, &fresh, copy, copier, false, &[]);
                if n == 1 {
                    tag_copies(s, &ctx.last_moved);
                }
                return Progress::Continue;
            }
            if let Some(choice) = new_targets_of_copy(s) {
                return Progress::Pause {
                    player: copier,
                    choice,
                };
            }
        }
        Effect::CopySpellBy { spell, copier } => {
            // Rules 707.10 / 707.10c: each of those players creates and
            // controls a copy and may choose new targets for it, in turn.
            let Some(id) = object_ids(s, ctx, spell).first().copied() else {
                return Progress::Continue;
            };
            moved(s, ctx, vec![]);
            let mut each = vec![];
            for p in players(s, ctx, *copier) {
                each.push(Effect::CopySpell {
                    spells: spell.clone(),
                    // Rule 614.1a: and the additional copies.
                    count: Amount::Fixed(1 + additional_copies(s, p, id, 1) as i32),
                    except: Default::default(),
                    copy_targets: CopyTargets::MayChooseNew,
                    copier: PlayerRef::Specific(p),
                    stage: CopyStage::GoesOn,
                });
            }
            for one in each.into_iter().rev() {
                queue.push_front(one);
            }
        }
        Effect::Delayed {
            at,
            effect,
            targets: specs,
            this_turn,
        } => {
            // Rule 603.7a: a delayed triggered ability, with the objects it
            // refers to fixed now (603.7c); 603.7b: "this turn" ones expire.
            // Rules 603.7d-e: its source is the resolving spell, or the
            // source of the resolving ability, and its controller is whoever
            // controlled that spell or ability as it resolved.
            // The objects the previous instruction moved or created follow
            // the targets ("exile that token at end of combat").
            // Rule 603.7c: "that player" in "that player's next end step"
            // is fixed now; with no such player it would never trigger.
            let step_of = match at {
                DelayedAt::NextEndStepOf(p) | DelayedAt::StepOfNextTurnOf(_, p) => {
                    match players(s, ctx, *p).first() {
                        Some(p) => Some(*p),
                        None => return Progress::Continue,
                    }
                }
                _ => None,
            };
            let targets = ctx
                .targets
                .iter()
                .map(|t| t.unwrap_or(Target::Object(ObjectId(u32::MAX))))
                .chain(ctx.last_moved.iter().map(|id| Target::Object(*id)))
                // What it names stays known until then (608.2h).
                .chain(
                    ctx.known
                        .iter()
                        .filter(|(name, _)| crate::walk::reads_name(effect, *name))
                        .flat_map(|(_, done)| done.objects.iter().map(|id| Target::Object(*id))),
                )
                .collect();
            s.delayed_triggers.push(DelayedTrigger {
                outer_roles: ctx.roles,
                source_found: triggers::this_when_created(s, ctx),
                key: None,
                origin: Some(s.origin_in(ctx)),
                // Rule 701.27g: its source as it is now.
                source_transformations: s
                    .object(ctx.source)
                    .filter(|o| o.is_on_battlefield())
                    .map(|o| o.transformations),
                controller: ctx.controller,
                source: ctx.source,
                source_name: s.name_of(ctx.source),
                // Rule 603.7c: "that creature" in its trigger event is fixed.
                at: match at {
                    // Rule 611.2b: the duration is fixed now; one that
                    // can't start never triggers.
                    DelayedAt::WheneverForAsLongAs { trigger, lasts, .. } => {
                        let Some(duration) = for_as_long_as(s, ctx, lasts) else {
                            return Progress::Continue;
                        };
                        DelayedAt::WheneverForAsLongAs {
                            trigger: ctx.capture(s, trigger),
                            lasts: lasts.clone(),
                            duration: Some(duration),
                        }
                    }
                    // Rule 603.7c: "that turn" is the extra turn just created.
                    DelayedAt::EndStepOfExtraTurn(None) => {
                        DelayedAt::EndStepOfExtraTurn(s.turn.extra_turns.iter().map(|t| t.id).max())
                    }
                    // Rule 603.7c: "that combat" is the combat phase just
                    // created.
                    // The most recently created additional combat phase
                    // (identities are timestamps), one still to be added
                    // after a later main phase included.
                    DelayedAt::BeginningOfAddedCombat(None) => {
                        DelayedAt::BeginningOfAddedCombat(last_added_combat(s))
                    }
                    DelayedAt::NextEndStepOf(_) => {
                        DelayedAt::NextEndStepOf(PlayerRef::Specific(step_of.expect("fixed above")))
                    }
                    DelayedAt::StepOfNextTurnOf(step, _) => DelayedAt::StepOfNextTurnOf(
                        *step,
                        PlayerRef::Specific(step_of.expect("fixed above")),
                    ),
                    // Rule 603.7c: "it", of the objects this instruction is
                    // followed for.
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Affected,
                        to_graveyard,
                        to_exile,
                        elsewhere,
                    } => DelayedAt::LeavesBattlefield {
                        target: Objects::Matching(
                            ObjectFilter::in_zone(crate::target::FilterZone::Any).with(
                                crate::target::Predicate::ObjectIn(
                                    ctx.affected.into_iter().collect(),
                                ),
                            ),
                        ),
                        to_graveyard: *to_graveyard,
                        to_exile: *to_exile,
                        elsewhere: *elsewhere,
                    },
                    // Rules 603.7c / 400.7h: what it waits for ("when you
                    // cast it": the card this resolution names, found as
                    // the spell it becomes; "when it dies").
                    at => ctx.capture(s, at),
                },
                targets,
                // Rule 603.7c: the objects chosen before it was created are
                // the ones it refers to ("unattach it"), and so are the
                // objects the previous instruction moved or created
                // ("sacrifice them": `Objects::LastMoved`).
                effect: {
                    let mut prefix = vec![];
                    // Rule 603.7c: "that player", of those this instruction
                    // is followed for.
                    if ctx.that_player.is_some() {
                        prefix.push(Effect::BindPlayer(ctx.that_player));
                    }
                    if !ctx.known.is_empty() {
                        prefix.push(Effect::Known(ctx.known.clone()));
                    }
                    if !ctx.last_chosen.is_empty() {
                        prefix.push(Effect::LastChosenAre(ctx.last_chosen.clone()));
                    }
                    if !ctx.last_moved.is_empty() {
                        prefix.push(Effect::LastMovedAre(ctx.last_moved.clone()));
                    }
                    if !ctx.tracked.is_empty() {
                        prefix.push(Effect::TrackedAre(ctx.tracked.clone()));
                    }
                    if !ctx.paid_for_cost.is_empty() {
                        prefix.push(Effect::PaidForCostAre(ctx.paid_for_cost.clone()));
                    }
                    if let Some(id) = ctx.last_sacrificed {
                        prefix.push(Effect::LastSacrificedIs(id));
                    }
                    let effect = keeping_this_ability(s, ctx, effect);
                    if prefix.is_empty() {
                        effect
                    } else {
                        prefix.push(effect);
                        Effect::Sequence(prefix)
                    }
                },
                this_turn: *this_turn
                    || matches!(
                        at,
                        DelayedAt::YouNextCast(_)
                            | DelayedAt::TapsForManaThisTurn(_)
                            | DelayedAt::WheneverThisTurn(_)
                    ),
                x: ctx.x,
                target_specs: specs.clone(),
                created_turn: s.turn.number,
            });
        }
        Effect::ReflexiveTrigger { targets, effect } => {
            let effect = keeping_this_ability(s, ctx, effect);
            triggers::queue_reflexive(s, ctx, targets.clone(), effect);
        }
        // Rules 603.12 / 700.2d: "when you do, choose up to that many —",
        // the number known now.
        Effect::ReflexiveModalTrigger {
            modes,
            choose,
            up_to,
        } => {
            let n = amount(s, ctx, choose).max(0) as u32;
            if n > 0 {
                triggers::queue_reflexive(s, ctx, vec![], Effect::Sequence(vec![]));
                if let Some(t) = s.pending_triggers.last_mut() {
                    t.modes = modes.clone();
                    t.modes_choose = n;
                    t.modes_up_to = *up_to;
                }
            }
        }
        Effect::ChangeTextWords {
            what,
            words,
            until_end_of_turn,
        } => {
            let affected = object_ids(s, ctx, what);
            if !affected.is_empty() {
                return Progress::Pause {
                    player: ctx.controller,
                    choice: EffectChoice::ChangeText {
                        affected,
                        options: words.map_or_else(
                            crate::effect::TextWord::all_replacements,
                            crate::effect::TextWord::replacements_of,
                        ),
                        // Rule 611.2a: "until end of turn".
                        until_end_of_turn: *until_end_of_turn,
                    },
                };
            }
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
        Effect::ChangeCreatureTypeText { what, not_to, to } => {
            let affected = object_ids(s, ctx, what);
            if !affected.is_empty() {
                return Progress::Pause {
                    player: ctx.controller,
                    choice: EffectChoice::ChangeCreatureType {
                        affected,
                        from: None,
                        not_to: not_to.clone(),
                        to: to.clone(),
                    },
                };
            }
        }
        Effect::DamageShield(spec) => create_damage_shields(s, ctx, spec),
        Effect::GrantSpecialAction { cost, effect } => {
            s.special_actions.push(crate::state::SpecialActionGrant {
                controller: ctx.controller,
                source: ctx.source,
                source_name: s.name_of(ctx.source),
                cost: cost.clone(),
                effect: (**effect).clone(),
                targets: ctx.targets.clone(),
                stops: None,
                costs: vec![],
                ends: None,
            });
        }
        // Rule 116.2c: "unless [payer] pays [cost] before that step": a
        // special action stopping the delayed triggered ability just
        // created (603.7) from triggering.
        Effect::MayPayToStopDelayedTrigger { payer, cost } => {
            let payers = players(s, ctx, *payer);
            let key = s.next_timestamp;
            let Some(delayed) = s
                .delayed_triggers
                .last_mut()
                .filter(|d| d.source == ctx.source && d.key.is_none())
            else {
                return Progress::Continue;
            };
            delayed.key = Some(key);
            s.next_timestamp += 1;
            for p in payers {
                s.special_actions.push(crate::state::SpecialActionGrant {
                    controller: p,
                    source: ctx.source,
                    source_name: s.name_of(ctx.source),
                    cost: cost.clone(),
                    effect: Effect::Sequence(vec![]),
                    targets: ctx.targets.clone(),
                    stops: Some(key),
                    costs: vec![],
                    ends: None,
                });
            }
        }
        // Rule 116.2c: "you may pay [cost] to end this effect".
        Effect::MayPayToEnd { effect, cost } => {
            let key = s.next_timestamp;
            s.next_timestamp += 1;
            crate::engine::resolve::execute(s, effect, ctx);
            let mut made = false;
            for e in &mut s.continuous_effects {
                if e.timestamp > key && e.key.is_none() {
                    e.key = Some(key);
                    made = true;
                }
            }
            if made {
                s.special_actions.push(crate::state::SpecialActionGrant {
                    controller: ctx.controller,
                    source: ctx.source,
                    source_name: s.name_of(ctx.source),
                    cost: cost.clone(),
                    costs: vec![],
                    effect: Effect::Sequence(vec![]),
                    targets: vec![],
                    stops: None,
                    ends: Some(key),
                });
            }
        }
        Effect::BecomeCopy {
            what,
            of,
            except,
            keep_this_ability,
            until_end_of_turn,
        } => {
            let Some((target, look_back)) = originals_to_copy(s, ctx, of).first().copied() else {
                return Progress::Continue;
            };
            // Rule 707.8: the face that's up, not the double-faced card;
            // rule 707.2: the copiable values as they are now (a card in
            // exile included: "a copy of the exiled card"). Rule 608.2h: an
            // object that has left its zone (a spell countered while the
            // ability waited, a creature this exiled) is copied as it last
            // existed.
            let copied = if except.of_card {
                s.card_it_is(target).map(|card| card.face_copy())
            } else {
                let now = s.object(target);
                match look_back {
                    true => s.last_known_object(target),
                    false => now.or_else(|| s.last_known.get(&target).map(|o| &**o)),
                }
                .map(|o| o.copiable_values().face_copy())
            };
            let Some(copied) = copied else {
                return Progress::Continue;
            };
            let copied_name = if except.of_card {
                Arg::name(copied.name.clone())
            } else {
                s.name_arg(target)
            };
            // Rule 707.9a: "and it has this ability": the resolving ability.
            let mut except = except.computed(|a| amount(s, ctx, a));
            if *keep_this_ability {
                except.add_abilities.extend(this_ability(s, ctx));
            }
            let copiers: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
                .collect();
            for id in copiers {
                let me = s.object(id).unwrap();
                // Rule 707.4: it copies the other object's copiable values
                // (707.2, the object's `card`) while remaining the same
                // object; what it really is stays `original_card`.
                let own = me.original_card.clone().unwrap_or_else(|| me.card.clone());
                let mut card = copied.clone();
                // Rules 707.9b / 719.3b: exceptions about its own values
                // read them (prototyped, if it was cast so).
                let own_values = crate::mechanics::prototype::own_values(me);
                let types = |c: &CardDefinition| zones::permanent_types_as(s, id, c);
                let mut extra =
                    zones::copy_with_exceptions(&mut card, &own_values, &except, &types);
                extra.extend(zones::copied_object_counters(
                    s,
                    &except,
                    target,
                    id,
                    ctx.controller,
                ));
                s.log(msg!(
                    "log-becomes-copy",
                    card = s.name_arg(id),
                    copied = copied_name.clone()
                ));
                // Rule 611.2a: "until end of turn" (or the duration a
                // wrapping effect gives it, 611.2b): what it was comes back
                // as the effect ends (514.2).
                // One with no duration is recorded over one that will end, so
                // that it still decides then (613.7).
                let over_another = s.continuous_effects.iter().any(|e| {
                    e.affected.first() == Some(&id)
                        && matches!(e.kind, ContinuousEffectKind::CopyEnds { .. })
                });
                // Rules 607.5a / 707.6: no choice was made for the abilities
                // it copies, so what they refer to is undefined.
                let choices = targets::set_aside_choices(s, id);
                if *until_end_of_turn || over_another {
                    let me = s.object(id).unwrap();
                    let kind = crate::mechanics::merge::copy_ends(me, choices);
                    let duration = if *until_end_of_turn {
                        Duration::UntilEndOfTurn
                    } else {
                        Duration::Permanent
                    };
                    add_continuous_with(s, kind, vec![id], duration);
                }
                let me = s.object_mut(id).unwrap();
                me.card = card.into();
                me.original_card = Some(own);
                // Rule 110.5c: a flipped permanent stays flipped.
                me.set_half();
                crate::mechanics::merge::became_a_copy(me);
                zones::copied_as_it_enters(s, id);
                for (counter, n) in extra {
                    put_counters(s, id, &counter, n, ctx.controller);
                }
            }
        }
        // Rule 702.24a: "whenever you pay this enchantment's cumulative
        // upkeep", with the mana the payment spent.
        Effect::CumulativeUpkeepPaid => {
            triggers::fire(
                s,
                crate::event::GameEvent::CumulativeUpkeepPaid {
                    object: ctx.source,
                    mana: ctx.mana_paid.clone(),
                },
            );
        }
        // Rule 702.24a: "when a player doesn't pay this enchantment's
        // cumulative upkeep".
        Effect::CumulativeUpkeepUnpaid => {
            triggers::fire(
                s,
                crate::event::GameEvent::CumulativeUpkeepUnpaid {
                    object: ctx.source,
                    player: ctx.controller,
                },
            );
        }
        // Rules 702.65a-b: exchange this Aura with an Aura card in hand,
        // both halves or nothing.
        Effect::AuraSwap { with } => {
            let host = s
                .object(ctx.source)
                .filter(|o| o.is_on_battlefield())
                .and_then(|o| o.attached_to);
            let card = object_ids(s, ctx, with).into_iter().next();
            if let (Some(host), Some(card)) = (host, card) {
                let in_hand = s
                    .object(card)
                    .is_some_and(|o| o.zone == Zone::Hand(o.owner) && o.owner == ctx.controller);
                if in_hand
                    && targets::can_enchant(s, card, host, ctx.controller)
                    && !targets::protected_from(s, host, Some(card))
                {
                    zones::move_to_battlefield_attached(s, card, ctx.controller, host);
                    if let Some(owner) = s.object(ctx.source).map(|o| o.owner) {
                        zones::move_object(s, ctx.source, Zone::Hand(owner));
                    }
                }
            }
        }
        // Rule 702.30a: "when this creature's echo cost is paid".
        Effect::EchoPaid => {
            triggers::fire(s, crate::event::GameEvent::EchoPaid { object: ctx.source });
        }
        Effect::BecomesCrewed => {
            if s.object(ctx.source).is_some_and(|o| o.is_on_battlefield()) {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Crewed {
                        object: ctx.source,
                        by: ctx.paid_for_cost.len() as u32,
                    },
                );
            }
        }
        Effect::Shuffle { player } => {
            for p in players(s, ctx, *player) {
                shuffle_library(s, p);
            }
        }
        // Rule 106.4: the player loses all their unspent mana.
        // Rule 615.12: for this resolution's damage only.
        Effect::DamageCantBePrevented => {
            let rule = StaticAbility::damage_from_cant_be_prevented(ObjectFilter::them());
            crate::engine::zones::rule_about(
                s,
                ctx.controller,
                rule,
                ctx.source,
                Duration::UntilResolved,
            );
        }
        Effect::LoseUnspentMana(who) => {
            let mut lost = vec![];
            for p in players(s, ctx, *who) {
                lost.extend(crate::mechanics::firebending::lose_unspent_mana(
                    s, p, false,
                ));
            }
            ctx.last_count = Some(lost.len() as i32);
            ctx.mana_lost = lost;
        }
        // Rule 106.13: the mana itself, its sources, restrictions and
        // additional effects unchanged; only what replaces the adding of
        // mana (614.1a) changes its type or how much there is.
        Effect::AddManaLostThisWay => {
            let to = ctx.that_player.unwrap_or(ctx.controller);
            let lost = std::mem::take(&mut ctx.mana_lost);
            let kinds = replaced_mana(s, ctx, lost.iter().map(|u| u.kind).collect());
            for (unit, kind) in lost.iter().cycle().zip(kinds) {
                s.player_mut(to).mana_pool.add_unit(ManaUnit {
                    kind,
                    ..unit.clone()
                });
            }
            log_mana(s, to);
        }
        // Rules 605.3 / 608.2d: one permanent at a time, in the order the
        // player chooses.
        Effect::ActivateManaAbilityOfEach { player, what } => {
            let Some(p) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            let permanents = matching(s, ctx, what)
                .into_iter()
                .filter(|id| {
                    s.object(*id)
                        .is_some_and(|o| o.is_on_battlefield() && o.controller == p)
                })
                .collect();
            if let Some(choice) = super::mana_of_each::ask(s, p, permanents) {
                return Progress::Pause { player: p, choice };
            }
        }
        Effect::DoubleMana => {
            // Rule 701.10f: add as much of each type as there already is.
            let pool = &s.player(ctx.controller).mana_pool;
            let counts: Vec<(ManaType, u32)> = ManaType::ALL
                .iter()
                .map(|t| (*t, pool.get(*t)))
                .filter(|(_, n)| *n > 0)
                .collect();
            let added = counts
                .into_iter()
                .flat_map(|(t, n)| vec![t; n as usize])
                .collect();
            for t in replaced_mana(s, ctx, added) {
                s.player_mut(ctx.controller).mana_pool.add(t, 1);
            }
            log_mana(s, ctx.controller);
        }
        Effect::ExchangeLifeTotals { a, b } => {
            // Rules 701.12a / 701.12c: each gains or loses the difference;
            // a player who can't gain (or lose) life can't be given a
            // higher (or lower) total, and then nothing is exchanged.
            let (Some(pa), Some(pb)) = (
                players(s, ctx, *a).first().copied(),
                players(s, ctx, *b).first().copied(),
            ) else {
                return Progress::Continue;
            };
            let (la, lb) = (s.player(pa).life, s.player(pb).life);
            let can = |p: PlayerId, from: i32, to: i32| {
                if to > from {
                    !s.cant_gain_life(p)
                } else if to < from {
                    !s.cant_lose_life(p)
                } else {
                    true
                }
            };
            if pa != pb && can(pa, la, lb) && can(pb, lb, la) {
                for (p, from, to) in [(pa, la, lb), (pb, lb, la)] {
                    if to > from {
                        gain_life(s, p, to - from, Some(ctx.source), Some(ctx.controller));
                    } else {
                        lose_life(s, p, from - to, ctx.controller);
                    }
                }
            }
        }
        Effect::ExchangeLifeWithPowerToughness {
            player,
            what,
            toughness,
        } => {
            let (Some(p), Some(id)) = (
                players(s, ctx, *player).first().copied(),
                object_ids(s, ctx, what).first().copied(),
            ) else {
                return Progress::Continue;
            };
            let value = if *toughness {
                s.toughness(id)
            } else {
                s.power(id)
            };
            let Some(value) = value else {
                return Progress::Continue;
            };
            let life = s.player(p).life;
            let allowed = if value > life {
                !s.cant_gain_life(p)
            } else if value < life {
                !s.cant_lose_life(p)
            } else {
                true
            };
            if !allowed {
                return Progress::Continue;
            }
            if value > life {
                gain_life(s, p, value - life, Some(ctx.source), Some(ctx.controller));
            } else if value < life {
                lose_life(s, p, life - value, ctx.controller);
            }
            let changes = if *toughness {
                crate::effect::CharacteristicChanges {
                    set_base_toughness: Some(life),
                    ..Default::default()
                }
            } else {
                crate::effect::CharacteristicChanges {
                    set_base_power: Some(life),
                    ..Default::default()
                }
            };
            s.log(msg!(
                "log-exchanges-life",
                player = s.player_arg(p),
                life = life,
                card = s.name_arg(id),
                value = value
            ));
            continuous_on(
                s,
                ctx,
                what,
                ContinuousEffectKind::Characteristics(changes),
                false,
            );
        }
        Effect::ExchangeZones { player, a, b } => {
            // Rules 701.12d / 701.12f: the cards trade zones, all at once
            // (each zone's cards as they were before), even if one of the
            // zones is empty.
            for p in players(s, ctx, *player) {
                use crate::target::FilterZone;
                let zone = |z: &FilterZone| match z {
                    FilterZone::Hand => Some(Zone::Hand(p)),
                    FilterZone::Library => Some(Zone::Library(p)),
                    FilterZone::Graveyard => Some(Zone::Graveyard(p)),
                    _ => None,
                };
                let (Some(za), Some(zb)) = (zone(a), zone(b)) else {
                    continue;
                };
                let cards_in = |s: &GameState, z: Zone| match z {
                    Zone::Hand(_) => s.player(p).hand.clone(),
                    Zone::Library(_) => s.player(p).library.clone(),
                    _ => s.player(p).graveyard.clone(),
                };
                let from_a = cards_in(s, za);
                let from_b = cards_in(s, zb);
                for id in from_a {
                    zones::move_object(s, id, zb);
                }
                for id in from_b {
                    zones::move_object(s, id, za);
                }
            }
        }
        // Rule 115.7a: all of its targets change, each to another legal one,
        // or none does (a target that can't change stays, and then none
        // changes). 115.7e: only the final set is checked for legality.
        Effect::ChangeTheTargetsOfTarget { target }
        | Effect::ChangeTargetOfTarget { target, .. } => {
            if let Some(id) = ctx.object_target(*target)
                && let Some(pos) = s.stack.iter().position(|e| {
                    matches!(e.source, StackSource::Spell(x) if x == id) || e.ability_id == Some(id)
                })
                && s.stack[pos].targets.iter().any(|t| *t != Target::Unchosen)
            {
                let mut entry = s.stack[pos].clone();
                // "The new target must be [something]": besides being one
                // the spell or ability can have.
                if let Effect::ChangeTargetOfTarget {
                    new_target: Some(new),
                    ..
                } = effect
                {
                    let new = match &**new {
                        crate::target::TargetFilter::Object(f) => {
                            crate::target::TargetFilter::Object(ctx.capture(s, f))
                        }
                        other => other.clone(),
                    };
                    for spec in &mut entry.target_specs {
                        spec.filter = crate::target::TargetFilter::AllOf(vec![
                            spec.filter.clone(),
                            new.clone(),
                        ]);
                    }
                }
                if !targets::every_target_can_change(s, &entry) {
                    s.log(msg!("log-target-cant-change", card = s.entry_name(&entry)));
                    return Progress::Continue;
                }
                let specs = targets::settled_specs(&entry);
                if let Some(choice) = targets::new_targets(s, pos, specs, true, false) {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice,
                    };
                }
            }
        }
        Effect::ChangeAnyTargetsOfTarget { target } => {
            // Rules 115.7c / 115.8: its targets, for the mode it has; the
            // mode doesn't change.
            if let Some(id) = first_object(ctx, target)
                && let Some(pos) = s.stack.iter().position(|e| {
                    matches!(e.source, StackSource::Spell(x) if x == id) || e.ability_id == Some(id)
                })
                && let specs = targets::settled_specs(&s.stack[pos])
                && let Some(choice) = targets::new_targets(s, pos, specs, false, false)
            {
                return Progress::Pause {
                    // Rule 608.2d: the controller chooses, or the player the
                    // effect names (`ChosenBy`).
                    player: ctx.chooser.unwrap_or(ctx.controller),
                    choice,
                };
            }
        }
        Effect::ExchangeControl { a, b } => {
            // Rules 701.12a-b: all must be there, `a` under one player's
            // control and `b` under another's, or nothing happens.
            let a = object_ids(s, ctx, a);
            let b = object_ids(s, ctx, b);
            // A permanent, or a spell on the stack ("exchange control of
            // this creature and that spell"; rule 110.2b: the permanent a
            // spell becomes is its controller's).
            let there = |id: ObjectId| {
                s.object(id).filter(|o| {
                    o.is_on_battlefield()
                        || s.stack
                            .iter()
                            .any(|e| matches!(e.source, StackSource::Spell(x) if x == id))
                })
            };
            // Rule 701.12b: "if those permanents are exchanged this way" is
            // `Amount::LastCount` 1.
            ctx.last_count = Some(0);
            let holder = |of: &[ObjectId]| {
                let mut held = of.iter().map(|id| there(*id).map(|o| o.controller));
                let first = held.next()??;
                held.all(|c| c == Some(first)).then_some(first)
            };
            if let (Some(ca), Some(cb)) = (holder(&a), holder(&b))
                && ca != cb
            {
                control::exchange(s, &a, &b);
                ctx.last_count = Some(1);
            }
        }
        // Rules 612.5 / 701.12h: each gets the other's rules text as it was.
        Effect::ExchangeTextBoxes { a, b } => {
            let there = |of| {
                object_ids(s, ctx, of)
                    .first()
                    .copied()
                    .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
            };
            // Rule 701.12a: all of the exchange or none of it.
            if let (Some(a), Some(b)) = (there(a), there(b))
                && a != b
                && let (Some(of_a), Some(of_b)) = (
                    crate::layers::rules_text(s, a),
                    crate::layers::rules_text(s, b),
                )
            {
                s.log(msg!(
                    "log-exchanges-text-boxes",
                    first = s.name_arg(a),
                    second = s.name_arg(b)
                ));
                for (id, text) in [(a, of_b), (b, of_a)] {
                    add_continuous_with(s, text, vec![id], Duration::Permanent);
                }
            }
        }
        Effect::ReselectAttacked(what) => {
            // Rule 508.7: for each of them, in turn.
            let creatures = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_attacking()))
                .collect();
            if let Some((_, choice)) = attack_into_combat(s, creatures, None) {
                // The one reselecting chooses, whoever controls them.
                return Progress::Pause {
                    player: ctx.controller,
                    choice,
                };
            }
        }
        // Rule 508.7: with two players, a creature attacking a player has no
        // other to attack, and that player may be chosen again.
        Effect::ReselectAttackedPlayer(_) => {}
        // Rules 608.2d / 122.1.
        Effect::ChooseForCounter {
            filter,
            counter,
            remove,
        } => {
            let candidates = matching(s, ctx, filter);
            if candidates.is_empty() {
                ctx.last_chosen = vec![];
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::ChooseObjects {
                    count: candidates.len(),
                    candidates,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                    add_to_chosen: false,
                    counter: Some(counter.clone()),
                    counter_removed: *remove,
                    chosen_for: crate::state::ChosenFor::Nothing,
                    wanted: ctx.wanted_number(s, filter, ctx.controller, true),
                },
            };
        }
        Effect::Worded { effect, .. } => queue.push_front((**effect).clone()),
        // Rule 701.55d: one player at a time, in APNAP order.
        Effect::VillainousChoice {
            players: who,
            options,
        } => {
            for player in players(s, ctx, *who).into_iter().rev() {
                queue.push_front(Effect::VillainousChoiceOnce {
                    player,
                    options: options.clone(),
                });
            }
        }
        // Rules 701.55c / 614.1a: an additional time for each effect that
        // says so, the whole process each time.
        Effect::VillainousChoiceOnce { player, options } => {
            let p = *player;
            let mut count: u32 = 1;
            crate::engine::replacement::apply_all(
                s,
                &mut count,
                p,
                crate::target::Target::Player(p),
                |s, count| {
                    msg!(
                        "replacement-event-villainous-choice",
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
                        |event, src| matches!(event, ProposedEvent::VillainousChoice { who } if GameState::who_ok(*who, p, src.controller)),
                    )
                },
                |_, count, instead| *count = modified_counter_count(*count, &instead),
            );
            let (that_player, chooser) = (ctx.that_player, ctx.chooser);
            // Rule 701.55a: that player chooses the option; the choices
            // within it are whose the text says, or the controller's.
            let then = |option: &Effect| {
                let within = Effect::Sequence(vec![
                    Effect::BindChooser(Some(ctx.controller)),
                    crate::name::one_pass(option),
                ]);
                match option {
                    Effect::Worded { text, .. } => Effect::Worded {
                        text: text.clone(),
                        effect: Box::new(within),
                    },
                    _ => within,
                }
            };
            let options: Vec<Effect> = options.iter().map(then).collect();
            for _ in 0..count {
                queue.push_front(Effect::BindChooser(chooser));
                queue.push_front(Effect::BindPlayer(that_player));
                queue.push_front(Effect::ChoiceOf(options.clone()));
                queue.push_front(Effect::BindChooser(Some(p)));
                queue.push_front(Effect::BindPlayer(Some(p)));
            }
        }
        Effect::Proliferate => {
            // Rule 614.1a: "if you would proliferate, proliferate twice
            // instead" (each such effect once, 614.5, in the order of 616.1).
            let p = ctx.controller;
            let mut count: u32 = 1;
            crate::engine::replacement::apply_all(
                s,
                &mut count,
                p,
                crate::target::Target::Player(p),
                |s, count| {
                    msg!(
                        "replacement-event-proliferate",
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
                        |event, src| matches!(event, ProposedEvent::Proliferate { who } if GameState::who_ok(*who, p, src.controller)),
                    )
                },
                |_, count, instead| *count = modified_counter_count(*count, &instead),
            );
            for _ in 0..count {
                queue.push_front(Effect::ProliferateOnce);
            }
        }
        Effect::ProliferateOnce => {
            // Rule 701.34a: the choice is among permanents and players that
            // have a counter.
            let objects: Vec<ObjectId> = s
                .permanents()
                .filter(|o| o.counters.values().any(|n| *n > 0))
                .map(|o| o.id)
                .collect();
            let players: Vec<PlayerId> = s
                .players_in_game()
                .filter(|p| s.player(*p).counters.values().any(|n| *n > 0))
                .collect();
            if objects.is_empty() && players.is_empty() {
                // Rule 701.34a: proliferating with nothing to choose is
                // still proliferating ("whenever you proliferate").
                triggers::fire(
                    s,
                    crate::event::GameEvent::Proliferated {
                        player: ctx.controller,
                    },
                );
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.controller,
                choice: EffectChoice::Proliferate { objects, players },
            };
        }
        // Rules 122.6 / 608.2d: one more of a kind already there, chosen
        // as it resolves.
        Effect::AnotherCounterOfChosenKind {
            on,
            or_remove,
            optional,
        } => {
            let id = match object_ids(s, ctx, on).as_slice() {
                [] => return Progress::Continue,
                [id] => *id,
                _ => {
                    queue.push_front(Effect::ForEachObject {
                        what: on.clone(),
                        effect: Box::new(Effect::AnotherCounterOfChosenKind {
                            on: Objects::Affected,
                            or_remove: *or_remove,
                            optional: *optional,
                        }),
                    });
                    return Progress::Continue;
                }
            };
            // Rule 608.2d: with `or_remove`, add or remove one of the kind
            // chosen, as the controller chooses next.
            let then = |kind: crate::object::CounterKind| {
                Effect::ChoiceOf(vec![
                    Effect::RemoveCounters {
                        from: on.clone(),
                        counter: kind.clone(),
                        count: Amount::Fixed(1),
                    },
                    Effect::PutCounters {
                        on: on.clone(),
                        counter: kind,
                        count: Amount::Fixed(1),
                    },
                ])
            };
            let kinds: Vec<crate::object::CounterKind> = s
                .object(id)
                .map(|o| {
                    o.counters
                        .iter()
                        .filter(|(_, n)| **n > 0)
                        .map(|(k, _)| k.clone())
                        .collect()
                })
                .unwrap_or_default();
            match kinds.as_slice() {
                [] => {}
                [kind] if *or_remove && !*optional => queue.push_front(then(kind.clone())),
                [kind] if !*optional => {
                    crate::engine::resolve::put_counters(s, id, kind, 1, ctx.controller);
                }
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::CounterKind {
                            object: id,
                            moving: or_remove.then(|| Box::new(then(kinds[0].clone()))),
                            options: kinds,
                            onto: None,
                            optional: *optional,
                        },
                    };
                }
            }
        }
        // Rule 122.6: one more of each kind already there.
        // Rules 122.6 / 608.2d: "put another counter of that kind on it or
        // remove one from it", chosen for each kind on it now.
        Effect::AnotherCounterOfEachKind {
            target,
            or_remove: true,
        } => {
            let kinds: Vec<crate::object::CounterKind> = ctx
                .object_target(*target)
                .and_then(|id| s.object(id))
                .filter(|o| o.is_on_battlefield())
                .map(|o| {
                    o.counters
                        .iter()
                        .filter(|(_, n)| **n > 0)
                        .map(|(k, _)| k.clone())
                        .collect()
                })
                .unwrap_or_default();
            let on = Objects::Target(*target);
            for kind in kinds.into_iter().rev() {
                queue.push_front(Effect::ChoiceOf(vec![
                    Effect::PutCounters {
                        on: on.clone(),
                        counter: kind.clone(),
                        count: Amount::Fixed(1),
                    },
                    Effect::RemoveCounters {
                        from: on.clone(),
                        counter: kind,
                        count: Amount::Fixed(1),
                    },
                ]));
            }
        }
        Effect::AnotherCounterOfEachKind { target, .. } => {
            if let Some(t) = ctx.target(*target) {
                super::choices::another_counter_of_each_kind(s, t, ctx.controller);
            }
        }
        Effect::GrantPlayerAbilities {
            player,
            abilities,
            about,
        } => {
            // Rule 611.2c: the objects it's about, if it names any.
            let mut its_objects = vec![];
            if let Some(what) = about {
                its_objects = object_ids(s, ctx, what);
                its_objects.retain(|id| s.objects.contains_key(id));
                if its_objects.is_empty() {
                    return Progress::Continue;
                }
            }
            // Rules 115.1 / 608.2h: "target player", "that creature",
            // "where X is ...", "the color of your choice" in them are fixed
            // as this resolves.
            let mut abilities = ctx.capture(s, abilities);
            for a in &mut abilities {
                a.name_source(ctx.source);
            }
            // Rule 113.1b: each player it names has them ("you" in them).
            for p in players(s, ctx, *player) {
                let id = crate::engine::zones::grant_player_abilities(
                    s,
                    p,
                    abilities.clone(),
                    its_objects.clone(),
                );
                // "X" in them is this resolution's (107.3), and so are the
                // targets (115.1).
                if let Some(o) = s.object_mut(id) {
                    o.x = ctx.x;
                    o.kept_targets = ctx.chosen_targets().to_vec();
                }
            }
        }
        Effect::SetX(value) => {
            ctx.x = amount(s, ctx, value).max(0) as u32;
        }
        Effect::SetXOf { of, value } => {
            let value = amount(s, ctx, value).max(0) as u32;
            for id in object_ids(s, ctx, of) {
                change_x(s, id, |_| value);
            }
        }
        // Rule 701.49.
        Effect::Venture | Effect::VentureIntoUndercity => {
            let player = ctx.that_player.unwrap_or(ctx.controller);
            let undercity = *effect == Effect::VentureIntoUndercity;
            if let Some(choice) = crate::mechanics::dungeon::venture(s, player, undercity) {
                return Progress::Pause { player, choice };
            }
        }
        Effect::BecomeMonarch(who) => {
            for player in players(s, ctx, *who) {
                crate::mechanics::monarch::become_(s, player);
            }
        }
        Effect::TakeInitiative(who) => {
            for player in players(s, ctx, *who) {
                crate::mechanics::initiative::take(s, player);
            }
        }
        // Rule 706: roll, then the choice of a result (706.4) or the
        // table's row for each (706.3a).
        Effect::RollDie(die) => {
            // Rule 706.3c: "roll again" rolls as many as now.
            let mut rolling = die.clone();
            if die.count.is_some() {
                let n = crate::mechanics::dice::dice(s, ctx, die);
                rolling.count = Some(Amount::Fixed(n as i32));
            }
            ctx.rolling = Some(rolling.clone());
            let rows = crate::mechanics::dice::roll(s, ctx, &rolling);
            for row in rows.into_iter().rev() {
                queue.push_front(row);
            }
        }
        Effect::KeepResult { that, other, names } => {
            crate::mechanics::dice::keep(ctx, *that, *other, *names);
        }
        // Rule 706.8b.
        Effect::RerollStoredResults => {
            crate::mechanics::dice::reroll_stored(s, ctx);
        }
        // Rule 706.3c.
        Effect::RollAgain => {
            if let Some(die) = ctx.rolling.clone() {
                queue.push_front(Effect::RollDie(die));
            }
        }
        Effect::FlipCoins { count, called } => {
            // Rule 705.2: heads or tails, each equally likely (705.1);
            // 705.3: unless an effect says they come up heads.
            let flipper = ctx.controller;
            let count = amount(s, ctx, count).max(0) as u32;
            let coins = vec![(flipper, None); count as usize];
            let Some(up) = flip_coins(s, ctx, queue, &coins, effect, *called) else {
                return Progress::Continue;
            };
            let heads = up.iter().filter(|up| **up).count() as i32;
            ctx.last_count = Some(heads);
            if count == 0 {
                return Progress::Continue;
            }
            if *called {
                s.log(msg!(
                    "log-wins-flips",
                    player = s.player_arg(flipper),
                    count = count,
                    won = heads
                ));
                // Each flip is won or lost ("whenever you win a coin flip").
                for won in up {
                    triggers::fire(
                        s,
                        crate::event::GameEvent::CoinsFlipped {
                            player: flipper,
                            count: 1,
                            won: Some(won),
                        },
                    );
                }
            } else {
                s.log(msg!("log-coins-flipped", count = count, heads = heads));
                triggers::fire(
                    s,
                    crate::event::GameEvent::CoinsFlipped {
                        player: flipper,
                        count,
                        won: None,
                    },
                );
            }
        }
        // Rule 705.2: flip after flip, each called (heads, 705.1) and won or
        // lost, until one is lost; `LastCount` the flips won.
        Effect::FlipCoinsUntilLost { player, at_most } => {
            let Some(p) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            // The flips won before this one, when each waits for its player
            // to say which of two coins counts.
            let mut won = std::mem::take(&mut ctx.flips_won) as i32;
            let at_most = at_most.as_ref().map(|n| amount(s, ctx, n));
            while at_most.is_none_or(|n| won < n) {
                // Rule 705.3: an effect may say the flip is won.
                let fixed = coins_come_up_heads(s, p);
                let Some(up) = flip_coins(s, ctx, queue, &[(p, None)], effect, true) else {
                    ctx.flips_won = won as u32;
                    return Progress::Continue;
                };
                let win = up[0];
                triggers::fire(
                    s,
                    crate::event::GameEvent::CoinsFlipped {
                        player: p,
                        count: 1,
                        won: Some(win),
                    },
                );
                s.log(if win {
                    msg!("log-wins-flip", player = s.player_arg(p))
                } else {
                    msg!("log-loses-flip", player = s.player_arg(p))
                });
                if !win {
                    break;
                }
                won += 1;
                // Rule 104.4b: every flip will be won, so the mandatory
                // flipping repeats with no way to stop: the game is a draw.
                if at_most.is_none() && fixed && coins_come_up_heads(s, p) {
                    crate::engine::sba::draw_game(s);
                    return Progress::Continue;
                }
            }
            ctx.last_count = Some(won);
        }
        // Rule 705.2: one coin per object, heads or tails only; the tails
        // ones are "each [object] whose coin comes up tails" (608.2c).
        Effect::FlipCoinForEach(what) => {
            let ids = object_ids(s, ctx, what);
            let coins: Vec<_> = ids.iter().map(|id| (ctx.controller, Some(*id))).collect();
            let Some(up) = flip_coins(s, ctx, queue, &coins, effect, false) else {
                return Progress::Continue;
            };
            let tails: Vec<ObjectId> = ids
                .iter()
                .zip(up)
                .filter(|(_, up)| !up)
                .map(|(id, _)| *id)
                .collect();
            let count = ids.len() as u32;
            if count > 0 {
                s.log(msg!(
                    "log-coins-flipped",
                    count = count,
                    heads = count - tails.len() as u32
                ));
                triggers::fire(
                    s,
                    crate::event::GameEvent::CoinsFlipped {
                        player: ctx.controller,
                        count,
                        won: None,
                    },
                );
            }
            ctx.last_count = Some(tails.len() as i32);
            ctx.tracked = tails;
        }
        // Rule 705.2: a coin each, heads or tails only; "each player whose
        // coin comes up tails" for what follows (608.2c).
        Effect::EachFlipsCoin { players: who } => {
            let mut flipping: Vec<PlayerId> = vec![];
            for p in who.iter().flat_map(|w| players(s, ctx, *w)) {
                if !flipping.contains(&p) {
                    flipping.push(p);
                }
            }
            let coins: Vec<_> = flipping.iter().map(|p| (*p, None)).collect();
            let Some(up) = flip_coins(s, ctx, queue, &coins, effect, false) else {
                return Progress::Continue;
            };
            ctx.coin_tails.clear();
            for (p, heads) in flipping.into_iter().zip(up) {
                if !heads {
                    ctx.coin_tails.push(p);
                }
                s.log(if heads {
                    msg!("log-flips-heads", player = s.player_arg(p))
                } else {
                    msg!("log-flips-tails", player = s.player_arg(p))
                });
                triggers::fire(
                    s,
                    crate::event::GameEvent::CoinsFlipped {
                        player: p,
                        count: 1,
                        won: None,
                    },
                );
            }
            ctx.last_count = Some(ctx.coin_tails.len() as i32);
        }
        // Rule 705.2: the flipper calls (heads, which doesn't change the
        // odds, 705.1) and wins if the coin comes up that way.
        Effect::FlipCoin { player, won, lost } => {
            let Some(p) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            let Some(up) = flip_coins(s, ctx, queue, &[(p, None)], effect, true) else {
                return Progress::Continue;
            };
            let win = up[0];
            triggers::fire(
                s,
                crate::event::GameEvent::CoinsFlipped {
                    player: p,
                    count: 1,
                    won: Some(win),
                },
            );
            s.log(if win {
                msg!("log-wins-flip", player = s.player_arg(p))
            } else {
                msg!("log-loses-flip", player = s.player_arg(p))
            });
            ctx.last_count = Some(win as i32);
            let then = if win { won } else { lost };
            if let Some(e) = then {
                queue.push_front((**e).clone());
            }
        }
        Effect::KeepCoin { up, .. } => ctx.settled_coins.push(*up),
        Effect::SkipTurns { player, count } => {
            let n = amount(s, ctx, count).max(0) as u32;
            // Rule 614.10a: each skips one occurrence.
            for p in players(s, ctx, *player) {
                s.player_mut(p).turns_to_skip += n;
            }
        }
        Effect::SkipNextStep { player, step } => {
            // Rule 614.10a: each effect skips one occurrence.
            for p in players(s, ctx, *player) {
                s.player_mut(p).skip_next.push(*step);
            }
        }
        // Rule 725.2g: outside a combat phase nothing happens.
        Effect::EndTheCombatPhase if !crate::lookups::step_now(s, |step| step.in_combat()) => {}
        Effect::EndTheTurn | Effect::EndTheCombatPhase => {
            // Rules 725.1b / 725.2b: everything on the stack, including this
            // spell, is exiled, and the rest of its effects don't happen.
            if matches!(effect, Effect::EndTheTurn) {
                s.turn.end_turn_requested = true;
            } else {
                s.turn.end_combat_requested = true;
            }
            queue.clear();
            // Rules 725.1a / 725.2a: what has triggered but isn't on the
            // stack yet ceases to exist; what triggers from here on doesn't.
            s.pending_triggers.clear();
            if s.object(ctx.source).is_some_and(|o| o.zone == Zone::Stack) {
                zones::move_object(s, ctx.source, Zone::Exile);
            }
        }
        // Rule 611.2a: the effect lasts as long as it says, here until the
        // controller's next turn begins.
        Effect::UntilYourNextTurn(inner) => {
            let duration = Duration::UntilYourNextTurn(ctx.controller);
            with_duration(s, inner, ctx, duration);
        }
        Effect::UntilNextTurnOf {
            player,
            effect: inner,
        } => {
            if let Some(player) = players(s, ctx, *player).first() {
                with_duration(s, inner, ctx, Duration::UntilYourNextTurn(*player));
            }
        }
        // Rule 611.2a: until the end of the controller's next turn.
        Effect::UntilEndOfYourNextTurn(inner) => {
            let duration = Duration::UntilEndOfYourNextTurn {
                player: ctx.controller,
                turn: s.turn.number,
            };
            with_duration(s, inner, ctx, duration);
        }
        Effect::ForAsLongAs {
            condition,
            effect: inner,
        } => {
            let Some(duration) = for_as_long_as(s, ctx, condition) else {
                return Progress::Continue;
            };
            // Rule 611.2b: a duration that never starts does nothing.
            if !zones::duration_holds(s, &duration) {
                return Progress::Continue;
            }
            with_duration(s, inner, ctx, duration);
        }
        Effect::UntilCast {
            card,
            effect: inner,
        } => {
            let card = object_ids(s, ctx, card).first().copied();
            let before = s.next_timestamp;
            let mut inner_queue: VecDeque<Effect> = VecDeque::from([(**inner).clone()]);
            while let Some(e) = inner_queue.pop_front() {
                if !matches!(step(s, &e, ctx, &mut inner_queue), Progress::Continue) {
                    break;
                }
            }
            // Rule 611.2a: they last as long as stated.
            if let Some(card) = card {
                for e in effects_since(s, before) {
                    if e.duration == Duration::UntilEndOfTurn {
                        e.duration = Duration::UntilCast(card);
                    }
                }
            }
        }
        Effect::UntilEndOfCombat(inner) => {
            let before = s.next_timestamp;
            let pools: Vec<usize> = s.players.iter().map(|p| p.mana_pool.units.len()).collect();
            let mut inner_queue: VecDeque<Effect> = VecDeque::from([(**inner).clone()]);
            while let Some(e) = inner_queue.pop_front() {
                if !matches!(step(s, &e, ctx, &mut inner_queue), Progress::Continue) {
                    break;
                }
            }
            for e in effects_since(s, before) {
                if e.duration == Duration::UntilEndOfTurn {
                    e.duration = Duration::UntilEndOfCombat;
                }
            }
            // "Until end of combat, you don't lose this mana" (rules 106.4,
            // 702.189a): mana kept until end of turn is kept until end of
            // combat instead.
            for (p, from) in s.players.iter_mut().zip(pools) {
                for u in p.mana_pool.units.iter_mut().skip(from) {
                    if u.persistent {
                        u.until_end_of_combat = true;
                    }
                }
            }
        }
        Effect::AdditionalStep(crate::effect::AdditionalStep { step, player }) => {
            // Rule 500.10a: a player gets a step only on their own turn.
            // It comes after this one, whichever it is.
            crate::lookups::step_now(s, |step| step);
            if players(s, ctx, *player).contains(&s.turn.active_player) {
                s.turn.extra_steps.push(*step);
                s.log(msg!(
                    "log-additional-step",
                    step = crate::engine::log::step(*step)
                ));
            }
        }
        Effect::AdditionalStepsAfterPhase { step, count } => {
            // Rule 500.10a: "you get" steps only on your own turn.
            let n = amount(s, ctx, count).max(0);
            let then = crate::lookups::step_now(s, |step| step.after_phase());
            if s.turn.active_player == ctx.controller
                && n > 0
                && let Some(then) = then
            {
                // Rule 500.10: each step's phase comes directly after this
                // phase (500.8: the most recently created first), then the
                // turn goes on as it would have.
                if s.turn.phases_after.is_empty() {
                    s.turn.phases_after.push(then);
                }
                for _ in 0..n {
                    s.turn.phases_after.push(*step);
                }
                s.log(msg!(
                    "log-additional-steps",
                    count = n,
                    step = crate::engine::log::step(*step)
                ));
            }
        }
        Effect::RemoveFromCombat(what) => {
            // Rule 506.4: removed from combat.
            for id in object_ids(s, ctx, what) {
                if s.object(id).is_some_and(|o| o.in_combat()) {
                    crate::engine::combat::remove_from_combat(s, id);
                    s.log(msg!("log-removed-from-combat", card = s.name_arg(id)));
                }
            }
        }
        // Rules 506.4 / 509.1h.
        Effect::RemoveFromCombatAndUnblock(what) => {
            for id in object_ids(s, ctx, what) {
                let Some(blocking) = s
                    .object(id)
                    .filter(|o| o.in_combat())
                    .map(|o| o.blocking.clone())
                else {
                    continue;
                };
                crate::engine::combat::remove_from_combat(s, id);
                s.log(msg!("log-removed-from-combat", card = s.name_arg(id)));
                let events = s
                    .history
                    .window(crate::event::Window::ThisCombat, ctx.controller)
                    .into_owned();
                for attacker in blocking {
                    let blocked_by_another = events.iter().any(|e| {
                        matches!(e, crate::event::GameEvent::Blocks { blocks, .. }
                            if blocks.iter().any(|(b, a)| *a == attacker && *b != id))
                    }) || s
                        .permanents()
                        .any(|o| o.id != id && o.blocking.contains(&attacker));
                    if !blocked_by_another
                        && let Some(o) = s.object_mut(attacker)
                        && o.is_attacking()
                    {
                        o.blocked = false;
                        s.log(msg!("log-becomes-unblocked", card = s.name_arg(attacker)));
                    }
                }
            }
        }
        // Rules 509.1h / 509.3a-d.
        Effect::BlockCreature { blocker, attacker } => {
            let attacker = object_ids(s, ctx, attacker)
                .first()
                .copied()
                .filter(|a| s.object(*a).is_some_and(|o| o.is_attacking()));
            let blockers = match attacker {
                Some(_) => object_ids(s, ctx, blocker),
                None => vec![],
            };
            let attacker = attacker.unwrap_or(ObjectId(u32::MAX));
            let mut blocks = vec![];
            for b in blockers {
                if s.object(b)
                    .is_some_and(|o| o.is_on_battlefield() && !o.blocking.contains(&attacker))
                    && s.is_creature(b)
                {
                    if let Some(o) = s.object_mut(b) {
                        o.blocking.push(attacker);
                    }
                    blocks.push((b, attacker));
                    s.log(msg!(
                        "log-effect-blocks",
                        blocker = s.name_arg(b),
                        attacker = s.name_arg(attacker)
                    ));
                }
            }
            if !blocks.is_empty() {
                let o = s.object_mut(attacker).expect("attacking");
                let mut newly_blocked = if o.blocked { vec![] } else { vec![attacker] };
                o.blocked = true;
                // Rule 702.22h.
                crate::mechanics::banding::spread_blocks(s, &mut blocks, &mut newly_blocked);
                crate::engine::combat::fire_blocks(s, blocks, true, newly_blocked);
            }
        }
        Effect::SkipNextCombatPhase(skip) => {
            // Rule 614.10a: each effect skips one occurrence.
            for p in players(s, ctx, skip.player) {
                let player = s.player_mut(p);
                if skip.this_turn {
                    player.combat_phases_to_skip_this_turn += 1;
                } else {
                    player.combat_phases_to_skip += 1;
                }
            }
        }
        Effect::BecomeBlocked(what) => {
            // Rule 509.1h: an effect makes an attacker blocked.
            let mut newly_blocked = vec![];
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_attacking()
                    && !o.blocked
                {
                    o.blocked = true;
                    newly_blocked.push(id);
                }
            }
            if !newly_blocked.is_empty() {
                // Rule 702.22i.
                crate::mechanics::banding::spread_blocks(s, &mut vec![], &mut newly_blocked);
                crate::engine::combat::fire_blocks(s, vec![], false, newly_blocked);
            }
        }
        // Rules 702.49c / 508.4 / 508.4a.
        Effect::PutIntoCombatAttackingAs { what, like } => {
            s.entering_attacking = None;
            let target = objects_as_known(s, ctx, like)
                .first()
                .and_then(|id| s.last_known_object(*id))
                .and_then(|o| o.attacking);
            if let Some(target) = target {
                for id in object_ids(s, ctx, what) {
                    if can_enter_combat_attacking(s, id)
                        && zones::attack_target_still_there(s, id, target)
                    {
                        set_attacking(s, id, target);
                    }
                }
            }
        }
        Effect::PutIntoCombatAttackingPlayer { what, player } => {
            s.entering_attacking = None;
            // Rule 508.4b: the player must still be in the game (and an
            // opponent of the creature's controller).
            if let Some(p) = players(s, ctx, *player).first().copied()
                && s.player(p).in_game()
            {
                for id in object_ids(s, ctx, what) {
                    if can_enter_combat_attacking(s, id)
                        && s.object(id).is_some_and(|o| o.controller != p)
                    {
                        set_attacking(s, id, crate::object::AttackTarget::Player(p));
                    }
                }
            }
        }
        // Rule 508.7.
        Effect::NowAttackingPlayer { what, player } => {
            if let Some(p) = players(s, ctx, *player).first().copied()
                && s.player(p).in_game()
            {
                for id in object_ids(s, ctx, what) {
                    if s.object(id)
                        .is_some_and(|o| o.is_attacking() && o.controller != p)
                    {
                        set_attacking(s, id, crate::object::AttackTarget::Player(p));
                    }
                }
            }
        }
        // Rule 508.4: the effect says what it can be attacking.
        Effect::PutIntoCombatAttackingSameAsOneOf { what, attackers } => {
            use crate::object::AttackTarget;
            let Some(creature) = object_ids(s, ctx, what)
                .first()
                .copied()
                .filter(|id| can_enter_combat_attacking(s, *id))
            else {
                return Progress::Continue;
            };
            let mut options: Vec<AttackTarget> = vec![];
            for id in object_ids(s, ctx, attackers) {
                if let Some(target) = s.object(id).and_then(|o| o.attacking)
                    && matches!(
                        target,
                        AttackTarget::Player(_) | AttackTarget::Planeswalker(_)
                    )
                    && !options.contains(&target)
                    && zones::attack_target_still_there(s, creature, target)
                {
                    options.push(target);
                }
            }
            match options.len() {
                0 => {}
                1 => set_attacking(s, creature, options[0]),
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::AttackTarget {
                            creatures: vec![creature],
                            options,
                            of: None,
                        },
                    };
                }
            }
        }
        // Rules 614.1c / 614.12: kept on the card until it enters, then
        // judged on the permanent (`zones::apply_enters_replacements`).
        Effect::EntersWithCounters {
            what,
            filter,
            counter,
            count,
        } => {
            let n = amount(s, ctx, count).max(0) as u32;
            let filter = ctx.capture(s, filter);
            for id in object_ids(s, ctx, what) {
                if n > 0
                    && let Some(o) = s.object_mut(id)
                {
                    o.put_onto_battlefield_with_if
                        .push((filter.clone(), counter.clone(), n));
                }
            }
        }
        // Rules 208.2b / 707.2.
        Effect::EntersWithPowerToughness { power, toughness } => {
            let (p, t) = (amount(s, ctx, power), amount(s, ctx, toughness));
            if let Some(o) = s.object_mut(ctx.source) {
                // Rule 400.7: anywhere else it's the printed card again.
                o.original_card.get_or_insert_with(|| o.card.clone());
                let card = std::sync::Arc::make_mut(&mut o.card);
                card.power = Some(p);
                card.toughness = Some(t);
            }
        }
        Effect::EntersWithCountersOf { what, of } => {
            let had: Vec<(crate::object::CounterKind, u32)> = objects_as_known(s, ctx, of)
                .first()
                .and_then(|id| {
                    s.object(*id)
                        .filter(|o| o.is_on_battlefield())
                        .or_else(|| s.last_known.get(id).map(|o| &**o))
                })
                .map(|o| o.counters.iter().map(|(k, n)| (k.clone(), *n)).collect())
                .unwrap_or_default();
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id) {
                    o.put_onto_battlefield_with_if.extend(
                        had.iter()
                            .map(|(k, n)| (ObjectFilter::permanent(), k.clone(), *n)),
                    );
                }
            }
        }
        // Rules 608.2d / 607.2d: with two players there's one opponent to
        // choose, so nobody is asked.
        Effect::ChooseOpponent { secretly } => {
            let by = ctx.controller;
            let chosen = s.players_in_game().find(|p| *p != by);
            if let (Some(chosen), Some(o)) = (chosen, super::source_to_note_on(s, ctx.source)) {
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
        // Rule 731.3c: each card of a melded or merged permanent.
        Effect::EntersWith { what, changes } => {
            for id in cards_to_move(s, ctx, what) {
                s.entering_with.push((id, changes.clone()));
            }
        }
        Effect::LinkLastMoved | Effect::Link(_) => {
            let moved: Vec<ObjectId> = match effect {
                Effect::Link(what) => object_ids(s, ctx, what),
                _ => ctx.last_moved.clone(),
            }
            .into_iter()
            .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
            .collect();
            link_to_source(s, ctx.source, |src| {
                src.linked_objects.extend(moved.iter().copied());
            });
        }
        Effect::GainActivatedAbilities {
            what,
            from,
            any_color_from,
        } => {
            let from = object_ids(s, ctx, from).first().copied();
            let Some(chars) = from.and_then(|id| s.characteristics_arc(id)) else {
                return Progress::Continue;
            };
            let gained: Vec<Ability> = chars
                .abilities
                .iter()
                .filter_map(|a| {
                    let form = crate::mechanics::as_activated(a, &chars)?;
                    Some(match any_color_from {
                        None => a.clone(),
                        // Rule 609.4b: how these ones may be paid for.
                        Some(color) => Ability::Activated(crate::ability::ActivatedAbility {
                            any_color_from: Some(*color),
                            ..form
                        }),
                    })
                })
                .collect();
            for id in object_ids(s, ctx, what) {
                for a in &gained {
                    grant_until_end_of_turn(s, id, a.clone());
                }
            }
        }
        // Rules 701.19a / 614.8.
        Effect::RegenerateThen { what, then } => {
            let affected = object_ids(s, ctx, what);
            add_continuous(
                s,
                ContinuousEffectKind::RegenerationShieldThen(crate::state::RegenerationThen {
                    controller: ctx.controller,
                    source: ctx.source,
                    targets: ctx.targets[..ctx.targets.len() - ctx.ride_along].to_vec(),
                    then: then.clone(),
                }),
                affected,
            );
        }
        Effect::ExchangeBlocks(what) => {
            if let [a, b] = object_ids(s, ctx, what)[..] {
                crate::engine::combat::exchange_blocks(s, a, b);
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
        Effect::Connive { what, count } => {
            let n = amount(s, ctx, count).max(0) as u32;
            // Rule 701.50e: connive 0 is no connive event.
            if n == 0 {
                return Progress::Continue;
            }
            // Rule 701.50b: last known information says who controlled it.
            let mut conniving: Vec<(ObjectId, PlayerId)> = objects_as_known(s, ctx, what)
                .into_iter()
                .filter_map(|id| s.last_known_object(id).map(|o| (id, o.controller)))
                .collect();
            // Rule 701.50c: one at a time, their controllers in APNAP order
            // (each player's own in the order listed).
            let order = s.apnap_order();
            conniving.sort_by_key(|(_, p)| order.iter().position(|q| q == p));
            for (object, player) in conniving.into_iter().rev() {
                queue.push_front(Effect::ConniveOne {
                    object,
                    player,
                    count: n,
                });
            }
        }
        Effect::ConniveOne {
            object,
            player,
            count,
        } => {
            // Rule 614.1a: "if [it] would connive, instead [effect], then it
            // connives" (each such effect once, 614.5, in the order of
            // 616.1).
            let steps = crate::mechanics::connive::replacements(s, *object, *player);
            let p = PlayerRef::Specific(*player);
            let n = Amount::Fixed(*count as i32);
            for step in steps.into_iter().rev() {
                let doing = match step {
                    None => vec![
                        Effect::ConniveFinish {
                            object: *object,
                            player: *player,
                        },
                        Effect::Discard {
                            player: p,
                            count: Some(n.clone()),
                        },
                        Effect::DrawCards {
                            player: p,
                            count: n.clone(),
                        },
                    ],
                    Some((effect, controller, source)) => vec![Effect::InContext {
                        ctx: Box::new(crate::state::ResolutionContext::new(controller, source)),
                        effect: Box::new(effect),
                    }],
                };
                for e in doing {
                    queue.push_front(e);
                }
            }
        }
        Effect::ConniveFinish { object, player } => {
            // Rules 701.50a / 701.50d: a +1/+1 counter for each nonland card
            // discarded this way, on the conniving permanent if it's still
            // there (a new object after leaving, 400.7).
            let nonland = ctx
                .last_moved
                .iter()
                .filter(|id| {
                    s.characteristics_arc(**id)
                        .is_some_and(|c| !c.has_type(crate::card::CardType::Land))
                })
                .count() as u32;
            if nonland > 0 && s.object(*object).is_some_and(|o| o.is_on_battlefield()) {
                put_counters(s, *object, &CounterKind::PlusOnePlusOne, nonland, *player);
            }
            // Rule 701.50f: it connived, even if some of it was impossible.
            triggers::fire(
                s,
                crate::event::GameEvent::Connived {
                    object: *object,
                    player: *player,
                },
            );
        }
        Effect::Explore { what } => {
            // Rule 701.44c: last known information says who controlled it.
            let exploring: Vec<(ObjectId, PlayerId)> = objects_as_known(s, ctx, what)
                .into_iter()
                .filter_map(|id| s.last_known_object(id).map(|o| (id, o.controller)))
                .collect();
            queue.push_front(Effect::ExploreEach(exploring));
        }
        Effect::ExploreEach(left) => {
            // Rule 701.44d: the first player in APNAP order with permanents
            // still to explore chooses one, it explores, and so on.
            let mut left = left.clone();
            let next = s
                .apnap_order()
                .into_iter()
                .find(|p| left.iter().any(|(_, player)| player == p));
            let Some(player) = next else {
                return Progress::Continue;
            };
            let theirs: Vec<ObjectId> = left
                .iter()
                .filter(|(_, p)| *p == player)
                .map(|(id, _)| *id)
                .collect();
            let object = if theirs.len() == 1 {
                theirs[0]
            } else {
                let question = Decision::EffectChoice {
                    player,
                    choice: EffectChoice::ChooseObjects {
                        count: 1,
                        candidates: theirs.clone(),
                        per_type: false,
                        up_to: false,
                        together: vec![],
                        add_to_chosen: false,
                        counter_removed: false,
                        chosen_for: crate::state::ChosenFor::Nothing,
                        counter: None,
                        wanted: None,
                    },
                };
                let chosen = ask(s, question, Shown::Now, |_, answer| match answer {
                    crate::action::GameAction::ChooseObjects { objects, .. } => {
                        match objects.as_slice() {
                            [one] if theirs.contains(one) => Ok(*one),
                            _ => Err(crate::error::InvalidAction::InvalidChoice {
                                reason: msg!("errors-choose-one-candidate"),
                            }),
                        }
                    }
                    _ => Err(crate::error::InvalidAction::NoDecisionPending),
                });
                chosen.unwrap_or(theirs[0])
            };
            left.retain(|(id, _)| *id != object);
            if !left.is_empty() {
                queue.push_front(Effect::ExploreEach(left));
            }
            queue.push_front(Effect::ExploreOne { object, player });
        }
        Effect::ExploreOne { object, player } => {
            // Rule 614.1a: "if [it] would explore, instead [effect], then it
            // explores" / "instead it explores, then it explores again" (each such effect once, 614.5, in the order of
            // 616.1), followed in the replacement's own context so it may
            // ask for choices (a scry).
            let steps = crate::mechanics::explore::replacements(s, *object, *player);
            for step in steps.into_iter().rev() {
                queue.push_front(match step {
                    None => Effect::ExploreReveal {
                        object: *object,
                        player: *player,
                    },
                    Some((effect, controller, source)) => Effect::InContext {
                        ctx: Box::new(crate::state::ResolutionContext::new(controller, source)),
                        effect: Box::new(effect),
                    },
                });
            }
        }
        Effect::ExploreReveal { object, player } => {
            // Rule 701.44a: its controller reveals the top card of their
            // library.
            let Some(top) = s.player(*player).library.first().copied() else {
                // Rule 701.44a: no land card was revealed (an empty
                // library), so the "otherwise" applies: the +1/+1 counter.
                if s.object(*object).is_some_and(|o| o.is_on_battlefield()) {
                    put_counters(s, *object, &CounterKind::PlusOnePlusOne, 1, *player);
                }
                queue.push_front(Effect::ExploreFinish {
                    object: *object,
                    player: *player,
                    revealed: None,
                    land: false,
                });
                return Progress::Continue;
            };
            s.log(msg!(
                "log-explores",
                card = s.name_arg(*object),
                revealed = s.name_arg(top)
            ));
            crate::visibility::show(s, &[top], None, RevealEnds::Effect);
            let land = s
                .characteristics_arc(top)
                .is_some_and(|c| c.has_type(crate::card::CardType::Land));
            queue.push_front(Effect::ExploreFinish {
                object: *object,
                player: *player,
                revealed: Some(top),
                land,
            });
            if land {
                // A land card goes to that player's hand.
                zones::move_object(s, top, Zone::Hand(*player));
            } else {
                // Otherwise a +1/+1 counter on the exploring permanent, if
                // it's still on the battlefield (400.7), and the player may
                // put the revealed card into their graveyard.
                if s.object(*object).is_some_and(|o| o.is_on_battlefield()) {
                    put_counters(s, *object, &CounterKind::PlusOnePlusOne, 1, *player);
                }
                let p = PlayerRef::Specific(*player);
                queue.push_front(Effect::ChooseCards {
                    chooser: p,
                    from: crate::effect::CardSource::TopOfLibraryOf { of: p, count: 1 },
                    filter: ObjectFilter::card_in_library()
                        .with(crate::target::Predicate::ObjectIn(vec![top])),
                    min: 0,
                    max: 1,
                    destination: crate::effect::CardDestination::Graveyard,
                    rest: crate::effect::RestDestination::Stay,
                    together: vec![],
                });
            }
        }
        Effect::ExploreFinish {
            object,
            player,
            revealed,
            land,
        } => {
            // Rule 701.44b: it explored, even if some or all of it was
            // impossible.
            triggers::fire(
                s,
                crate::event::GameEvent::Explored {
                    object: *object,
                    player: *player,
                    revealed: *revealed,
                    land: *land,
                },
            );
        }
        Effect::Clash => {
            // Rule 701.30b: you and an opponent (the opponent, in a
            // two-player game) each clash, in APNAP order (701.30c).
            let Some(opponent) = s.opponents(ctx.controller).first().copied() else {
                return Progress::Continue;
            };
            let players: Vec<PlayerId> = s
                .apnap_order()
                .into_iter()
                .filter(|p| *p == ctx.controller || *p == opponent)
                .collect();
            // Rule 701.30c: each reveals the top card of their library at
            // the same time (a player with an empty library reveals
            // nothing).
            let revealed: Vec<(PlayerId, ObjectId)> = players
                .iter()
                .filter_map(|p| s.player(*p).library.first().map(|c| (*p, *c)))
                .collect();
            let ids: Vec<ObjectId> = revealed.iter().map(|(_, c)| *c).collect();
            if !ids.is_empty() {
                crate::visibility::show(s, &ids, None, RevealEnds::Effect);
            }
            let values: Vec<(PlayerId, u32)> = revealed
                .iter()
                .map(|(p, c)| {
                    let mv = s.characteristics_arc(*c).map_or(0, |ch| ch.mana_value());
                    s.log(msg!(
                        "log-clash-reveals",
                        player = s.player_arg(*p),
                        card = s.name_arg(*c),
                        mana_value = mv as i64
                    ));
                    (*p, mv)
                })
                .collect();
            // Rule 701.30d: a player wins with a card whose mana value is
            // greater than every other card revealed in the clash.
            let winner = values
                .iter()
                .find(|(p, mv)| values.iter().all(|(q, other)| q == p || other < mv))
                .map(|(p, _)| *p);
            queue.push_front(Effect::ClashFinish {
                players: players.clone(),
                winner,
            });
            // Rule 701.30c: then, in APNAP order, each decides where to put
            // their card.
            for (player, card) in revealed.into_iter().rev() {
                queue.push_front(Effect::ClashPlace { player, card });
            }
        }
        Effect::ExileHaunting { what, haunted } => {
            // Rule 702.55b: the card haunts the object the ability
            // targeted.
            let Some(haunted) = object_ids(s, ctx, haunted).first().copied() else {
                return Progress::Continue;
            };
            let mut gone = vec![];
            for id in object_ids(s, ctx, what) {
                s.log(msg!(
                    "log-exiled-haunting",
                    card = s.name_arg(id),
                    creature = s.name_arg(haunted)
                ));
                if let Some(card) = zones::move_object(s, id, Zone::Exile) {
                    if let Some(o) = s.object_mut(card)
                        && o.zone == Zone::Exile
                    {
                        o.haunting = Some(haunted);
                    }
                    gone.push(card);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::Championed(what) => {
            // Rule 702.72c: championed by the source, as the direct result
            // of its champion ability.
            for object in object_ids(s, ctx, what) {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Championed {
                        object,
                        champion: ctx.source,
                        player: ctx.controller,
                    },
                );
            }
        }
        Effect::ClashPlace { player, card } => {
            if s.player(*player).library.first() == Some(card) {
                return Progress::Pause {
                    player: *player,
                    choice: EffectChoice::TopOrBottom {
                        card: *card,
                        from_top: None,
                        clash: true,
                    },
                };
            }
        }
        Effect::ClashFinish { players, winner } => {
            if let Some(w) = winner {
                s.log(msg!("log-clash-won", player = s.player_arg(*w)));
            } else {
                s.log(msg!("log-clash-no-winner"));
            }
            // Rule 701.30d; "whenever you clash" triggers once the clash
            // has ended.
            for p in players {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Clashed {
                        player: *p,
                        won: *winner == Some(*p),
                    },
                );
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
        Effect::NoLongerGoaded(what) => {
            let ids = object_ids(s, ctx, what);
            crate::mechanics::goad::end_goading(s, &ids);
        }
        Effect::Suspect { what, suspected } => {
            // Rules 701.60a-b: only permanents can be suspected; 101.2: one
            // that can't become suspected isn't.
            for id in object_ids(s, ctx, what) {
                if *suspected && s.cant_become_suspected(id) {
                    continue;
                }
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                    && o.suspected != *suspected
                {
                    o.suspected = *suspected;
                    let name = s.name_arg(id);
                    s.log(if *suspected {
                        msg!("log-becomes-suspected", card = name)
                    } else {
                        msg!("log-no-longer-suspected", card = name)
                    });
                }
            }
        }
        Effect::Harness(what) => {
            // Rule 701.64b: only permanents can become harnessed.
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                    && !o.harnessed
                {
                    o.harnessed = true;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-harnessed", card = name));
                }
            }
        }
        Effect::PhaseOut {
            what,
            cant_phase_in,
        } => {
            let ids = object_ids(s, ctx, what);
            let block = match cant_phase_in {
                None => None,
                Some(crate::effect::CantPhaseIn::UntilEndOfYourNextTurn) => {
                    Some(Duration::UntilEndOfYourNextTurn {
                        player: ctx.controller,
                        turn: s.turn.number,
                    })
                }
                // Rule 611.2b: a duration that never starts does nothing.
                Some(crate::effect::CantPhaseIn::ForAsLongAs(condition)) => {
                    for_as_long_as(s, ctx, condition).filter(|d| zones::duration_holds(s, d))
                }
            };
            crate::mechanics::phasing::phase_out(s, &ids, block);
        }
        Effect::PhaseOutUntilSourceLeaves { what, tapped } => {
            let ids = object_ids(s, ctx, what);
            crate::mechanics::phasing::phase_out_until_leaves(s, &ids, ctx.source, *tapped);
        }
        Effect::PhaseInAndOut {
            phase_in,
            phase_out,
        } => {
            let out = object_ids(s, ctx, phase_out);
            let back = crate::mechanics::phasing::phased_out_matching(s, ctx, phase_in);
            crate::mechanics::phasing::phase(s, &back, &out, crate::mechanics::phasing::Hold::None);
        }
        Effect::BecomeRenowned(what) => {
            // Rule 702.112b: only permanents can become renowned.
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                    && !o.renowned
                {
                    o.renowned = true;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-renowned", card = name));
                    triggers::fire(s, crate::event::GameEvent::BecameRenowned { object: id });
                }
            }
        }
        Effect::Monstrosity { what, n } => {
            let n = amount(s, ctx, n).max(0) as u32;
            for id in object_ids(s, ctx, what) {
                // Rule 701.37a: a permanent already monstrous gets nothing.
                if !s
                    .object(id)
                    .is_some_and(|o| o.is_on_battlefield() && !o.monstrous)
                {
                    continue;
                }
                crate::engine::resolve::put_counters(
                    s,
                    id,
                    &crate::object::CounterKind::PlusOnePlusOne,
                    n,
                    ctx.controller,
                );
                // Rule 701.37b: it becomes monstrous, even if the counters
                // weren't all put on it.
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                {
                    o.monstrous = true;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-monstrous", card = name));
                    triggers::fire(
                        s,
                        crate::event::GameEvent::BecameMonstrous { object: id, n },
                    );
                }
            }
        }
        Effect::BecomeSolved(what) => {
            // Rule 720.3b: only permanents become solved; one stays solved
            // until it leaves the battlefield.
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                    && !o.solved
                {
                    o.solved = true;
                    let player = o.controller;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-solved", card = name));
                    triggers::fire(
                        s,
                        crate::event::GameEvent::BecameSolved { object: id, player },
                    );
                }
            }
        }
        Effect::BecomeSaddled(what) => {
            // Rule 702.171b: only permanents become saddled.
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                {
                    o.saddled = true;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-saddled", card = name));
                    triggers::fire(s, crate::event::GameEvent::BecameSaddled { object: id });
                }
            }
        }
        Effect::Bent(bending) => {
            let player = ctx.controller;
            triggers::fire(
                s,
                crate::event::GameEvent::Bent {
                    player,
                    bending: *bending,
                },
            );
        }
        // Rule 701.61a: "whenever you forage".
        Effect::Foraged { player } => {
            for p in players(s, ctx, *player) {
                crate::mechanics::forage::foraged(s, p);
            }
        }
        // Rule 701.16a: "whenever you investigate".
        Effect::Investigated { player } => {
            for p in players(s, ctx, *player) {
                triggers::fire(s, crate::event::GameEvent::Investigated { player: p });
            }
        }
        // Rule 702.174c: "whenever you give a gift".
        Effect::GaveGift => {
            let player = ctx.controller;
            s.log(msg!("log-gives-gift", player = s.player_arg(player)));
            triggers::fire(s, crate::event::GameEvent::GaveGift { player });
        }
        Effect::DoneOnceThisTurn => {
            if let Some(this) = ctx.this_ability()
                && let Some(o) = super::source_to_note_on(s, ctx.source)
            {
                o.done_once_this_turn.push(this);
            }
        }
        // Rules 500.8 / 508.1c.
        Effect::AdditionalCombatPhase { only } => {
            let only = only.as_ref().map(|attackers| ctx.capture(s, attackers));
            add_combat_phase(s, only);
        }
        // Rule 500.8.
        Effect::AdditionalBeginningPhase => {
            add_phase(s, crate::turn::Step::Untap);
        }
        // Rule 500.8: the phases come directly after this main phase (or a
        // given one of this turn), the most recently created first; then
        // the turn goes on as it would have after that main phase.
        Effect::AdditionalCombatAndMainPhase { after_main_phase } => {
            crate::lookups::step_now(s, |step| step.is_main());
            let now = main_phase_number(s);
            let after = after_main_phase.unwrap_or(now);
            if s.turn.step.is_main() && now == after {
                let id = s.next_timestamp;
                s.next_timestamp += 1;
                add_combat_and_main_phase(s, id);
            } else if now < after {
                let id = s.next_timestamp;
                s.next_timestamp += 1;
                s.turn.phases_after_main_phase.push((after, id));
            }
        }
        Effect::ExtraTurn { player, rules } => {
            // Rule 500.7: added directly after this turn, one at a time;
            // the most recently created is taken first.
            for p in players(s, ctx, *player) {
                let id = s.next_timestamp;
                s.next_timestamp += 1;
                s.turn.extra_turns.push(crate::turn::ExtraTurn {
                    player: p,
                    rules: rules.clone(),
                    id,
                });
                s.log(msg!("log-extra-turn", player = s.player_arg(p)));
            }
        }
        // Rule 500.7: added as that player's next turn begins (`start_turn`).
        Effect::ExtraTurnAfterNextTurn(player) => {
            for p in players(s, ctx, *player) {
                let id = s.next_timestamp;
                s.next_timestamp += 1;
                s.turn
                    .extra_turns_after_next
                    .push(crate::turn::ExtraTurnAfterNext {
                        after: p,
                        turn: crate::turn::ExtraTurn {
                            player: p,
                            rules: vec![],
                            id,
                        },
                    });
                s.log(msg!("log-extra-turn-after-next", player = s.player_arg(p)));
            }
        }
        // Rules 702.179a-c: a player's speed changes.
        Effect::ChangeSpeed { player, by, floor } => {
            for p in players(s, ctx, *player) {
                crate::mechanics::speed::change(s, p, *by, *floor);
            }
        }
        // Rules 701.54a, 701.54c-d.
        Effect::RingTempts {
            player,
            chosen: false,
        } => {
            let Some(p) = per_player(s, ctx, *player, queue, |p| Effect::RingTempts {
                player: PlayerRef::Specific(p),
                chosen: false,
            }) else {
                return Progress::Continue;
            };
            crate::mechanics::ring::gains_ability(s, p);
            queue.push_front(Effect::RingTempts {
                player: PlayerRef::Specific(p),
                chosen: true,
            });
            let candidates: Vec<ObjectId> = s
                .permanents_controlled_by(p)
                .into_iter()
                .filter(|id| s.is_creature(*id))
                .collect();
            // One creature, or none, leaves nothing to choose.
            if candidates.len() <= 1 {
                ctx.last_chosen = candidates;
                return Progress::Continue;
            }
            return Progress::Pause {
                player: p,
                choice: EffectChoice::ChooseObjects {
                    count: 1,
                    candidates,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                    add_to_chosen: false,
                    counter: None,
                    counter_removed: false,
                    chosen_for: crate::state::ChosenFor::RingBearer,
                    wanted: None,
                },
            };
        }
        Effect::RingTempts {
            player,
            chosen: true,
        } => {
            let bearer = ctx.last_chosen.first().copied();
            for p in players(s, ctx, *player) {
                crate::mechanics::ring::tempted(s, p, bearer);
            }
        }
        // Rule 729.1: rad counters.
        Effect::Radiation => crate::mechanics::rad_counters::radiate(s, ctx.controller),
        // Rules 122.1 / 122.6: counters put on players (poison, 122.1f;
        // energy, 107.14).
        Effect::PlayerCounters {
            player,
            counter,
            count,
        } => {
            for p in players(s, ctx, *player) {
                // Rule 608.2h: the number as it resolves, for each player
                // ("that player" bound to them).
                let mut bound = ctx.clone();
                bound.that_player = Some(p);
                let count = amount(s, &bound, count).max(0) as u32;
                // Rule 122.6: the player performing the instruction puts them:
                // the effect's controller, or who pays a cost of getting them.
                let by = ctx.performer.unwrap_or(ctx.controller);
                s.give_player_counters(p, counter, count, by);
            }
        }
        // Rules 122.1 / 107.14: counters removed from players (paying
        // energy); a player can't lose more than they have.
        Effect::RemovePlayerCounters {
            player,
            counter,
            count,
        } => {
            let mut removed = 0;
            for p in players(s, ctx, *player) {
                let mut bound = ctx.clone();
                bound.that_player = Some(p);
                let count = amount(s, &bound, count).max(0) as u32;
                removed += remove_counters_from(
                    s,
                    Target::Player(p),
                    counter,
                    count,
                    Some(ctx.controller),
                );
            }
            ctx.last_count = Some(removed as i32);
        }
        // Rule 701.10e: for each kind, the player gets as many as they have.
        Effect::DoublePlayerCounters { player, counter } => {
            for p in players(s, ctx, *player) {
                let existing = s.player(p).counters.clone();
                for (kind, n) in existing {
                    if counter.as_ref().is_none_or(|c| *c == kind) {
                        s.give_player_counters(p, &kind, n, ctx.controller);
                    }
                }
            }
        }
        // Rule 122.1: a player's counters, of every kind, are removed.
        Effect::LoseAllCounters(player) => {
            let mut removed = 0;
            for p in players(s, ctx, *player) {
                for (kind, n) in s.player(p).counters.clone() {
                    removed +=
                        remove_counters_from(s, Target::Player(p), &kind, n, Some(ctx.controller));
                }
            }
            ctx.last_count = Some(removed as i32);
        }
        Effect::LoseGame { player } => {
            // Rule 104.3e: an effect makes a player lose.
            for p in players(s, ctx, *player) {
                crate::engine::sba::lose_game(s, p);
            }
        }
        // Rule 104.2b: an effect makes a player win.
        Effect::WinGame { player } => {
            for p in players(s, ctx, *player) {
                crate::engine::sba::win_game(s, p);
            }
        }
        Effect::DrawGame => crate::engine::sba::draw_game(s),
        // Rules 104.6 / 728.1.
        Effect::RestartGame {
            leaving_in_exile,
            then,
        } => crate::engine::restart::restart(s, ctx, leaving_in_exile, then),
        // Rule 732.1.
        Effect::SetDayNight(to) => crate::mechanics::day_night::become_(s, *to),
        Effect::SetBasePowerToughness {
            what,
            power,
            toughness,
            until_end_of_turn,
        } => {
            // Rule 613.4b: the values are locked in as the effect begins;
            // a value the effect doesn't set is left alone.
            let p = power.as_ref().map(|a| amount(s, ctx, a));
            let t = toughness.as_ref().map(|a| amount(s, ctx, a));
            let changes = match (p, t) {
                (Some(p), Some(t)) => crate::effect::CharacteristicChanges {
                    set_base_pt: Some((p, t)),
                    ..Default::default()
                },
                (p, t) => crate::effect::CharacteristicChanges {
                    set_base_power: p,
                    set_base_toughness: t,
                    ..Default::default()
                },
            };
            continuous_on(
                s,
                ctx,
                what,
                ContinuousEffectKind::Characteristics(changes),
                *until_end_of_turn,
            );
        }
        Effect::TapAnyNumber { filter } => {
            let candidates: Vec<ObjectId> = matching(s, ctx, filter)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| !o.tapped))
                .collect();
            ctx.last_count = Some(0);
            if !candidates.is_empty() {
                return Progress::Pause {
                    player: ctx.controller,
                    choice: EffectChoice::TapAnyNumber {
                        candidates,
                        wanted: ctx.wanted(s, filter, ctx.controller),
                    },
                };
            }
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
        Effect::OneByOne {
            what,
            doing,
            chosen,
        } => {
            let mut left = object_ids(s, ctx, what);
            let among = |left: Vec<ObjectId>| {
                ObjectFilter::in_zone(crate::target::FilterZone::Any)
                    .with(crate::target::Predicate::ObjectIn(left))
            };
            let next = |left: Vec<ObjectId>, chosen: bool| Effect::OneByOne {
                what: Objects::Matching(among(left)),
                doing: doing.clone(),
                chosen,
            };
            if left.len() > 1 && !*chosen {
                queue.push_front(next(left.clone(), true));
                queue.push_front(Effect::choose_objects(
                    PlayerRef::Controller,
                    among(left),
                    1,
                ));
                return Progress::Continue;
            }
            if !*chosen {
                ctx.last_chosen = left.clone();
            }
            let Some(now) = ctx.last_chosen.first().copied() else {
                return Progress::Continue;
            };
            ctx.call(Name::IN_TURN, Outcome::of(vec![now]));
            left.retain(|id| *id != now);
            if !left.is_empty() {
                queue.push_front(next(left, false));
            }
            queue.push_front(crate::name::one_pass(doing));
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
        // Rule 701.9a: each owner discards those in their hand.
        // Rules 101.4 / 701.21a: with the permanents among them sacrificed at
        // the same time (`Effect::SacrificeOrDiscard`).
        Effect::DiscardObjects(what) | Effect::SacrificeOrDiscard(what) => {
            let mut by_owner: Vec<(PlayerId, Vec<ObjectId>)> = vec![];
            let ids = object_ids(s, ctx, what);
            let sacrificed: Vec<(PlayerId, ObjectId)> = ids
                .iter()
                .filter(|_| matches!(effect, Effect::SacrificeOrDiscard(_)))
                .filter_map(|id| s.object(*id))
                .filter(|o| o.is_on_battlefield())
                .map(|o| (o.controller, o.id))
                .collect();
            for id in ids {
                if let Some(owner) = s.object(id).map(|o| o.owner)
                    && s.player(owner).hand.contains(&id)
                {
                    match by_owner.iter_mut().find(|(p, _)| *p == owner) {
                        Some((_, cards)) => cards.push(id),
                        None => by_owner.push((owner, vec![id])),
                    }
                }
            }
            // Rule 101.4: several players' cards are all discarded at once.
            let batch = by_owner.len() > 1 || !sacrificed.is_empty();
            if by_owner.is_empty() && batch {
                by_owner.push((ctx.controller, vec![]));
            }
            ctx.simultaneous = batch.then(|| crate::state::SimultaneousBatch {
                action: crate::state::SimultaneousAction::Discard,
                players_left: by_owner.len() as u32,
                chosen: sacrificed,
                to_library: vec![],
            });
            for (player, cards) in by_owner.into_iter().rev() {
                queue.push_front(Effect::DiscardChosen { player, cards });
            }
        }
        // Rule 723.3a: each that can becomes prepared (723.3c: making the
        // copy of its prepare spell in exile).
        Effect::BecomePrepared(what) => {
            for id in object_ids(s, ctx, what) {
                crate::mechanics::prepare::become_prepared(s, id);
            }
        }
        // Rules 717.2a-b: the source's level becomes N.
        Effect::ClassLevelBecomes(level) => {
            if let Some(obj) = s.object_mut(ctx.source)
                && obj.is_on_battlefield()
            {
                obj.class_level = Some(*level);
                let object = ctx.source;
                s.log(msg!(
                    "log-becomes-level",
                    card = s.name_arg(object),
                    level = *level
                ));
                triggers::fire(
                    s,
                    crate::event::GameEvent::LevelBecame {
                        object,
                        level: *level,
                    },
                );
            }
        }
        // Rule 701.65a: airbending exiles them (701.65b: an airbend event).
        Effect::Airbend(what) => {
            let objects = object_ids(s, ctx, what);
            let exiled = crate::mechanics::airbend::airbend(s, ctx.controller, objects);
            moved(s, ctx, exiled);
        }
        Effect::ExileRememberingSpell(what) => {
            let spells = object_ids(s, ctx, what);
            let exiled = crate::mechanics::remembered_spell::exile(s, spells);
            moved(s, ctx, exiled);
        }
        // Rule 707.10.
        Effect::PutOnStackAsRememberedSpell { card, player } => {
            if let Some(p) = players(s, ctx, *player).first().copied() {
                let spells = object_ids(s, ctx, card)
                    .into_iter()
                    .filter_map(|id| crate::mechanics::remembered_spell::put_on_stack(s, p, id))
                    .collect();
                moved(s, ctx, spells);
            }
        }
        // Rules 702.185a-b.
        Effect::WarpExile(what) => {
            let permanents = object_ids(s, ctx, what);
            let exiled = crate::mechanics::warp::exile(s, permanents);
            moved(s, ctx, exiled);
        }
        // Rule 723.3b.
        Effect::Unprepare(what) => {
            for id in object_ids(s, ctx, what) {
                crate::mechanics::prepare::unprepare(s, id);
            }
        }
        Effect::SetLifeTotal { player, amount: a } => {
            // Rule 119.5: the player gains or loses the difference, so
            // life-gain and life-loss replacements and triggers apply.
            let n = amount(s, ctx, a);
            for p in players(s, ctx, *player) {
                let life = s.player(p).life;
                s.log(msg!(
                    "log-life-total-becomes",
                    player = s.player_arg(p),
                    life = n
                ));
                if n > life {
                    gain_life(s, p, n - life, Some(ctx.source), Some(ctx.controller));
                } else if n < life {
                    lose_life(s, p, life - n, ctx.controller);
                }
            }
        }
    }
    Progress::Continue
}

/// "Can't be countered": from the spell's own text (rule 113.6g: it
/// functions on the stack) or a permanent's static ability about spells
/// like it.
/// Rule 101.2: a permanent's "abilities can't be countered".
fn abilities_cant_be_countered(s: &GameState) -> bool {
    s.cant_happen(|event, _| matches!(event, ProposedEvent::AbilityCountered))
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

/// Rules 506.3a-c: whether a permanent put onto the battlefield attacking
/// (or stated to be attacking) really becomes an attacking creature: it
/// must be a creature, not already in combat, controlled by the attacking
/// player, during combat.
fn can_enter_combat_attacking(s: &GameState, id: ObjectId) -> bool {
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
    in_combat
        && s.is_creature(id)
        // Rule 506.3g: a battle never becomes an attacking creature.
        && !s
            .characteristics_arc(id)
            .is_some_and(|c| c.has_type(crate::card::CardType::Battle))
        && s.object(id)
            .is_some_and(|o| o.controller == s.turn.active_player && !o.in_combat())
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

/// Rule 705: flips `coins`, each with its flipper and the object it's for, if
/// any; whether each came up heads (or, `called`, was won: 705.2). `None`
/// when some are flipped more than once
/// (`StaticAbility::CoinsFlippedTwice`): which one of each counts is settled
/// first, by the flipper where they differ, and then `effect`, which flips
/// them, is performed again.
fn flip_coins(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
    coins: &[(PlayerId, Option<ObjectId>)],
    effect: &Effect,
    called: bool,
) -> Option<Vec<bool>> {
    if !coins.is_empty() && ctx.settled_coins.len() == coins.len() {
        return Some(std::mem::take(&mut ctx.settled_coins));
    }
    // Rule 705.3: unless an effect says they come up heads and are won.
    let fixed: Vec<bool> = coins
        .iter()
        .map(|(p, _)| coins_come_up_heads(s, *p))
        .collect();
    let times: Vec<usize> = coins
        .iter()
        .zip(&fixed)
        .map(|((p, _), fixed)| if *fixed { 1 } else { times_flipped(s, *p) })
        .collect();
    let mut flips: Vec<Vec<bool>> = vec![];
    for (fixed, times) in fixed.iter().zip(&times) {
        flips.push(
            (0..*times)
                .map(|_| *fixed || s.rng.number(2) == 0)
                .collect(),
        );
    }
    if times.iter().all(|t| *t == 1) {
        return Some(flips.concat());
    }
    // Rule 614.1a: "instead flip two coins and ignore one": all of them are
    // flipped before any is ignored.
    ctx.settled_coins.clear();
    let mut settle = vec![];
    for ((p, about), up) in coins.iter().zip(&flips) {
        if up.len() > 1 {
            let heads = up.iter().filter(|up| **up).count();
            s.log(msg!(
                "log-coins-flipped-to-keep-one",
                player = s.player_arg(*p),
                count = up.len(),
                heads = heads
            ));
            if let Some(id) = about {
                s.log(msg!("log-coins-were-for", object = s.name_arg(*id)));
            }
        }
        let keep = |up| Effect::KeepCoin { up, called };
        settle.push(if up.iter().all(|u| *u == up[0]) {
            keep(up[0])
        } else {
            Effect::ChosenBy {
                chooser: PlayerRef::Specific(*p),
                effect: Box::new(Effect::ChoiceOf(vec![keep(true), keep(false)])),
            }
        });
    }
    queue.push_front(effect.clone());
    for step in settle.into_iter().rev() {
        queue.push_front(step);
    }
    None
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

/// Rule 613.7m: permanents put onto the battlefield at the same time get
/// timestamps in APNAP order: the active player's first, then each other
/// player's. Within a player's, the order is that player's choice; it's
/// asked (the returned groups) only where it can matter, when two or more
/// of them have static abilities that apply in the layers.
fn simultaneous_timestamps(
    s: &mut GameState,
    arrived: &[ObjectId],
) -> Vec<(PlayerId, Vec<ObjectId>)> {
    if arrived.len() < 2 {
        return vec![];
    }
    let mut stamps: Vec<u64> = arrived
        .iter()
        .filter_map(|id| s.object(*id).map(|o| o.timestamp))
        .collect();
    stamps.sort_unstable();
    let mut groups = vec![];
    let mut ordered = vec![];
    for p in s.apnap_order() {
        let mine: Vec<ObjectId> = arrived
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.controller == p))
            .collect();
        let layered = mine
            .iter()
            .filter(|id| {
                s.object(**id)
                    .is_some_and(|o| crate::layers::has_layer_static(&o.card))
            })
            .count();
        if layered >= 2 {
            groups.push((p, mine.clone()));
        }
        ordered.extend(mine);
    }
    for (id, t) in ordered.iter().zip(stamps) {
        if let Some(o) = s.object_mut(*id) {
            o.timestamp = t;
        }
    }
    groups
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

/// Every way to remove at most `max` counters from an object with these
/// counters: how many of each kind, removing none first.
fn counter_removals(kinds: &[(CounterKind, u32)], max: u32) -> Vec<Vec<(CounterKind, u32)>> {
    let Some(((kind, have), rest)) = kinds.split_first() else {
        return vec![vec![]];
    };
    let mut out = vec![];
    for n in 0..=(*have).min(max) {
        for mut tail in counter_removals(rest, max - n) {
            if n > 0 {
                tail.insert(0, (kind.clone(), n));
            }
            out.push(tail);
        }
    }
    out.sort_by_key(|o| o.iter().map(|(_, n)| *n).sum::<u32>());
    out
}

/// Rules 400.11b-c: "you may reveal exactly N cards you own with different
/// names from outside the game": only if there are N names to reveal.
#[inline(never)]
fn reveal_from_outside_game(
    s: &mut GameState,
    ctx: &ResolutionContext,
    count: u32,
    chooser: PlayerRef,
) -> Progress {
    let player = ctx.controller;
    let sideboard = s.outside_to_choose(player);
    let mut names: Vec<&str> = sideboard
        .iter()
        .filter(|c| c.has_name(&c.name))
        .map(|c| c.name.as_str())
        .collect();
    names.sort_unstable();
    names.dedup();
    let chooser = players(s, ctx, chooser).first().copied();
    if let Some(chooser) = chooser
        && count > 0
        && names.len() >= count as usize
    {
        let candidates = super::choices::reveal_candidates(sideboard, &[]);
        return Progress::Pause {
            player,
            choice: EffectChoice::RevealFromOutsideGame {
                player,
                candidates,
                revealed: vec![],
                count: count as usize,
                chooser,
            },
        };
    }
    Progress::Continue
}

/// Rules 701.23a / 400.11b: "search your library and/or outside the game
/// for exactly N [filter] cards [with different names]": the searched
/// library is an event (701.23a) and is shuffled even if nothing is found
/// (701.24a); the controller finds the cards one at a time, and may find
/// none (701.23b), but only if N can be found at all. A search that leaves
/// the library out neither searches nor shuffles it; one that includes the
/// graveyard may find its cards too.
fn search_with_outside_game(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    effect: &Effect,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    let Effect::SearchLibraryAndOutsideGame {
        filter,
        count,
        different_names,
        chooser,
        to_hand,
        library: search_library,
        graveyard: search_graveyard,
    } = effect
    else {
        return Progress::Continue;
    };
    let (count, different_names, to_hand) = (*count as usize, *different_names, *to_hand as usize);
    let player = ctx.controller;
    // Rules 701.23 / 101.2: a library the player can't search isn't
    // searched (nor shuffled: "if you search your library this way").
    let search_library = &(*search_library && !s.cant_search(player, player, player));
    let looked = if *search_library {
        let looked = looked_cards(s, ctx, player, &crate::effect::CardSource::Library);
        // Rule 701.23a: the searching player looks at their library.
        s.searching = Some(player);
        crate::visibility::show(s, &looked, Some(player), RevealEnds::Effect);
        if casts_while_searching(s, ctx, player, &looked, effect, queue) {
            return Progress::Continue;
        }
        searched_event(s, player, player);
        looked
    } else {
        vec![]
    };
    let library: Vec<ObjectId> = looked
        .into_iter()
        .filter(|id| targets::object_matches(s, filter, *id, Asker::of(ctx).as_player(player)))
        .collect();
    let graveyard: Vec<ObjectId> = if *search_graveyard {
        s.player(player)
            .graveyard
            .iter()
            .copied()
            .filter(|id| targets::object_matches(s, filter, *id, Asker::of(ctx).as_player(player)))
            .collect()
    } else {
        vec![]
    };
    let outside: Vec<usize> = (0..s.outside_to_choose(player).len())
        .filter(|i| {
            targets::card_matches(
                s,
                filter,
                &s.player(player).sideboard[*i],
                Asker::of(ctx).as_player(player),
            )
        })
        .collect();
    // Rule 201.2c: enough different names (or cards) to find exactly N.
    let available = if different_names {
        let mut names: Vec<String> = library
            .iter()
            .chain(&graveyard)
            .filter_map(|id| s.object(*id).map(|o| o.card.name.clone()))
            .chain(
                outside
                    .iter()
                    .map(|i| s.player(player).sideboard[*i].name.clone()),
            )
            .collect();
        names.sort_unstable();
        names.dedup();
        names.len()
    } else {
        library.len() + outside.len() + graveyard.len()
    };
    let chooser = players(s, ctx, *chooser).first().copied();
    match chooser {
        Some(chooser) if count > 0 && available >= count => Progress::Pause {
            player,
            choice: EffectChoice::SearchWithOutsideGame {
                player,
                library,
                outside,
                graveyard,
                shuffle: *search_library,
                found: vec![],
                count,
                different_names,
                chooser,
                to_hand,
                wanted: ctx.wanted(s, filter, player),
            },
        },
        _ => {
            s.searching = None;
            if *search_library {
                shuffle_library(s, player);
            }
            Progress::Continue
        }
    }
}

/// Rules 122.1 / 608.2d: "remove up to N counters": the controller chooses
/// how many of each kind (any total up to `max`) as this resolves. With
/// `exactly`, "remove N counters": exactly `max` (or every counter, if it
/// has fewer), only the kinds chosen.
#[inline(never)]
/// Rules 702.30a / 118.9: the costs `payer`'s statics let them pay rather
/// than the echo cost of `permanent` (`StaticAbility::AlternativeEchoCost`).
fn alternative_echo_costs(
    s: &GameState,
    payer: PlayerId,
    permanent: ObjectId,
) -> Vec<ResolutionCost> {
    let statics: Vec<(ObjectId, StaticAbility)> = {
        let _layers = s.layer_session();
        s.static_sources()
            .filter(|o| o.controller == payer)
            .flat_map(|o| {
                let id = o.id;
                s.active_statics(o).into_iter().map(move |st| (id, st))
            })
            .collect()
    };
    statics
        .into_iter()
        .filter_map(|(src, st)| match st {
            StaticAbility::AlternativeEchoCost { filter, cost } => {
                crate::engine::targets::object_matches(
                    s,
                    &filter,
                    permanent,
                    Asker::new(payer, Some(src)),
                )
                .then_some(cost)
            }
            _ => None,
        })
        .collect()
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

/// Rules 122.5 / 608.2d: the controller chooses how many counters of each
/// kind move from each of `from` onto `dest`; then they all do.
fn move_any_counters(s: &mut GameState, ctx: &ResolutionContext, from: &Objects, dest: ObjectId) {
    let mut moves: Vec<(ObjectId, CounterKind, u32)> = vec![];
    for id in object_ids(s, ctx, from) {
        // Not onto the object it's on, or one that can't have it.
        if id == dest {
            continue;
        }
        for (kind, has) in s.removable_counters(id) {
            if s.cant_have_counters(dest, &kind) {
                continue;
            }
            let numbers: Vec<u32> = (0..=has).collect();
            let question = Decision::EffectChoice {
                player: ctx.controller,
                choice: EffectChoice::RemoveCounters {
                    from: Target::Object(id),
                    options: counter_removals(&[(kind.clone(), has)], has),
                    onto: Some(dest),
                },
            };
            match ask(s, question, Shown::Now, |_, answer| {
                option_of(&numbers, answer)
            }) {
                Some(0) => {}
                Some(n) => moves.push((id, kind, n)),
                None => return,
            }
        }
    }
    let mut onto: Vec<(CounterKind, u32)> = vec![];
    for (id, kind, n) in moves {
        let n = remove_counters(s, id, &kind, n, Some(ctx.controller));
        match onto.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, total)) => *total += n,
            None => onto.push((kind, n)),
        }
    }
    for (kind, n) in onto.into_iter().filter(|(_, n)| *n > 0) {
        put_counters(s, dest, &kind, n, ctx.controller);
    }
}

fn remove_up_to_counters(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    from: &Objects,
    max: u32,
    exactly: bool,
) -> Progress {
    if let Some((holder, kinds)) = counters_held(s, ctx, from) {
        let mut options = counter_removals(&kinds, max);
        if exactly {
            let total: u32 = kinds.iter().map(|(_, n)| *n).sum();
            let n = total.min(max);
            options.retain(|o| o.iter().map(|(_, k)| *k).sum::<u32>() == n);
            if options.len() == 1 {
                let mut removed = 0;
                for (kind, k) in &options[0] {
                    removed += remove_counters_from(s, holder, kind, *k, Some(ctx.controller));
                }
                ctx.last_count = Some(removed as i32);
                return Progress::Continue;
            }
        }
        if options.len() > 1 {
            return Progress::Pause {
                player: ctx.controller,
                choice: EffectChoice::RemoveCounters {
                    from: holder,
                    options,
                    onto: None,
                },
            };
        }
    }
    Progress::Continue
}

/// The continuous effects created since the timestamp `before` (an effect
/// beginning may end earlier ones, so not by their place in the list).
fn effects_since(s: &mut GameState, before: u64) -> impl Iterator<Item = &mut ContinuousEffect> {
    s.continuous_effects
        .iter_mut()
        .filter(move |e| e.timestamp >= before)
}

/// Rules 611.2a-b: the continuous effects `inner` creates "until end of
/// turn" last for `duration` instead.
fn with_duration(
    s: &mut GameState,
    inner: &Effect,
    ctx: &mut ResolutionContext,
    duration: Duration,
) {
    let before = s.next_timestamp;
    let mut inner_queue: VecDeque<Effect> = VecDeque::from([inner.clone()]);
    while let Some(e) = inner_queue.pop_front() {
        if !matches!(step(s, &e, ctx, &mut inner_queue), Progress::Continue) {
            break;
        }
    }
    for e in effects_since(s, before) {
        if matches!(e.duration, Duration::UntilEndOfTurn | Duration::Permanent) {
            e.duration = duration.clone();
        }
    }
}

/// Rules 118.12 / 118.3: the pay-cost choice for a cost of several parts
/// paid together (`ResolutionCost::All`), or `None` when it can't be paid:
/// a part it can't pay together (see `ResolutionCost::All`), too few cards
/// in hand to discard, too few permanents to sacrifice, or an action the
/// payer can't take.
fn all_parts(
    s: &GameState,
    ctx: &ResolutionContext,
    payer: PlayerId,
    parts: &[ResolutionCost],
    then: &Option<Box<Effect>>,
    otherwise: &Option<Box<Effect>>,
) -> Option<EffectChoice> {
    let mut mana = crate::mana::ManaCost::default();
    let mut life = 0;
    let mut discard = 0;
    let mut sacrifice: Option<Vec<ObjectId>> = None;
    let mut sacrifice_count = 1;
    let mut wanted = None;
    let mut perform = vec![];
    // The payer is "that player" to the whole cost.
    let mut payer_ctx = ctx.clone();
    payer_ctx.that_player = Some(payer);
    let to_sacrifice = |filter: &ObjectFilter| -> Vec<ObjectId> {
        matching(s, ctx, filter)
            .into_iter()
            .filter(|id| {
                s.object(*id)
                    .is_some_and(|o| o.is_on_battlefield() && o.controller == payer)
                    && !s.cant_be_sacrificed(*id)
            })
            .collect()
    };
    for part in parts {
        match part {
            ResolutionCost::Mana { mana: m, life: l } => {
                mana.symbols.extend(m.symbols.iter().cloned());
                life += *l;
            }
            ResolutionCost::ManaAmount { amount: n } => {
                let n = amount(s, ctx, n).max(0) as u32;
                if n > 0 {
                    mana.symbols.push(crate::mana::ManaSymbol::Generic(n));
                }
            }
            ResolutionCost::Discard { count } => discard += *count,
            ResolutionCost::Sacrifice { filter } if sacrifice.is_none() => {
                sacrifice = Some(to_sacrifice(filter));
                wanted = ctx.wanted(s, filter, ctx.controller);
            }
            // Rule 701.21a: that many different permanents.
            ResolutionCost::SacrificeSeveral { filter, count } if sacrifice.is_none() => {
                if *count > 0 {
                    sacrifice = Some(to_sacrifice(filter));
                    wanted = ctx.wanted(s, filter, ctx.controller);
                    sacrifice_count = *count;
                }
            }
            // Rule 118.1: an action the payer takes as part of paying.
            ResolutionCost::Perform { effect, payable } => {
                if payable
                    .as_ref()
                    .is_some_and(|c| !condition_holds_with(s, c, &payer_ctx))
                {
                    return None;
                }
                perform.push((**effect).clone());
            }
            _ => return None,
        }
    }
    if s.player(payer).hand.len() < discard as usize
        || sacrifice
            .as_ref()
            .is_some_and(|c| c.len() < sacrifice_count as usize)
    {
        return None;
    }
    Some(EffectChoice::PayCost {
        mana,
        life,
        then: then.clone(),
        otherwise: otherwise.clone(),
        waterbend: false,
        exile_from_graveyard: 0,
        collect_evidence: None,
        exile: vec![],
        sacrifice: sacrifice.unwrap_or_default(),
        sacrifice_count,
        perform,
        discard,
        x_color: None,
        any_number_of_times: false,
        wanted,
    })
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
    let noted = super::source_to_note_on(s, ctx.source)
        .map(|o| o.noted_types.clone())
        .unwrap_or_default();
    let among: Vec<String> = super::context::creature_types(&card)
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
                super::choices::type_named_among(&among, answer)
            })
        }
    };
    let Some(ty) = chosen else { return };
    s.log(msg!(
        "log-chooses",
        player = s.player_arg(ctx.controller),
        choice = Arg::subtype(ty.clone())
    ));
    if let Some(o) = super::source_to_note_on(s, ctx.source) {
        o.noted_types.push(ty);
    }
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

/// Rules 106.12b / 614.1a: the mana the resolving spell or ability adds
/// instead of `kinds`: "if you tap a permanent for mana, it produces twice
/// (three times) as much of that mana instead" (a mana ability with {T} in
/// its cost), "spells and abilities you control that would add colored mana
/// instead add that much white mana".
fn replaced_mana(
    s: &mut GameState,
    ctx: &ResolutionContext,
    mut kinds: Vec<ManaType>,
) -> Vec<ManaType> {
    let (source, player, tapped) = (ctx.source, ctx.controller, ctx.tapped_for_mana);
    let choice = ctx.replaced_mana_choice;
    crate::engine::replacement::apply_all(
        s,
        &mut kinds,
        player,
        crate::target::Target::Object(source),
        |s, _| {
            if tapped {
                msg!(
                    "replacement-event-tapped-for-mana",
                    card = s.name_arg(source)
                )
            } else {
                msg!("replacement-event-adds-mana", card = s.name_arg(source))
            }
        },
        |s, kinds| {
            crate::engine::replacement::mana_replacements(s, source, player, tapped)
                .into_iter()
                .filter(|r| !kinds.is_empty() && r.change.applies_to(kinds))
                .map(|r| {
                    crate::engine::replacement::Applicable::of_static(r.source, r.index, r.change)
                })
                .collect()
        },
        |_, kinds, change| *kinds = change.apply(std::mem::take(kinds), choice),
    );
    kinds
}

/// Rules 713.8a / 731.3a: `moved` are now on the top or the bottom of their
/// owners' libraries, and each melded or merged permanent among them is
/// several cards there: each owner orders theirs.
fn order_cards_of_one_permanent(s: &mut GameState, moved: &[ObjectId], bottom: bool) {
    let mut by_owner: Vec<(PlayerId, Vec<ObjectId>)> = vec![];
    for id in moved {
        // Rule 111.1: a token isn't a card.
        let cards: Vec<ObjectId> = crate::mechanics::meld::with_other_melded_cards(s, vec![*id])
            .into_iter()
            .filter(|c| s.object(*c).is_some_and(|o| !o.card.is_token))
            .collect();
        let Some(owner) = s.object(*id).map(|o| o.owner).filter(|_| cards.len() > 1) else {
            continue;
        };
        match by_owner.iter_mut().find(|(p, _)| *p == owner) {
            Some((_, theirs)) => theirs.extend(cards),
            None => by_owner.push((owner, cards)),
        }
    }
    // Rule 101.4: the active player chooses first.
    let active = s.turn.active_player;
    by_owner.sort_by_key(|(owner, _)| *owner != active);
    for (player, cards) in by_owner {
        let question = Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards {
                cards: cards.clone(),
                bottom,
            },
        };
        let Some(order) = ask(s, question, Shown::Now, |_, answer| {
            crate::engine::ask::in_order(&cards, answer)
        }) else {
            return;
        };
        let library = &mut s.player_mut(player).library;
        let mut places: Vec<usize> = library
            .iter()
            .enumerate()
            .filter(|(_, c)| cards.contains(c))
            .map(|(i, _)| i)
            .collect();
        places.sort_unstable();
        for (place, card) in places.into_iter().zip(order) {
            library[place] = card;
        }
    }
}
