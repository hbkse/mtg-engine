use crate::helpers::*;
use crate::ids::PLANEWIDE_CELEBRATION;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Planewide Celebration: Choose four. You may choose the same mode more than once.
// • Create a 2/2 Citizen creature token that's all colors.
// • Return target permanent card from your graveyard to your hand.
// • Proliferate.
// • You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLANEWIDE_CELEBRATION, "Planewide Celebration", "{5}{G}{G}")
        .modal_choose(
            4,
            true,
            vec![
                (
                    vec![],
                    Effect::create_tokens(
                        token("war", token_ids::CITIZEN_2_2_WHITE_BLUE_BLACK_RED_GREEN),
                        1,
                    ),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .any_type(&CardType::PERMANENT_TYPES)
                            .you_control(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (vec![], Effect::Proliferate),
                (vec![], Effect::gain_life(4)),
            ],
        )
}
