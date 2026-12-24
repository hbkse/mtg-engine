use crate::ids::SWAY_OF_ILLUSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Sway of Illusion: Any number of target creatures become the color of your choice until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWAY_OF_ILLUSION, "Sway of Illusion", "{1}{U}").spell(
        vec![TargetSpec::creature().any_number()],
        Effect::seq(vec![
            Effect::ChooseColor,
            // Rules 608.2d / 611.2c: the color chosen is fixed into the effect.
            Effect::Continuous {
                what: Objects::EachTarget,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_chosen_color: true,
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::draw(1),
        ]),
    )
}
