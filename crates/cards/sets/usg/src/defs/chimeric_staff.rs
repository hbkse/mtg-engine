use crate::helpers::*;
use crate::ids::CHIMERIC_STAFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Chimeric Staff: {X}: This artifact becomes an X/X Construct artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHIMERIC_STAFF, "Chimeric Staff", "{4}").with_ability(
        Ability::activated(
            vec![mana("{X}")],
            vec![],
            Effect::seq(vec![
                // Rule 205.1b: it becomes exactly an artifact creature
                // (205.1a: types and subtypes are replaced, not added).
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_types: Some(vec![CardType::Artifact, CardType::Creature]),
                        set_subtypes: Some(vec!["Construct".to_string()]),
                        ..Default::default()
                    }),
                ),
                // Rule 613.4b: X/X is a base power and toughness (layer 7b).
                Effect::set_base_power_toughness(Objects::This, Amount::X, Amount::X, true),
            ]),
        )
        .with_text(
            "{X}: This artifact becomes an X/X Construct artifact creature until end of turn.",
        ),
    )
}
