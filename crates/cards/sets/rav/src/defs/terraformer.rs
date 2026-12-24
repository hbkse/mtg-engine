use crate::helpers::*;
use crate::ids::TERRAFORMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Terraformer: {1}: Choose a basic land type. Each land you control becomes that type until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TERRAFORMER, "Terraformer", "{2}{U}", &["Human", "Wizard"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                // Rules 305.7 / 611.2c: the type is chosen as it resolves; the
                // lands are the ones you control then.
                Effect::seq(vec![
                    Effect::ChooseBasicLandType,
                    Effect::until_end_of_turn(
                        Objects::Matching(
                            ObjectFilter::permanent()
                                .with_type(mtg_engine_core::card::CardType::Land)
                                .you_control(),
                        ),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_type: true,
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("{1}: Choose a basic land type. Each land you control becomes that type until end of turn."),
        )
}
