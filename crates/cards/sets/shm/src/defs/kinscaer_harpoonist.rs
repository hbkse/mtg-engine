use crate::ids::KINSCAER_HARPOONIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Kinscaer Harpoonist: Flying
// Whenever this creature attacks, you may have target creature lose flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINSCAER_HARPOONIST,
        "Kinscaer Harpoonist",
        "{3}{U}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                // Rule 613.1f: an ability-removing effect.
                effect: Box::new(Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    }),
                )),
            },
        )
        .with_text("Whenever this creature attacks, you may have target creature lose flying until end of turn."),
    )
}
