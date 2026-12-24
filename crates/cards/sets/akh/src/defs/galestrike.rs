use crate::ids::GALESTRIKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Galestrike: Return target tapped creature to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALESTRIKE, "Galestrike", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
