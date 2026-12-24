use crate::helpers::*;
use crate::ids::FIRDOCH_CORE;
use mtg_engine_core::ability::{Ability, Keyword::Changeling};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ManaProduce, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Firdoch Core: Changeling (This card is every creature type.)
// {T}: Add one mana of any color.
// {4}: This artifact becomes a 4/4 artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIRDOCH_CORE, "Firdoch Core", "{3}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Shapeshifter"])
        .with_keywords(&[Changeling])
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: None,
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}")],
                vec![],
                // Rule 205.1b: it keeps its other types (it's already an
                // artifact).
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{4}: This artifact becomes a 4/4 artifact creature until end of turn."),
        )
}
