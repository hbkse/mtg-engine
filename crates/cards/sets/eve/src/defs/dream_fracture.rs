use crate::ids::DREAM_FRACTURE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dream Fracture: Counter target spell. Its controller draws a card.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DREAM_FRACTURE, "Dream Fracture", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::DrawCards {
                player: PlayerRef::ControllerOfTarget(0),
                count: Amount::Fixed(1),
            },
            Effect::draw(1),
        ]),
    )
}
