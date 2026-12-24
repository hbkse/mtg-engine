use crate::helpers::*;
use crate::ids::DIRE_MIMIC;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ManaProduce, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Dire Mimic: Flash
// {T}, Sacrifice this artifact: Add one mana of any color.
// {3}: This artifact becomes a Shapeshifter artifact creature with base power and toughness 5/5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DIRE_MIMIC, "Dire Mimic", "{2}")
        .with_subtypes(&["Treasure"])
        .with_keywords(&[Keyword::Flash])
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Shapeshifter".into()]),
                        set_base_pt: Some((5, 5)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{3}: This artifact becomes a Shapeshifter artifact creature with base power and toughness 5/5 until end of turn."),
        )
}
