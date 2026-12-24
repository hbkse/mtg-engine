use crate::helpers::*;
use crate::ids::MIMIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Mimic: {T}, Sacrifice this artifact: Add one mana of any color.
// {2}: This artifact becomes a Shapeshifter artifact creature with base power and toughness 3/3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIMIC, "Mimic", "{2}")
        .with_subtypes(&["Treasure"])
        .with_ability(
            mana_ability(
                vec![Cost::Tap, Cost::SacrificeThis],
                Effect::produce(ManaProduce::Choice {
                    options: ManaType::ALL[..5].to_vec(),
                    count: 1,
                }),
            )
            .with_text("{T}, Sacrifice this artifact: Add one mana of any color."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Shapeshifter".into()]),
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}: This artifact becomes a Shapeshifter artifact creature with base power and toughness 3/3 until end of turn."),
        )
}
