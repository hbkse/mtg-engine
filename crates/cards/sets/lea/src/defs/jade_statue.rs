use crate::helpers::*;
use crate::ids::JADE_STATUE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Jade Statue: {2}: This artifact becomes a 3/6 Golem artifact creature until end of combat. Activate only during combat.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JADE_STATUE, "Jade Statue", "{4}").with_ability(
        activated(
            vec![mana("{2}")],
            vec![],
            // Rule 511.2: until end of combat.
            Effect::UntilEndOfCombat(Box::new(Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![Creature],
                    // Rule 205.1b: any other creature types are replaced.
                    set_subtypes: Some(vec!["Golem".to_string()]),
                    set_base_pt: Some((3, 6)),
                    ..Default::default()
                }),
            ))),
            false,
            false,
            Some(Condition::DuringCombat {
                before_blockers: false,
            }),
        )
        .with_text("{2}: This artifact becomes a 3/6 Golem artifact creature until end of combat. Activate only during combat."),
    )
}
