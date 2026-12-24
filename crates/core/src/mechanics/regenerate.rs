//! Regenerate (keyword action 701.19): a regeneration shield (the shield
//! itself is a replacement effect in `engine::replacement`), and "can't be
//! regenerated".

use crate::effect::{Effect, Objects};

impl Effect {
    /// "Regenerate [these permanents]" (rule 701.19a): each gets a
    /// regeneration shield until end of turn.
    pub fn regenerate(what: Objects) -> Effect {
        Effect::until_end_of_turn(what, crate::state::ContinuousEffectKind::RegenerationShield)
    }

    /// "Regenerate [these]. [Effect] if it regenerates this way" (rules
    /// 701.19a, 614.8): `then` happens right after the shield replaces the
    /// destruction, the permanent being `Objects::Triggering`.
    pub fn regenerate_then(what: Objects, then: Effect) -> Effect {
        Effect::RegenerateThen {
            what,
            then: Box::new(then),
        }
    }

    /// "Regenerate [these]. When it regenerates this way, [effect]" (rules
    /// 701.19a, 603.12): a triggered ability of its own, which keeps
    /// `effect`'s targets, chosen by this effect.
    pub fn regenerate_and_when(what: Objects, effect: Effect) -> Effect {
        Effect::regenerate_then(
            what,
            Effect::ReflexiveTrigger {
                targets: vec![],
                effect: Box::new(effect),
            },
        )
    }

    /// "Destroy [these permanents]. They can't be regenerated." (701.19c).
    pub fn destroy_no_regeneration(what: Objects) -> Effect {
        Effect::seq(vec![
            Effect::restrict(what.clone(), crate::ability::Restriction::CantBeRegenerated),
            Effect::Destroy(what),
        ])
    }
}
