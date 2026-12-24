use crate::helpers::*;
use crate::ids::ENERGYBENDING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Energybending: Lands you control gain all basic land types until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENERGYBENDING, "Energybending", "{2}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 305.6: each basic land type gives its mana ability.
                Effect::until_end_of_turn(
                    Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: strings(&["Plains", "Island", "Swamp", "Mountain", "Forest"]),
                        ..Default::default()
                    }),
                ),
                Effect::draw(1),
            ]),
        )
}
