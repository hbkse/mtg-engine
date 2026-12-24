use crate::helpers::*;
use crate::ids::WHEEL_AND_DEAL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wheel and Deal: Any number of target opponents each discard their hands, then draw seven cards.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHEEL_AND_DEAL, "Wheel and Deal", "{3}{U}").spell(
        vec![TargetSpec::opponent().any_number()],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachTargetPlayer,
                count: None,
            },
            Effect::DrawCards {
                player: PlayerRef::EachTargetPlayer,
                count: Amount::Fixed(7),
            },
            Effect::draw(1),
        ]),
    )
}
