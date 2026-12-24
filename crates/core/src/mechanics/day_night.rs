//! Day and night (rule 732) and daybound / nightbound (rule 702.145).
//!
//! How it's built:
//! - 732.1: the game's designation is `GameState::day_night` (`None`:
//!   neither, as the game starts; once day or night, always one of them).
//!   "It becomes day / night" is `Effect::SetDayNight` (`Effect::becomes_day`,
//!   `Effect::becomes_night`), applied by [`become_`]; "if it's day / night /
//!   neither" is `Condition::DayNight`.
//! - 732.1a: "day becomes night" / "night becomes day" is a change between
//!   the two, not from neither: `GameEvent::DayNightChanged`, for
//!   `Trigger::day_night_changes()`.
//! - 502.2 / 732.2a-c: the untap step's second part ([`untap_step`], from
//!   the `untap_step_begins` extension point, after phasing): if it's day
//!   and the previous turn's active player cast no spells during that turn,
//!   it becomes night; if it's night and they cast two or more, it becomes
//!   day; neither: no check. The spells are the recorded `SpellCast` events
//!   of that turn.
//! - 702.145a-b / 702.145e: daybound and nightbound are keywords
//!   (`Ability::daybound()`, `Ability::nightbound()`) on a transforming
//!   card's faces. 702.145b: a daybound card represented by a double-faced
//!   card enters transformed at night ([`entering_face`], from the
//!   `entering_face` extension point); as it becomes night each front-face-up
//!   daybound permanent transforms, as it becomes day each back-face-up
//!   nightbound one (702.145e), and neither transforms otherwise
//!   ([`cant_transform`], judged by `double_faced::transform`).
//! - 702.145c / 702.145f: any time a permanent's face doesn't match, it
//!   transforms at once; 702.145d: any time a player controls a daybound
//!   permanent and it's neither, it becomes day; 702.145g: likewise night
//!   for nightbound with no daybound permanent on the battlefield ([`check`],
//!   from the `player_designations` extension point, with state-based
//!   actions but not one).

use crate::ability::{Ability, Keyword, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Condition, Effect};
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::ids::ObjectId;
use crate::state::GameState;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Rule 732.1: the game's day/night designation.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum DayNight {
    Day,
    Night,
}

impl Ability {
    /// Daybound (rule 702.145b), on a transforming card's front face.
    pub fn daybound() -> Ability {
        Ability::Keyword(Keyword::Daybound)
    }

    /// Nightbound (rule 702.145e), on a transforming card's back face.
    pub fn nightbound() -> Ability {
        Ability::Keyword(Keyword::Nightbound)
    }
}

impl Trigger {
    /// "Whenever day becomes night or night becomes day" (rule 732.1a).
    pub fn day_night_changes() -> Trigger {
        Trigger::On(EventFilter::new(EventKind::DayNightChanged))
    }
}

impl Effect {
    /// "It becomes day" (rule 732.1).
    pub fn becomes_day() -> Effect {
        Effect::SetDayNight(DayNight::Day)
    }

    /// "It becomes night" (rule 732.1).
    pub fn becomes_night() -> Effect {
        Effect::SetDayNight(DayNight::Night)
    }

    /// "If it's neither day nor night, it becomes day" (as a creature
    /// enters: `StaticAbility::AsEntersEffect`).
    pub fn becomes_day_if_neither() -> Effect {
        Effect::when(Condition::DayNight(None), Effect::becomes_day())
    }
}

impl Condition {
    /// "If it's night" (rule 732.1).
    pub fn is_night() -> Condition {
        Condition::DayNight(Some(DayNight::Night))
    }

    /// "If it's day" (rule 732.1).
    pub fn is_day() -> Condition {
        Condition::DayNight(Some(DayNight::Day))
    }
}

/// Rule 732.1: it becomes day or night. Rule 732.1a: from the other one,
/// that's day becoming night (or night day), an event; from neither, it
/// isn't. Rules 702.145b / 702.145e: daybound and nightbound permanents
/// whose face no longer matches transform as it does.
pub(crate) fn become_(s: &mut GameState, to: DayNight) {
    if s.day_night == Some(to) {
        return;
    }
    let from = s.day_night.replace(to);
    s.log(match to {
        DayNight::Day => crate::i18n::msg!("log-becomes-day"),
        DayNight::Night => crate::i18n::msg!("log-becomes-night"),
    });
    transform_mismatched(s);
    if from.is_some() {
        crate::engine::triggers::fire(s, GameEvent::DayNightChanged { to });
    }
}

/// Rules 502.2 / 732.2a-c: as the untap step's second part, the previous
/// turn's active player's spells decide.
pub(crate) fn untap_step(s: &mut GameState) {
    let Some(now) = s.day_night else {
        return;
    };
    // The player whose turn just ended (`History::last_turn_of` records it
    // with that turn's events).
    let last = s.history.last_turn.clone();
    let Some(player) = s
        .history
        .last_turn_of
        .iter()
        .find(|(_, events)| Arc::ptr_eq(events, &last))
        .map(|(p, _)| *p)
    else {
        return;
    };
    let spells = last
        .iter()
        .filter(|e| matches!(e, GameEvent::SpellCast { caster, .. } if *caster == player))
        .count();
    match now {
        DayNight::Day if spells == 0 => become_(s, DayNight::Night),
        DayNight::Night if spells >= 2 => become_(s, DayNight::Day),
        _ => {}
    }
}

/// Rules 702.145c-d / 702.145f-g, checked any time (with state-based
/// actions, though they aren't any).
pub(crate) fn check(s: &mut GameState) {
    // One layer session for every permanent asked about (this runs each
    // time a player would receive priority).
    let has = |s: &GameState, k: Keyword| {
        s.with_layers(|| s.battlefield.iter().any(|id| s.has_keyword(*id, k)))
    };
    if s.day_night.is_none() {
        if has(s, Keyword::Daybound) {
            become_(s, DayNight::Day);
        } else if has(s, Keyword::Nightbound) {
            become_(s, DayNight::Night);
        }
    }
    transform_mismatched(s);
}

/// Rules 702.145b-c / 702.145e-f: each front-face-up daybound permanent
/// at night, and each back-face-up nightbound one at day, transforms.
fn transform_mismatched(s: &mut GameState) {
    let Some(now) = s.day_night else {
        return;
    };
    let wrong = match now {
        DayNight::Night => Keyword::Daybound,
        DayNight::Day => Keyword::Nightbound,
    };
    let ids: Vec<ObjectId> = s.with_layers(|| {
        s.battlefield
            .iter()
            .copied()
            .filter(|id| s.has_keyword(*id, wrong))
            .collect()
    });
    for id in ids {
        crate::mechanics::double_faced::transform_unrestricted(s, id);
    }
}

/// Rule 702.145b: a daybound card entering the battlefield at night, when
/// it's represented by a double-faced card front face up, enters
/// transformed.
pub(crate) fn entering_face(s: &GameState, card: Arc<CardDefinition>) -> Arc<CardDefinition> {
    if s.day_night == Some(DayNight::Night)
        && !card.is_back_face()
        && card.has_printed_keyword(Keyword::Daybound)
        && let Some(turned) = card.turned_over()
    {
        return Arc::new(turned);
    }
    card
}

/// Rules 702.145b / 702.145e: a permanent with daybound or nightbound
/// "can't transform except due to" that ability.
pub(crate) fn cant_transform(s: &GameState, id: ObjectId) -> bool {
    s.has_keyword(id, Keyword::Daybound) || s.has_keyword(id, Keyword::Nightbound)
}
