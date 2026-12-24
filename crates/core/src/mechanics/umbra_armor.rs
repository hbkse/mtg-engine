//! Umbra armor (rule 702.89): a static ability of Auras (702.89a): "If
//! enchanted permanent would be destroyed, instead remove all damage
//! marked on it and destroy this Aura." Formerly "totem armor" (702.89b).
//!
//! It's built from existing pieces: a replacement effect (614.1a) on the
//! enchanted permanent's destruction (`ProposedEvent::Destroyed` over
//! `ObjectFilter::attached()`; the permanent is `Objects::Triggering`)
//! whose replacement removes its marked damage and destroys this Aura.
//! `KeywordAbility::UmbraArmor` recognises it, so "Auras ... have umbra
//! armor" grants it and "with umbra armor" finds it.

use crate::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use crate::effect::{Effect, Objects};
use crate::target::ObjectFilter;

impl Ability {
    /// Umbra armor (rule 702.89a).
    pub fn umbra_armor() -> Ability {
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Destroyed {
                what: ObjectFilter::attached(),
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::RemoveMarkedDamage(Objects::Triggering),
                Effect::Destroy(Objects::This),
            ]))),
        })
    }
}
