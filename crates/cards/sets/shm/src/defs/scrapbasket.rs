use crate::helpers::*;
use crate::ids::SCRAPBASKET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;

// Scrapbasket: {1}: This creature becomes all colors until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRAPBASKET, "Scrapbasket", "{4}", &["Scarecrow"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                // Rule 613.1e: a color-changing effect.
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_colors: Some(vec![
                            Color::White,
                            Color::Blue,
                            Color::Black,
                            Color::Red,
                            Color::Green,
                        ]),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}: This creature becomes all colors until end of turn."),
        )
}
