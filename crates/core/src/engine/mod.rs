//! The rules engine: everything that turns a `GameState` and a `GameAction`
//! into the next `GameState`.
//!
//! Rule 117.1: only the player with priority may cast spells (117.1a),
//! activate abilities (117.1b) or take special actions (117.1c); everyone
//! else's actions are rejected with `NoPriority`. Rules 116.1 / 405.6d:
//! special actions (of those rule 116.2 lists: playing a land, 116.2a, and
//! plotting, 116.2k) don't use the stack. Rule 734.1: an illegal
//! action is reversed entirely; here that means `apply` returns an error and
//! the caller's state is untouched.
//!
//! Module map (numbers are Comprehensive Rules sections):
//! - `mulligan`  — starting the game (103)
//! - `priority`  — priority and passing (117)
//! - `turn`      — turn structure and turn-based actions (500-514, 703)
//! - `casting`   — playing lands, casting spells, activating abilities (305, 601, 602, 605)
//! - `resolve`   — resolving spells and abilities, executing effects (608, 609)
//! - `combat`    — attackers, blockers, combat damage (506-511)
//! - `control`   — who controls what (613.1b)
//! - `damage`    — dealing damage, gaining and losing life (120, 119)
//! - `replacement` — applying replacement and prevention effects (614-616)
//! - `sba`       — state-based actions and ending the game (704, 104)
//! - `triggers`  — triggered abilities (603)
//! - `history`   — the record of this turn's and last turn's events, and
//!   matching events against patterns (700.1, 603.2, 603.10)
//! - `targets`   — target legality (115)
//! - `zones`     — moving objects between zones (400)
//! - `entering`  — what decides how a permanent enters (614.12)
//! - `status`    — tapping and untapping (701.26)
//! - `tap_to_pay` — paying mana in a cost by tapping permanents or exiling
//!   cards (convoke, improvise, waterbend, delve, 602.1e)
//!
//! Keyword abilities, keyword actions and special card rules live in
//! `crate::mechanics`, one module each; the engine calls their named
//! extension points (see that module).

pub(crate) mod ask;
pub(crate) mod asker;
pub(crate) mod casting;
pub(crate) mod combat;
pub(crate) mod control;
pub(crate) mod costs;
pub(crate) mod damage;
pub(crate) mod entering;
pub(crate) mod history;
pub(crate) mod log;
pub(crate) mod mulligan;
pub(crate) mod priority;
pub(crate) mod replacement;
pub(crate) mod resolve;
pub(crate) mod restart;
pub(crate) mod sba;
pub(crate) mod status;
pub(crate) mod suppose;
pub(crate) mod tap_to_pay;
pub(crate) mod targets;
pub(crate) mod text;
pub(crate) mod triggers;
pub(crate) mod turn;
pub(crate) mod zones;

use crate::action::{ApplyFlags, GameAction};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::PlayerId;
use crate::stack::TargetedBy;
use crate::state::{Decision, GameState};

/// Applies `action` to `state`, returning the new state or the reason the
/// action is illegal. The input state is never modified.
///
/// `flags` asks for conveniences performed after the action (see
/// [`ApplyFlags`]); `&ApplyFlags::NONE` does exactly the one action.
pub fn apply(
    state: &GameState,
    action: GameAction,
    flags: &ApplyFlags,
) -> Result<GameState, InvalidAction> {
    let applied = apply_with(state, action.clone(), flags);
    #[cfg(debug_assertions)]
    crate::lookups::unnoted(|| {
        check_request(state, &action, &applied);
        if let Ok(next) = &applied {
            crate::visibility::check(state, next);
        }
    });
    applied
}

/// The pending decision's request (`queries::request`) says what `apply`
/// does: an answer it doesn't allow is refused, and one it allows and has
/// everything to say about is accepted.
#[cfg(debug_assertions)]
fn check_request(
    state: &GameState,
    action: &GameAction,
    applied: &Result<GameState, InvalidAction>,
) {
    let action = match action {
        GameAction::WithReplacementOrder { action, .. } => action,
        action => action,
    };
    if matches!(action, GameAction::Concede { .. }) {
        return;
    }
    // The request may itself try actions (whether a card to be cast "if
    // able" can be): those aren't checked against it.
    thread_local!(static CHECKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if CHECKING.replace(true) {
        return;
    }
    let request = crate::queries::request(state);
    CHECKING.set(false);
    let Some(request) = request else {
        return;
    };
    if action.player() != request.player || state.is_finished() {
        return;
    }
    let allows = request.asked.allows(action);
    match applied {
        Ok(_) => assert!(
            allows,
            "{action:?} answered a decision whose request doesn't allow it: {request:?}"
        ),
        Err(InvalidAction::InvalidChoice { reason }) => assert!(
            !(allows && request.asked.settles(action)),
            "{action:?} was refused ({reason:?}), and the request allows it: {request:?}"
        ),
        Err(_) => {}
    }
}

pub(crate) fn apply_with(
    state: &GameState,
    action: GameAction,
    flags: &ApplyFlags,
) -> Result<GameState, InvalidAction> {
    let action = action.with_choices_before_payments();
    resolve::choices::check_declined_cast(state, &action)?;
    let mut next = match ask::answered(state, &action)? {
        Some((start, under_way)) => run_action(&start, under_way, true)?,
        None => run_action(state, action, true)?,
    };
    auto_pass(&mut next, flags)?;
    // Rule 400.11: a card brought in from outside the game to be played
    // that wasn't goes back.
    zones::return_unplayed_outside(&mut next);
    replacement::check_overrides(&mut next)?;
    Ok(next)
}

/// Upper bound on automatic passes in one `apply`, so a game where every
/// player auto-passes still returns (it stops mid-game, at a legal state).
const AUTO_PASS_LIMIT: usize = 1000;

/// Rule 117.3d: passes priority for each auto-passing player who receives
/// it, until priority reaches someone else, a decision is pending, or the
/// game is over.
/// A pass that needs a card definition the game doesn't have refuses the
/// whole call (`InvalidAction::MissingCards`), as the action itself would.
fn auto_pass(s: &mut GameState, flags: &ApplyFlags) -> Result<(), InvalidAction> {
    if flags.auto_pass.is_empty() {
        return Ok(());
    }
    for _ in 0..AUTO_PASS_LIMIT {
        if s.is_finished() || s.pending.is_some() {
            return Ok(());
        }
        let Some(player) = s.priority else {
            return Ok(());
        };
        // Rule 724.5: passing for a controlled player is their controller's.
        if !flags.auto_pass.contains(&s.decides_for(player)) {
            return Ok(());
        }
        match run_action(s, GameAction::PassPriority { player }, false) {
            Ok(next) => *s = next,
            Err(e @ InvalidAction::MissingCards { .. }) => return Err(e),
            Err(_) => return Ok(()),
        }
    }
    Ok(())
}

/// Runs `action` on a copy of `start` (`fresh`: as the first action of an
/// `apply` call, which lists its own replacement-order choices). When it met
/// a question nobody has answered yet (`ask::ask`), the action doesn't
/// happen yet: the result asks that question, with the action kept to
/// happen again once it's answered (`ask::answered`).
fn run_action(
    start: &GameState,
    action: GameAction,
    fresh: bool,
) -> Result<GameState, InvalidAction> {
    let mut next = start.clone();
    if fresh {
        // Rule 616.1e: the replacement-order choices listed are this
        // call's; the overrides steer them while it runs
        // (`replacement::apply_all`). The log, too, is this call's
        // (`GameState::log`): the client keeps the game's history.
        next.replacement_choices.clear();
        next.log = Default::default();
    }
    let logged = next.log.len();
    let inner = match action.clone() {
        GameAction::WithReplacementOrder {
            action,
            replacement_order,
        } => {
            next.replacement_order = replacement_order;
            *action
        }
        other => other,
    };
    let done = apply_in_place(&mut next, inner);
    // The rules needed definitions the game's card table doesn't have
    // (`crate::card_table`): the action can't be carried out as the rules
    // say, so it's refused, whatever else it ran into.
    if !next.missing_cards.is_empty() {
        return Err(InvalidAction::MissingCards {
            cards: std::mem::take(&mut next.missing_cards),
        });
    }
    if done.is_ok() {
        zones::order_arrivals(&mut next);
    }
    if let Some(refused) = next.asking.refused.take() {
        return Err(refused);
    }
    if next.asking.rewound {
        return ask::rewound(start, action);
    }
    if let Err(e) = done
        && !ask::may_go_on(start, &action, &next)
    {
        return Err(e);
    }
    Ok(ask::finished(start, action, next, logged, fresh))
}

fn apply_in_place(s: &mut GameState, action: GameAction) -> Result<(), InvalidAction> {
    // Triggers put on the stack by the previous action may no longer be
    // reordered (see `StackEntry::trigger_batch`).
    triggers::clear_batch_markers(s);
    // Rule 603.2c: what this action does is a new event.
    history::new_group(s);
    if s.is_finished() {
        return Err(InvalidAction::GameOver);
    }
    let action = action.without_trailing_unchosen_targets();
    let player = action.player();
    if !s.has_player(player) {
        return Err(InvalidAction::NoSuchPlayer(player));
    }
    if !s.player(player).in_game() {
        return Err(InvalidAction::PlayerNotInGame(player));
    }
    if let GameAction::Concede { .. } = action {
        return concede(s, player);
    }
    // Unwrapped by `apply`; only one layer is allowed.
    if let GameAction::WithReplacementOrder { .. } = action {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-replacement-order-nested"),
        });
    }

    // Rule 400.11b: a card the player owns outside the game, named to be
    // played, is given an object to play it by (refused, the action is
    // undone with the rest).
    let action = bring_in_named_card(s, action)?;

    if let Some(decision) = s.pending.clone() {
        let expected = decision.player();
        if player != expected {
            return Err(InvalidAction::WrongPlayer { player, expected });
        }
        return match (decision, action) {
            (Decision::Mulligan { .. }, GameAction::KeepHand { .. }) => mulligan::keep(s, player),
            (Decision::Mulligan { .. }, GameAction::Mulligan { .. }) => {
                mulligan::mulligan(s, player)
            }
            (Decision::Mulligan { .. }, GameAction::ChooseObjects { objects, .. }) => {
                mulligan::exile_hand_and_draw(s, player, objects)
            }
            (Decision::PutOnBottom { count, .. }, GameAction::ChooseObjects { objects, .. }) => {
                mulligan::put_on_bottom(s, player, count, objects)
            }
            (
                Decision::DeclareAttackers { .. },
                GameAction::DeclareAttackers {
                    attackers,
                    payment,
                    enlist,
                    exert,
                    bands,
                    ..
                },
            ) => combat::declare_attackers(s, player, attackers, &payment, &enlist, &exert, &bands),
            (
                Decision::DivideBlockers { attackers, .. },
                GameAction::DeclareBlockers { blockers, .. },
            ) => combat::divide_blockers(s, player, &attackers, blockers),
            (
                Decision::ChooseAttackers {
                    attacking,
                    candidates,
                    ..
                },
                GameAction::ChooseObjects { objects, .. },
            ) => combat::choose_attackers(s, attacking, &candidates, objects),
            (
                Decision::DeclareBlockers {
                    defending,
                    proposed,
                    ..
                },
                GameAction::DeclareBlockers {
                    blockers, payment, ..
                },
            ) => combat::declare_blockers(
                s,
                defending.unwrap_or(player),
                player,
                &proposed,
                blockers,
                &payment,
            ),
            (
                Decision::OpeningHand {
                    candidates,
                    exiling_for,
                    ..
                },
                GameAction::ChooseObjects { objects, .. },
            ) => {
                if exiling_for.is_empty() {
                    mulligan::opening_hand(s, player, candidates, objects)
                } else {
                    mulligan::opening_hand_exile(s, player, candidates, exiling_for, objects)
                }
            }
            (decision, _) => Err(InvalidAction::DecisionPending {
                decision: Box::new(decision),
            }),
        };
    }

    match action {
        GameAction::PassPriority { .. }
        | GameAction::PlayLand { .. }
        | GameAction::Plot { .. }
        | GameAction::Foretell { .. }
        | GameAction::Suspend { .. }
        | GameAction::TurnFaceUp { .. }
        | GameAction::Unlock { .. }
        | GameAction::TakeSpecialAction { .. }
        | GameAction::PutCompanionIntoHand { .. }
        | GameAction::CastSpell { .. }
        | GameAction::ActivateAbility { .. } => {
            if s.priority != Some(player) {
                return Err(InvalidAction::NoPriority { player });
            }
        }
        _ => return Err(InvalidAction::NoDecisionPending),
    }

    match action {
        GameAction::PassPriority { .. } => priority::pass_priority(s, player)?,
        GameAction::PlayLand {
            card,
            back_face,
            permission,
            ..
        } => {
            let card = named(card);
            name_permission(s, player, card, permission);
            casting::play_land(s, player, card, back_face)?;
            s.playing_by = None;
            after_action(s, player);
        }
        GameAction::Plot {
            card,
            payment,
            ability,
            x,
            ..
        } => {
            crate::mechanics::plot::plot(s, player, card, &payment, ability, x)?;
            after_action(s, player);
        }
        GameAction::PutCompanionIntoHand { payment, .. } => {
            crate::mechanics::companion::put_into_hand(s, player, &payment)?;
            after_action(s, player);
        }
        GameAction::Foretell { card, payment, .. } => {
            crate::mechanics::foretell::foretell(s, player, card, &payment)?;
            after_action(s, player);
        }
        GameAction::Suspend {
            card, payment, x, ..
        } => {
            crate::mechanics::suspend::suspend(s, player, card, &payment, x)?;
            after_action(s, player);
        }
        GameAction::TurnFaceUp {
            permanent,
            payment,
            x,
            ..
        } => {
            crate::mechanics::face_down::turn_face_up(s, player, permanent, &payment, x)?;
            after_action(s, player);
        }
        GameAction::Unlock {
            permanent,
            door,
            payment,
            ..
        } => {
            crate::mechanics::room::unlock(s, player, permanent, door, &payment)?;
            after_action(s, player);
        }
        GameAction::TakeSpecialAction { index, payment, .. } => {
            casting::take_special_action(s, player, index, &payment)?;
            after_action(s, player);
        }
        GameAction::CastSpell {
            card,
            mode,
            ref modes,
            back_face,
            adventure,
            ..
        } => {
            let card = named(card);
            let opponent_chooses = !back_face
                && !adventure
                && s.object(card).is_some_and(|o| {
                    o.card
                        .spell_ability()
                        .is_some_and(|sp| sp.modes_chosen_by_opponent)
                });
            if opponent_chooses {
                if mode.is_some() || !modes.is_empty() {
                    return Err(InvalidAction::InvalidChoice {
                        reason: crate::i18n::msg!("errors-opponent-chooses-mode"),
                    });
                }
                return ask_spell_mode(s, player, card, action);
            }
            let indices = opponents_choice_targets(s, &action)?;
            if !indices.is_empty() {
                return ask_opponents_targets(s, player, card, &indices, action);
            }
            cast_with_mode(s, action, mode)?;
        }
        GameAction::ActivateAbility { source, .. }
            if !opponents_choice_targets(s, &action)?.is_empty() =>
        {
            let indices = opponents_choice_targets(s, &action)?;
            return ask_opponents_targets(s, player, source, &indices, action);
        }
        GameAction::ActivateAbility {
            source,
            ability,
            targets,
            payment,
            mana_choice,
            x,
            mode,
            ..
        } => {
            casting::activate_ability(
                s,
                player,
                source,
                ability,
                targets,
                &payment,
                mana_choice,
                x,
                mode,
            )?;
            after_action(s, player);
        }
        _ => unreachable!("decision actions handled above"),
    }
    Ok(())
}

/// Rule 400.11b: a `CastSpell` or `PlayLand` naming a card the player owns
/// outside the game (`CardToPlay::Outside`) names, from here on, the object
/// it's given in `Zone::Outside` (`zones::bring_in_to_play`).
fn bring_in_named_card(s: &mut GameState, action: GameAction) -> Result<GameAction, InvalidAction> {
    let mut action = action;
    if let GameAction::CastSpell { player, card, .. } | GameAction::PlayLand { player, card, .. } =
        &mut action
        && let Some(index) = card.outside_index()
    {
        *card = zones::bring_in_to_play(s, *player, index)?.into();
    }
    Ok(action)
}

/// Rule 608.2d: answers the pending `Decision::EffectChoice` (`player`'s)
/// with `action`.
pub(crate) fn answer_effect_choice(
    s: &mut GameState,
    player: crate::ids::PlayerId,
    action: GameAction,
) -> Result<(), InvalidAction> {
    let Some(decision) = s.pending.clone() else {
        return Err(InvalidAction::NoDecisionPending);
    };
    match (decision, action) {
        (Decision::EffectChoice { .. }, GameAction::ChooseObjects { objects, .. }) => {
            resolve::answer_objects(s, player, objects)
        }
        (
            Decision::EffectChoice {
                choice:
                    crate::state::EffectChoice::CastCopy { .. }
                    | crate::state::EffectChoice::CastIfAble { .. }
                    | crate::state::EffectChoice::CastOneOfCopies { .. }
                    | crate::state::EffectChoice::CastAnyOf { .. },
                ..
            },
            GameAction::CastSpell {
                card,
                targets,
                x,
                payment,
                mode,
                modes,
                back_face,
                adventure,
                half,
                fused,
                prototyped,
                permission,
                ..
            },
        ) => {
            // Rule 608.2g: it's cast by the resolving effect.
            by_the_resolving_effect(s, permission)?;
            let card = named(card);
            // Rule 709.3: a split card is cast as one of its halves.
            crate::mechanics::face_down::turn_up_to_play(s, player, card);
            crate::mechanics::room::begin_casting(s, card, half, fused)?;
            // Rule 719.3: a prototype card may be cast prototyped.
            if prototyped {
                crate::mechanics::prototype::begin_casting(s, card)?;
            }
            resolve::answer_cast_copy(
                s, player, card, targets, x, &payment, mode, modes, back_face, adventure,
            )
        }
        (Decision::EffectChoice { .. }, GameAction::ChooseOption { option, .. }) => {
            resolve::answer_option(s, player, option)
        }
        // Rule 605.3: a mana ability the effect has them activate.
        (
            Decision::EffectChoice {
                choice: crate::state::EffectChoice::ActivateManaAbilities { permanents, .. },
                ..
            },
            GameAction::ActivateAbility {
                source,
                ability,
                targets,
                payment,
                mana_choice,
                x,
                mode,
                ..
            },
        ) => {
            resolve::check_mana_ability(s, &permanents, source, ability)?;
            let before = s.history.this_turn.len();
            casting::activate_ability(
                s,
                player,
                source,
                ability,
                targets,
                &payment,
                mana_choice,
                x,
                mode,
            )?;
            resolve::answer_mana_ability(s, player, permanents, before)
        }
        // Rule 305.1: "you may play lands ... from among them" while
        // the effect resolves.
        (
            Decision::EffectChoice {
                choice:
                    crate::state::EffectChoice::CastAnyOf { .. }
                    | crate::state::EffectChoice::CastIfAble { .. },
                ..
            },
            GameAction::PlayLand {
                card,
                back_face,
                permission,
                ..
            },
        ) => {
            by_the_resolving_effect(s, permission)?;
            resolve::answer_play_land(s, player, named(card), back_face)
        }
        (Decision::EffectChoice { .. }, GameAction::PayCost { payment, .. }) => {
            resolve::answer_pay_cost(s, player, payment)
        }
        (Decision::EffectChoice { .. }, GameAction::ChooseTargets { targets, .. }) => {
            resolve::answer_targets(s, player, targets)
        }
        (Decision::EffectChoice { .. }, GameAction::ChooseName { name, .. }) => {
            resolve::answer_name(s, player, name)
        }
        (decision, _) => Err(InvalidAction::DecisionPending {
            decision: Box::new(decision),
        }),
    }
}

/// Rule 601.3: `player` plays `card` by the permission of `source`, if they
/// named one, until it's played (`GameState::playing_by`).
fn name_permission(
    s: &mut GameState,
    player: crate::ids::PlayerId,
    card: crate::ids::ObjectId,
    source: Option<crate::ids::ObjectId>,
) {
    s.playing_by = source.map(|source| crate::state::PlayingBy {
        player,
        card,
        source,
    });
}

/// Rule 608.2g: a card an effect lets a player play as it resolves is played
/// by that effect: there's no other permission to name.
fn by_the_resolving_effect(
    s: &GameState,
    permission: Option<crate::ids::ObjectId>,
) -> Result<(), InvalidAction> {
    match permission {
        None => Ok(()),
        Some(source) => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-played-by-resolving-effect",
                source = crate::error::object_name(s, source)
            ),
        }),
    }
}

/// The object a `CastSpell` or `PlayLand` names once a card from outside the
/// game was brought in (`bring_in_named_card`).
fn named(card: crate::action::CardToPlay) -> crate::ids::ObjectId {
    // Never `Outside` here; an id naming no object would be refused.
    card.object().unwrap_or(crate::ids::ObjectId(u32::MAX))
}

/// Rule 117.3c: a player who casts a spell, activates an ability or takes a
/// special action (116.3) receives priority afterward, which (rule 117.5)
/// means state-based actions are checked and triggered abilities go on the
/// stack. Rule 117.4: an action breaks any run of passes in succession.
/// Casts a spell as `action` says, with `mode` as its mode.
fn cast_with_mode(
    s: &mut GameState,
    action: GameAction,
    mode: Option<usize>,
) -> Result<(), InvalidAction> {
    let GameAction::CastSpell {
        player,
        card,
        targets,
        x,
        payment,
        modes,
        back_face,
        adventure,
        half,
        fused,
        prototyped,
        permanent_type,
        permission,
        ..
    } = action
    else {
        unreachable!("only a cast is cast");
    };
    let card = named(card);
    name_permission(s, player, card, permission);
    // Rule 709.3: a split card is cast as one of its halves.
    crate::mechanics::face_down::turn_up_to_play(s, player, card);
    crate::mechanics::room::begin_casting(s, card, half, fused)?;
    // Rules 719.3 / 719.3a: a prototype card may be cast prototyped; only
    // the prototyped characteristics are evaluated from here on.
    if prototyped {
        crate::mechanics::prototype::begin_casting(s, card)?;
    }
    casting::cast_spell(
        s,
        player,
        card,
        targets,
        x,
        &payment,
        mode,
        modes,
        back_face,
        false,
        adventure,
        permanent_type,
    )?;
    s.playing_by = None;
    after_action(s, player);
    Ok(())
}

/// Does what `answer` to `question`, asked in the middle of an action, says
/// (`ask::decide`), or says why it isn't an answer to it.
fn answer_asked(
    s: &mut GameState,
    question: Decision,
    answer: &GameAction,
) -> Result<(), InvalidAction> {
    let player = answer.player();
    match (question, answer.clone()) {
        (Decision::TriggerTargets { .. }, GameAction::ChooseTargets { targets, .. }) => {
            triggers::choose_targets(s, player, targets)
        }
        (Decision::EffectChoice { .. }, _) => answer_effect_choice(s, player, answer.clone()),
        (Decision::TriggerMode { .. }, GameAction::ChooseOption { option, .. }) => {
            triggers::choose_mode(s, player, option)
        }
        (Decision::EnterChoice { object, kind, .. }, GameAction::ChooseName { name, .. }) => {
            zones::answer_enter_choice(s, object, kind, Some(name), None)
        }
        (Decision::EnterChoice { object, kind, .. }, GameAction::ChooseOption { option, .. }) => {
            zones::answer_enter_choice(s, object, kind, None, Some(option))
        }
        (
            Decision::EnterAsCopy {
                object, candidates, ..
            },
            GameAction::ChooseObjects { objects, .. },
        ) => zones::answer_enter_as_copy(s, object, &candidates, &objects),
        (
            Decision::EnterChooseObject {
                object,
                candidates,
                optional,
                count,
                any_number,
                ..
            },
            GameAction::ChooseObjects { objects, .. },
        ) => zones::answer_enter_choose_object(
            s,
            object,
            &candidates,
            &objects,
            optional,
            count,
            any_number,
        ),
        (
            Decision::EnterExiling {
                object,
                candidates,
                max,
                min,
                ..
            },
            GameAction::ChooseObjects { objects, .. },
        ) => zones::answer_enter_exiling(s, object, &candidates, max, min, &objects),
        (
            Decision::EnterRevealing {
                object, candidates, ..
            },
            GameAction::ChooseObjects { objects, .. },
        ) => crate::mechanics::amplify::answer(s, object, &candidates, &objects),
        (
            Decision::EnterOnlyIf {
                player,
                object,
                action,
                candidates,
                count,
                optional,
                ..
            },
            GameAction::ChooseObjects { objects, .. },
        ) => crate::mechanics::enters_only_if::answer(
            s,
            (object, action, player),
            &candidates,
            (count, optional),
            &objects,
        ),
        (
            Decision::EnterSacrificing {
                object, candidates, ..
            },
            GameAction::ChooseObjects { objects, .. },
        ) => crate::mechanics::devour::answer_enter_sacrificing(s, object, &candidates, &objects),
        (
            Decision::ChoosePlayer {
                candidates,
                object,
                chosen_player,
                protector,
                ..
            },
            GameAction::ChooseOption { option, .. },
        ) => zones::answer_choose_player(s, object, &candidates, option, chosen_player, protector),
        (
            Decision::ChooseEnchanted {
                object, candidates, ..
            },
            GameAction::ChooseObjects { objects, .. },
        ) => zones::answer_choose_enchanted(s, object, &candidates, &objects),
        (question, _) => Err(InvalidAction::DecisionPending {
            decision: Box::new(question),
        }),
    }
}

/// Rule 700.2e: another player chooses the mode of the spell `caster` is
/// casting, when the caster would (601.2b): among the modes the cast is
/// legal with (tried on a copy), so the answer always completes it; with
/// only one, it's that one. In a multiplayer game the first opponent in
/// turn order chooses.
fn ask_spell_mode(
    s: &mut GameState,
    caster: PlayerId,
    card: crate::ids::ObjectId,
    action: GameAction,
) -> Result<(), InvalidAction> {
    // Rules 601.2b-c: the mode is chosen before the targets, which the
    // caster names once it is.
    if matches!(&action, GameAction::CastSpell { targets, .. } if !targets.is_empty()) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-opponent-chooses-mode"),
        });
    }
    let count = s
        .object(card)
        .and_then(|o| o.card.spell_ability().map(|sp| sp.modes.len()))
        .unwrap_or(0);
    let mut available = vec![];
    let mut first_error = None;
    for m in 0..count {
        let mut trial = ask::trial(s);
        let targets = mode_targets(s, caster, card, &action, m);
        match cast_with_mode(&mut trial, with_targets(&action, targets), Some(m)) {
            Ok(()) => available.push(m),
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    let chooser = s
        .apnap_order()
        .into_iter()
        .find(|p| *p != caster && s.player(*p).in_game());
    match (available.as_slice(), chooser) {
        ([], _) => Err(first_error.unwrap_or(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-spell-no-mode"),
        })),
        ([only], _) | ([only, ..], None) => ask_mode_targets(s, caster, card, action, *only),
        (_, Some(chooser)) => {
            let question = Decision::ChooseSpellMode {
                player: chooser,
                caster,
                spell: card,
                available: available.clone(),
            };
            let chosen = ask::ask(
                s,
                question,
                ask::Shown::BeforeTheAction,
                |_, answer| match answer {
                    GameAction::ChooseOption { option, .. } if available.contains(option) => {
                        Ok(*option)
                    }
                    _ => Err(InvalidAction::InvalidChoice {
                        reason: crate::i18n::msg!(
                            "errors-choose-one-of-modes",
                            options = crate::queries::describe::options_list(&available)
                        ),
                    }),
                },
            );
            let Some(mode) = chosen else {
                return Ok(());
            };
            s.log(msg!(
                "log-chooses-mode",
                player = s.player_arg(chooser),
                mode = mode + 1
            ));
            ask_mode_targets(s, caster, card, action, mode)
        }
    }
}

/// `action`, a cast, with these targets.
fn with_targets(action: &GameAction, chosen: Vec<crate::target::Target>) -> GameAction {
    let mut action = action.clone();
    if let GameAction::CastSpell { targets, .. } = &mut action {
        *targets = chosen;
    }
    action
}

/// The targets `mode` of the spell `card` has.
fn mode_specs(
    s: &GameState,
    card: crate::ids::ObjectId,
    mode: usize,
) -> Vec<crate::target::TargetSpec> {
    s.object(card)
        .and_then(|o| text::as_cast(s, &o.card).cast_target_specs(Some(mode)).ok())
        .unwrap_or_default()
}

/// Legal targets for `mode` of the spell `action` casts, to try it with;
/// none when it has none.
fn mode_targets(
    s: &GameState,
    caster: PlayerId,
    card: crate::ids::ObjectId,
    action: &GameAction,
    mode: usize,
) -> Vec<crate::target::Target> {
    let x = match action {
        GameAction::CastSpell { x, .. } => Some(*x),
        _ => None,
    };
    let specs = mode_specs(s, card, mode);
    let def = s.object(card).map(|o| text::as_cast(s, &o.card));
    crate::queries::first_legal_targets(s, &specs, caster, card, x, def.as_deref())
        .unwrap_or_default()
}

/// Rules 700.2e / 601.2c: with the spell's `mode` chosen by another player,
/// the caster names its targets, and the cast goes on.
fn ask_mode_targets(
    s: &mut GameState,
    caster: PlayerId,
    card: crate::ids::ObjectId,
    action: GameAction,
    mode: usize,
) -> Result<(), InvalidAction> {
    let specs = mode_specs(s, card, mode);
    let any = specs.iter().any(|spec| {
        !s.legal_targets_for(spec, caster, Some(card), crate::stack::TargetedBy::Spell)
            .is_empty()
    });
    if !any {
        return cast_with_mode(s, action, Some(mode));
    }
    let question = Decision::TriggerTargets {
        player: caster,
        source_name: s
            .object(card)
            .map(|o| o.card.name.clone())
            .unwrap_or_default(),
        specs,
        spell: Some(card),
    };
    let chosen = ask::ask(s, question, ask::Shown::BeforeTheAction, |s, answer| {
        let GameAction::ChooseTargets { targets, .. } = answer else {
            return Err(InvalidAction::NoDecisionPending);
        };
        let cast = with_targets(&action, targets.clone());
        cast_with_mode(&mut ask::trial(s), cast.clone(), Some(mode))?;
        Ok(cast)
    });
    match chosen {
        Some(cast) => cast_with_mode(s, cast, Some(mode)),
        None => Ok(()),
    }
}

/// Rules 601.2c / 602.2b: the indices of the targets an opponent chooses
/// for this cast or activation (`TargetSpec::chosen_by_opponent`), in
/// order; an action that names one of those itself is refused.
fn opponents_choice_targets(
    s: &GameState,
    action: &GameAction,
) -> Result<Vec<usize>, InvalidAction> {
    if !s.card_table.has_target_of_opponents_choice() {
        debug_assert_eq!(opponents_choice_of(s, action), Ok(vec![]));
        return Ok(vec![]);
    }
    opponents_choice_of(s, action)
}

/// `opponents_choice_targets`, read from the spell or ability itself.
fn opponents_choice_of(s: &GameState, action: &GameAction) -> Result<Vec<usize>, InvalidAction> {
    let (specs, given) = match action {
        GameAction::CastSpell {
            card,
            mode,
            targets,
            back_face: false,
            adventure: false,
            ..
        } => {
            let Some(obj) = card.object().and_then(|id| s.object(id)) else {
                return Ok(vec![]);
            };
            (
                text::as_cast(s, &obj.card)
                    .cast_target_specs(*mode)
                    .unwrap_or_default(),
                targets.len(),
            )
        }
        GameAction::ActivateAbility {
            source,
            ability,
            mode,
            targets,
            ..
        } => {
            let abilities = s.ability_list(*source);
            let Some(form) = crate::queries::activated_form_of(s, *source, abilities.get(*ability))
            else {
                return Ok(vec![]);
            };
            let specs = match mode.and_then(|m| form.modes.get(m)) {
                Some(chosen) => chosen.targets.clone(),
                None => form.targets,
            };
            (specs, targets.len())
        }
        _ => return Ok(vec![]),
    };
    let indices: Vec<usize> = specs
        .iter()
        .enumerate()
        .filter(|(_, spec)| spec.chosen_by_opponent)
        .map(|(i, _)| i)
        .collect();
    if !indices.is_empty() && given + indices.len() > specs.len() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-opponent-chooses-target"),
        });
    }
    Ok(indices)
}

/// Rules 601.2c / 602.2b: an opponent of `caster` chooses the targets at
/// `indices` of the spell or ability `action` casts or activates, one
/// after another, each among those with which the rest of it is legal
/// (tried on a copy); with one, there's nothing to choose. None left to
/// choose, the action goes on.
fn ask_opponents_targets(
    s: &mut GameState,
    caster: PlayerId,
    source: crate::ids::ObjectId,
    indices: &[usize],
    action: GameAction,
) -> Result<(), InvalidAction> {
    let [index, later @ ..] = indices else {
        return cast_or_activate(s, action);
    };
    let index = *index;
    let spec = match &action {
        GameAction::CastSpell { mode, .. } => s
            .object(source)
            .and_then(|o| text::as_cast(s, &o.card).cast_target_specs(*mode).ok())
            .and_then(|specs| specs.get(index).cloned()),
        GameAction::ActivateAbility { ability, mode, .. } => {
            let abilities = s.ability_list(source);
            crate::queries::activated_form_of(s, source, abilities.get(*ability)).and_then(|f| {
                match mode.and_then(|m| f.modes.get(m)) {
                    Some(chosen) => chosen.targets.get(index).cloned(),
                    None => f.targets.get(index).cloned(),
                }
            })
        }
        _ => None,
    };
    let Some(spec) = spec else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-opponent-chooses-target"),
        });
    };
    let by_what = match action {
        GameAction::CastSpell { .. } => TargetedBy::Spell,
        _ => TargetedBy::ActivatedAbility,
    };
    let mut candidates = vec![];
    let mut first_error = None;
    for target in s.legal_targets_for(&spec, caster, Some(source), by_what) {
        let with = with_target_at(&action, index, target);
        match ask_opponents_targets(&mut ask::trial(s), caster, source, later, with) {
            Ok(()) => candidates.push(target),
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
        // On a copy, where nobody is asked, that there's a choice is enough.
        if s.asking.supposing && candidates.len() > 1 {
            return Ok(());
        }
    }
    let chooser = s
        .apnap_order()
        .into_iter()
        .find(|p| *p != caster && s.player(*p).in_game());
    match (candidates.as_slice(), chooser) {
        ([], _) => Err(first_error.unwrap_or(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-opponents-choice-target"),
        })),
        ([only], _) | ([only, ..], None) => {
            let with = with_target_at(&action, index, *only);
            ask_opponents_targets(s, caster, source, later, with)
        }
        (_, Some(chooser)) => {
            let question = Decision::ChooseTargetOfOpponentsChoice {
                player: chooser,
                caster,
                source,
                index,
                candidates: candidates.clone(),
            };
            let chosen = ask::ask(s, question, ask::Shown::BeforeTheAction, |_, answer| {
                ask::option_of(&candidates, answer)
            });
            match chosen {
                Some(target) => {
                    let with = with_target_at(&action, index, target);
                    ask_opponents_targets(s, caster, source, later, with)
                }
                None => Ok(()),
            }
        }
    }
}

/// The cast or activation `action` with `target` chosen (by an opponent)
/// for its target at `index` (rules 601.2c, 602.2b).
fn with_target_at(action: &GameAction, index: usize, target: crate::target::Target) -> GameAction {
    let mut action = action.clone();
    match &mut action {
        GameAction::CastSpell { targets, .. } | GameAction::ActivateAbility { targets, .. } => {
            targets.insert(index.min(targets.len()), target);
        }
        _ => unreachable!("only a cast or an activation"),
    }
    action
}

/// Carries out `action`, a cast or an activation with every target chosen.
fn cast_or_activate(s: &mut GameState, action: GameAction) -> Result<(), InvalidAction> {
    let player = action.player();
    match action {
        GameAction::CastSpell { mode, .. } => cast_with_mode(s, action, mode),
        GameAction::ActivateAbility {
            source,
            ability,
            targets,
            payment,
            mana_choice,
            x,
            mode,
            ..
        } => {
            casting::activate_ability(
                s,
                player,
                source,
                ability,
                targets,
                &payment,
                mana_choice,
                x,
                mode,
            )?;
            after_action(s, player);
            Ok(())
        }
        _ => unreachable!("only a cast or an activation"),
    }
}

fn after_action(s: &mut GameState, player: PlayerId) {
    s.consecutive_passes = 0;
    if !s.is_finished() {
        priority::give_priority(s, player);
    }
}

/// Rules 104.3a / 405.6g: a player may concede at any time, even with a
/// decision pending, and loses immediately, without the stack.
fn concede(s: &mut GameState, player: PlayerId) -> Result<(), InvalidAction> {
    s.log(msg!("log-concedes", player = s.player_arg(player)));
    sba::player_lost(s, player);
    sba::check_game_end(s);
    if s.is_finished() {
        return Ok(());
    }
    // Hand control to someone still in the game.
    if s.pending.as_ref().is_some_and(|d| d.player() == player) {
        s.pending = None;
        s.pending_triggers.clear();
        s.held_triggers.clear();
        priority::give_priority(s, s.next_player_in_game(player));
    } else if s.priority == Some(player) {
        priority::give_priority(s, s.next_player_in_game(player));
    }
    Ok(())
}
