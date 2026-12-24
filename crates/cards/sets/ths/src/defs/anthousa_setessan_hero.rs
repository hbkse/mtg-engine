use crate::ids::ANTHOUSA_SETESSAN_HERO;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Anthousa, Setessan Hero: Heroic — Whenever you cast a spell that targets Anthousa, up to three target lands you control each become 2/2 Warrior creatures until end of turn. They're still lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANTHOUSA_SETESSAN_HERO,
        "Anthousa, Setessan Hero",
        "{3}{G}{G}",
        &["Human", "Warrior"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )
            .up_to(Amount::Fixed(3))],
            // Rule 205.1b: "they're still lands": the types are added.
            Effect::Continuous {
                what: Objects::EachTarget,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Warrior".to_string()],
                    set_base_pt: Some((2, 2)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("Heroic — Whenever you cast a spell that targets Anthousa, up to three target lands you control each become 2/2 Warrior creatures until end of turn. They're still lands."),
    )
}
