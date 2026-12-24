use crate::helpers::*;
use crate::ids::VOICE_OF_THE_VERMIN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voice of the Vermin: This creature enters with a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// Whenever this creature attacks, target creature you control has base power and toughness 4/4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOICE_OF_THE_VERMIN,
        "Voice of the Vermin",
        "{3}{G}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::shield(),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("Whenever this creature attacks, target creature you control has base power and toughness 4/4 until end of turn."),
    )
}
