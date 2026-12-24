use crate::ids::RADJAN_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Radjan Spirit: {T}: Target creature loses flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RADJAN_SPIRIT, "Radjan Spirit", "{3}{G}", &["Spirit"], 3, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                // Rule 613.1f: an ability-removing effect.
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Flying],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{T}: Target creature loses flying until end of turn."),
        )
}
