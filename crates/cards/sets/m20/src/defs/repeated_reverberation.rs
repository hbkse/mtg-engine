use crate::ids::REPEATED_REVERBERATION;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Repeated Reverberation: When you next cast an instant spell, cast a sorcery spell, or activate a loyalty ability this turn, copy that spell or ability twice. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    // Each copy instruction finds only its own kind: a spell cast is what
    // the event was about, a loyalty ability its other object.
    let copy_ability = Effect::CopyAbility {
        target: Objects::TriggeringOther,
    };
    CardDefinition::instant(
        REPEATED_REVERBERATION,
        "Repeated Reverberation",
        "{2}{R}{R}",
    )
    .spell(
        vec![],
        Effect::delayed(
            DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Instant)),
                Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Sorcery)),
                Trigger::activates_ability(Who::You, true),
            ]))),
            Effect::seq(vec![
                Effect::copy_spell(Objects::Triggering).times(2),
                copy_ability.clone(),
                copy_ability,
            ]),
        )
        .this_turn(),
    )
}
