use crate::helpers::*;
use crate::ids::CANOPY_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Canopy Dragon: Trample
// {1}{G}: This creature gains flying and loses trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANOPY_DRAGON,
        "Canopy Dragon",
        "{4}{G}{G}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Flying),
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Trample],
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{1}{G}: This creature gains flying and loses trample until end of turn."),
    )
}
