//! Saddle (rule 702.171): an activated ability, sorcery speed, whose cost is
//! `Cost::Saddle` (tap other creatures with total power N, checked and paid
//! like crew's, `mechanics::crew::check_tap_power` / `pay_tap_power`) and
//! whose effect is `Effect::BecomeSaddled`.
//!
//! Rule 702.171b: saddled is a designation of the permanent
//! (`GameObject::saddled`), which filters ask about with
//! `ObjectFilter::saddled` ("whenever this creature attacks while
//! saddled": `Trigger::attacks(ObjectFilter::attached_self().saddled(true))`).
//! Only permanents become saddled; it lasts until the end of the turn
//! ([`turn_ended`], from the extension point `mechanics::turn_ended`) or
//! until the permanent leaves the battlefield (a new object then, 400.7);
//! it isn't a copiable value (it's on the object, not its card). Becoming
//! saddled is an event (`GameEvent::BecameSaddled`,
//! [`Trigger::becomes_saddled`]), whatever made it so: the saddle ability,
//! or an effect saying it "becomes saddled".
//!
//! Rule 702.171c: a creature "saddles" the permanent as it's tapped to pay
//! the cost (`GameEvent::Tapped::paid_for`, `Trigger::crews_or_saddles`);
//! the permanent records the creatures that saddled it this turn
//! (`GameObject::saddled_by`, `ObjectFilter::saddled_source`).

use crate::ability::{Ability, Cost, Trigger};
use crate::effect::{Effect, Objects};
use crate::event::{EventFilter, EventKind};
use crate::ids::PlayerId;
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Ability {
    /// Saddle N (rule 702.171a): "Tap any number of other untapped
    /// creatures you control with total power N or greater: This permanent
    /// becomes saddled until end of turn. Activate only as a sorcery."
    pub fn saddle(n: u32) -> Ability {
        Self::activated_sorcery(
            vec![Cost::Saddle(n)],
            vec![],
            Effect::BecomeSaddled(Objects::This),
        )
        .with_text(&format!("Saddle {n}"))
    }
}

impl Trigger {
    /// "Whenever [filter] becomes saddled" (rule 702.171b): the permanent
    /// is the extra object.
    pub fn becomes_saddled(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::BecameSaddled).object(what))
    }
}

/// Rules 702.171b / 514.2: every permanent stops being saddled as the turn
/// ends.
pub(crate) fn turn_ended(s: &mut GameState, _player: PlayerId, _turn: u32) {
    if !s.objects.values().any(|o| o.saddled) {
        return;
    }
    for obj in s.objects.values_mut() {
        obj.saddled = false;
    }
}
