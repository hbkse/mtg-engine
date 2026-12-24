use crate::helpers::*;
use crate::ids::PUCAS_EYE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Puca's Eye: When this artifact enters, draw a card, then choose a color. This artifact becomes the chosen color.
// {3}, {T}: Draw a card. Activate only if there are five colors among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PUCAS_EYE, "Puca's Eye", "{2}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(1),
                Effect::ChooseColor,
                // Rule 105.3: no duration, so for as long as it's on the
                // battlefield.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_color: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]))
            .with_text("When this artifact enters, draw a card, then choose a color. This artifact becomes the chosen color."),
        )
        .with_ability(
            activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::draw(1),
                false,
                false,
                Some(Condition::AmountAtLeast {
                    amount: vivid(),
                    n: 5,
                }),
            )
            .with_text("{3}, {T}: Draw a card. Activate only if there are five colors among permanents you control."),
        )
}
