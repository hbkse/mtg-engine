use crate::ids::THE_SIXTH_DOCTOR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Sixth Doctor: Time Lord's Prerogative — Whenever you cast a historic spell, copy it, except the copy isn't legendary. This ability triggers only once each turn. (Artifacts, legendaries, and Sagas are historic. A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_SIXTH_DOCTOR, "The Sixth Doctor", "{4}{G}{U}", &["Time Lord", "Doctor"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().historic()),
                vec![],
                Effect::copy_spell_same_targets(Objects::Triggering).copy_except(CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                }),
            )
            .triggers_only_once_each_turn()
            .with_text("Time Lord's Prerogative — Whenever you cast a historic spell, copy it, except the copy isn't legendary. This ability triggers only once each turn."),
        )
}
