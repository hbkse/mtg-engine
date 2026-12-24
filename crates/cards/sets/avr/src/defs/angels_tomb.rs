use crate::helpers::*;
use crate::ids::ANGELS_TOMB;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;

// Angel's Tomb: Whenever a creature you control enters, you may have this artifact become a 3/3 white Angel artifact creature with flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ANGELS_TOMB, "Angel's Tomb", "{3}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            Effect::Optional {
                // Rule 205.1b: "becomes a [creature type] artifact creature"
                // keeps its other types and subtypes; only its creature types
                // are replaced (205.1a).
                effect: Box::new(Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![Artifact, Creature],
                        set_subtypes: Some(vec!["Angel".into()]),
                        set_colors: Some(vec![Color::White]),
                        add_abilities: vec![Ability::Keyword(Flying)],
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                )),
            },
        )
        .with_text("Whenever a creature you control enters, you may have this artifact become a 3/3 white Angel artifact creature with flying until end of turn."),
    )
}
