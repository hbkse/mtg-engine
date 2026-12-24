//! Poisonous (rule 702.70): a triggered ability built from
//! `Trigger::deals_damage` (combat damage to a player; the player is the
//! extra player) and `Effect::poison_counters`; nothing in the engine knows
//! about it.
//!
//! - 702.70a: "Poisonous N" means "Whenever this creature deals combat
//!   damage to a player, that player gets N poison counters" (104.3d: ten
//!   or more and they lose).
//! - 702.70b: each instance triggers separately (each is its own triggered
//!   ability, 603.2), unlike toxic (702.164, a static total).

use crate::ability::{Ability, DamageRecipient, Trigger, Who};
use crate::effect::{Effect, PlayerRef};
use crate::target::ObjectFilter;

impl Ability {
    /// Poisonous N (rule 702.70a).
    pub fn poisonous(n: u32) -> Ability {
        let counters = if n == 1 {
            "a poison counter".to_string()
        } else {
            format!("{n} poison counters")
        };
        Self::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::poison_counters(PlayerRef::Triggering, n as i32),
        )
        .with_text(&format!(
            "Poisonous {n} (Whenever this creature deals combat damage to a player, that player gets {counters}.)"
        ))
    }
}

/// `KeywordAbility::Poisonous`: whether the ability is a poisonous ability.
pub(crate) fn is_poisonous(ability: &Ability) -> bool {
    crate::mechanics::frenzy::keyword_n(ability, "Poisonous", Ability::poisonous).is_some()
}
