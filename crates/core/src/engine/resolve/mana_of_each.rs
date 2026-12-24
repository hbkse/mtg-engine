//! "[Player] activates a mana ability of each [permanent] they control"
//! (rules 605.3, 608.2d; `Effect::ActivateManaAbilityOfEach`): the player
//! activates them one at a time, in the order they choose, each as they
//! would any time (`EffectChoice::ActivateManaAbilities`).

use crate::ability::Ability;
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{Decision, EffectChoice, GameState};

/// Whether `player` can activate a mana ability of `id` now, and whether
/// they can without activating another one to pay for it (rule 605.3a:
/// that's always their choice). Tried as a client would activate it, on a
/// copy where nothing is resolving.
fn can_activate(s: &GameState, player: PlayerId, id: ObjectId) -> (bool, bool) {
    let mut trial = crate::engine::ask::trial(s);
    trial.pending = None;
    trial.paused_resolution = None;
    trial.priority = Some(player);
    let mut can = (false, false);
    for (index, ability) in s.ability_list(id).iter().enumerate() {
        if !activated_while_resolving(ability) {
            continue;
        }
        if let Some(crate::action::GameAction::ActivateAbility { payment, .. }) =
            crate::queries::activation_action(&trial, player, id, index)
        {
            can.0 = true;
            can.1 |= payment.mana_sources.is_empty();
        }
        if can.1 {
            break;
        }
    }
    can
}

/// A mana ability that may be activated while a spell or ability resolves:
/// not one with the timing of a sorcery or an instant (rules 602.5d-e).
fn activated_while_resolving(ability: &Ability) -> bool {
    matches!(ability, Ability::Activated(a)
        if a.mana_ability && !a.sorcery_speed && !a.only_as_instant)
}

/// What `player` is asked, with a mana ability of each of `permanents`
/// still to activate: `None` when none of them has one they can activate
/// (rule 609.3).
pub(super) fn ask(
    s: &GameState,
    player: PlayerId,
    permanents: Vec<ObjectId>,
) -> Option<EffectChoice> {
    let mut any = false;
    for id in &permanents {
        let (can, without_help) = can_activate(s, player, *id);
        any |= can;
        if without_help {
            return Some(EffectChoice::ActivateManaAbilities {
                permanents,
                may_stop: false,
            });
        }
    }
    any.then_some(EffectChoice::ActivateManaAbilities {
        permanents,
        may_stop: true,
    })
}

/// Whether the ability `index` of `source` answers the pending
/// `EffectChoice::ActivateManaAbilities` about `permanents`.
pub(crate) fn check(
    s: &GameState,
    permanents: &[ObjectId],
    source: ObjectId,
    index: usize,
) -> Result<(), InvalidAction> {
    let ok = permanents.contains(&source)
        && s.ability_list(source)
            .get(index)
            .is_some_and(activated_while_resolving);
    if ok {
        Ok(())
    } else {
        Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-activate-mana-of-these"),
        })
    }
}

/// Goes on once `player` activated a mana ability of one of `permanents`,
/// the events from `since` on being that activation's: those whose mana
/// ability it activated (also one activated to pay for another's) are done,
/// and it's asked again for the rest.
pub(crate) fn answer(
    s: &mut GameState,
    player: PlayerId,
    mut permanents: Vec<ObjectId>,
    since: usize,
) -> Result<(), InvalidAction> {
    let activated: Vec<ObjectId> = s
        .history
        .this_turn
        .since(since)
        .iter()
        .filter_map(|e| match e {
            crate::event::GameEvent::AbilityActivated { source, .. } => Some(*source),
            _ => None,
        })
        .collect();
    permanents.retain(|id| {
        !activated.contains(id)
            && s.object(*id)
                .is_some_and(|o| o.is_on_battlefield() && o.controller == player)
    });
    if let Some(choice) = ask(s, player, permanents) {
        s.pending = Some(Decision::EffectChoice { player, choice });
        return Ok(());
    }
    let paused = s
        .paused_resolution
        .take()
        .ok_or(InvalidAction::NoDecisionPending)?;
    s.pending = None;
    s.paused_resolution = Some(paused);
    Ok(())
}
