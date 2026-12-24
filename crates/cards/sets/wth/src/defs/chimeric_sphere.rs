use crate::helpers::*;
use crate::ids::CHIMERIC_SPHERE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Chimeric Sphere: {2}: Until end of turn, this artifact becomes a 2/1 Construct artifact creature with flying.
// {2}: Until end of turn, this artifact becomes a 3/2 Construct artifact creature and loses flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHIMERIC_SPHERE, "Chimeric Sphere", "{3}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_subtypes: Some(strings(&["Construct"])),
                        set_base_pt: Some((2, 1)),
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}: Until end of turn, this artifact becomes a 2/1 Construct artifact creature with flying."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_subtypes: Some(strings(&["Construct"])),
                        set_base_pt: Some((3, 2)),
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}: Until end of turn, this artifact becomes a 3/2 Construct artifact creature and loses flying."),
        )
}
