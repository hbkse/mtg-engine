//! Speed: start your engines! (rule 702.179) and max speed (702.178).
//!
//! A player's speed is `Player::speed`, `None` until something sets it
//! (702.179b). How it's built:
//! - Start your engines! is a keyword (`Keyword::StartYourEngines`,
//!   `Ability::start_your_engines()`); the state-based action that gives a
//!   player who controls a permanent with it and has no speed speed 1
//!   (702.179a, 704.5aa) is `starting_speeds`, performed in `engine::sba`.
//! - The inherent triggered ability of a player who has speed (702.179d) is
//!   `inherent_triggers` (whether it triggers on an event) and
//!   `inherent_ability` (what it does), queued by `engine::triggers::fire`
//!   as a triggered ability with no source (its stack entry's source is
//!   `ObjectId::NONE`), controlled by that player. "This ability triggers
//!   only once each turn" looks at the turn's `GameEvent::AbilityTriggered`
//!   events for a sourceless ability of that player that losing life caused.
//! - Effects change a speed with `Effect::ChangeSpeed` (`change`;
//!   702.179c: increasing no speed sets it), and read it with
//!   `Amount::Speed` (702.179f: no speed is 0).
//! - "Max speed — [ability]" (702.178a) is `Ability::max_speed`: the
//!   ability exists only while its controller has max speed
//!   (`Condition::max_speed()`, 702.179e). Rule 702.178b: one that works
//!   from the graveyard works there by its owner's speed: an activated
//!   ability from the graveyard asks its activator (the owner), and "you
//!   may cast this card from your graveyard" is the `cast_permission`
//!   extension point (`cast_permission` here).

use crate::ability::{Ability, Keyword, StaticAbility, Trigger};
use crate::action::Payment;
use crate::effect::{Amount, Condition, Effect, PlayerRef};
use crate::engine::history;
use crate::event::{EventKind, GameEvent};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::target::ObjectFilter;

/// Rule 702.179e: a player has max speed if their speed is 4.
const MAX_SPEED: i32 = 4;

/// The prefix of a max speed ability's text.
const MAX_SPEED_PREFIX: &str = "Max speed — ";

impl Ability {
    /// Start your engines! (rule 702.179a).
    pub fn start_your_engines() -> Ability {
        Ability::Keyword(Keyword::StartYourEngines)
    }

    /// "Max speed — [ability]" (rule 702.178a): "as long as your speed is 4,
    /// this object has [ability]". A static ability applies only then
    /// (611.3a); a keyword is granted to this object only then; a triggered
    /// ability's trigger event includes having max speed (603.2: checked as
    /// the event happens, not again on resolution), and an activated
    /// ability (mana abilities too) can be activated only then. Any other
    /// ability ("You may cast this card from your graveyard") is granted to
    /// this object only then. A triggered or activated ability's text gets
    /// the "Max speed — " prefix if it doesn't have it.
    pub fn max_speed(ability: Ability) -> Ability {
        let max = Condition::max_speed();
        match ability {
            Ability::Static(StaticAbility::Conditional { condition, ability }) => {
                Ability::as_long_as(Condition::All(vec![max, condition]), *ability)
            }
            Ability::Static(st) => Ability::as_long_as(max, st),
            Ability::Triggered(mut t) => {
                t.trigger = Trigger::While {
                    trigger: Box::new(t.trigger),
                    condition: max,
                };
                t.text = t.text.map(prefixed);
                Ability::Triggered(t)
            }
            Ability::Activated(mut a) => {
                a.condition = Some(match a.condition {
                    Some(c) => Condition::All(vec![max, c]),
                    None => max,
                });
                a.text = a.text.map(prefixed);
                Ability::Activated(a)
            }
            Ability::CastFromGraveyardWithCosts(ref costs) if !costs.is_empty() => {
                panic!("max speed with a graveyard cast cost isn't supported: {ability:?}")
            }
            other => Ability::as_long_as(
                max,
                StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached_self(),
                    ability: Box::new(other),
                },
            ),
        }
    }
}

fn prefixed(text: String) -> String {
    if text.starts_with(MAX_SPEED_PREFIX) {
        text
    } else {
        format!("{MAX_SPEED_PREFIX}{text}")
    }
}

impl Condition {
    /// "You have max speed" (rule 702.179e): your speed is 4.
    pub fn max_speed() -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::Speed(PlayerRef::Controller),
            n: MAX_SPEED,
        }
    }
}

impl Effect {
    /// "Increase [player]'s speed by N" / "reduce [player]'s speed by N.
    /// This effect can't reduce their speed below [floor]" (rules
    /// 702.179a-c; `by` negative to reduce).
    pub fn change_speed(player: PlayerRef, by: i32, floor: u32) -> Effect {
        Effect::ChangeSpeed { player, by, floor }
    }
}

/// Rules 702.179a-c: `player`'s speed changes by `by`. Increasing no speed
/// sets it (702.179c); reducing no speed does nothing; a reduction stops at
/// `floor`, and doesn't raise a speed already below it.
pub(crate) fn change(s: &mut GameState, player: PlayerId, by: i32, floor: u32) {
    let before = s.player(player).speed;
    let after = match before {
        None if by > 0 => Some(by as u32),
        None => None,
        Some(v) if by >= 0 => Some(v + by as u32),
        Some(v) => Some(v.saturating_sub(by.unsigned_abs()).max(floor.min(v))),
    };
    if after != before {
        s.player_mut(player).speed = after;
        s.log(msg!(
            "log-speed",
            player = s.player_arg(player),
            speed = after.unwrap_or(0)
        ));
    }
}

/// Rules 702.179a / 704.5aa: the players who control a permanent with start
/// your engines! and have no speed (their speed becomes 1).
pub(crate) fn starting_speeds(s: &GameState) -> Vec<PlayerId> {
    s.players
        .iter()
        .filter(|p| p.in_game() && p.speed.is_none())
        .map(|p| p.id)
        .filter(|p| {
            s.permanents()
                .any(|o| o.controller == *p && s.has_keyword(o.id, Keyword::StartYourEngines))
        })
        .collect()
}

/// Rule 702.179d: the player whose inherent speed ability triggers on
/// `event`: "Whenever one or more opponents lose life during your turn, if
/// your speed is less than 4, your speed increases by 1. This ability
/// triggers only once each turn." Only the active player can be one; the
/// intervening "if" (603.4) is checked now and again on resolution.
pub(crate) fn inherent_triggers(
    s: &GameState,
    event: &GameEvent,
) -> Option<super::InherentTrigger> {
    let GameEvent::LifeLost { player: loser, .. } = event else {
        return None;
    };
    let you = s.turn.active_player;
    let speed = s.player(you).speed?;
    // Two players: every other player is an opponent.
    if *loser == you || !s.player(you).in_game() || speed as i32 >= MAX_SPEED {
        return None;
    }
    let triggered = history::any_this_turn(s, |e| {
        // The only sourceless ability that triggers on losing life.
        matches!(e, GameEvent::AbilityTriggered { source, player, cause, .. }
            if *source == ObjectId::NONE
                && *player == you
                && *cause == Some(EventKind::LifeLost))
    });
    (!triggered).then(|| inherent_ability(you))
}

/// Rule 702.179d: the inherent ability's name and text (for display) and
/// what it does once on the stack: the intervening "if" again (603.4),
/// then the increase.
fn inherent_ability(controller: PlayerId) -> super::InherentTrigger {
    super::InherentTrigger {
        controller,
        name: "Speed",
        text: "Whenever one or more opponents lose life during your turn, if your speed is less than 4, your speed increases by 1. This ability triggers only once each turn.",
        effect: Effect::when(
            Condition::Not(Box::new(Condition::max_speed())),
            Effect::change_speed(PlayerRef::Controller, 1, 0),
        ),
        object: None,
        player: None,
    }
}

/// Rule 702.178b: "Max speed — You may cast this card from your graveyard"
/// (a max speed ability granting `Ability::CastFromGraveyardWithCosts`
/// without costs) functions from the graveyard, by its owner's speed.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    _payment: &Payment,
) -> Option<CastPermission> {
    if !s.in_graveyard_to_play_from(player, card.zone) {
        return None;
    }
    let allowed = card.card.abilities.iter().any(|a| match a {
        Ability::Static(StaticAbility::Conditional { condition, ability }) => {
            matches!(&**ability, StaticAbility::GrantAbility { filter, ability }
                if *filter == ObjectFilter::attached_self()
                    && **ability == Ability::CastFromGraveyardWithCosts(vec![]))
                && crate::engine::resolve::condition_holds(
                    s,
                    condition,
                    player,
                    Some(card.id),
                    false,
                )
        }
        _ => false,
    });
    allowed.then_some(CastPermission::new(false))
}
