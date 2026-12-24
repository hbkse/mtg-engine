use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::JINX;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jinx: Target land becomes the basic land type of your choice until end of turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JINX, "Jinx", "{1}{U}").spell(
        // Rule 305.7.
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        then_draw_next_upkeep(Effect::seq(vec![
            Effect::ChooseBasicLandType,
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_chosen_type: true,
                    ..Default::default()
                }),
            ),
        ])),
    )
}
