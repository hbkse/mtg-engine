use crate::ids::ELSEWHERE_FLASK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Elsewhere Flask: When this artifact enters, draw a card.
// Sacrifice this artifact: Choose a basic land type. Each land you control becomes that type until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ELSEWHERE_FLASK, "Elsewhere Flask", "{2}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseBasicLandType,
                    // Rules 305.7 / 611.2c: the lands as they are now.
                    Effect::Continuous {
                        what: Objects::Matching(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                        ),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_type: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("Sacrifice this artifact: Choose a basic land type. Each land you control becomes that type until end of turn."),
        )
}
