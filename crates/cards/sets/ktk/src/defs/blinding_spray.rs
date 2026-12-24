use crate::helpers::*;
use crate::ids::BLINDING_SPRAY;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Blinding Spray: Creatures your opponents control get -4/-0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLINDING_SPRAY, "Blinding Spray", "{4}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(opponents_creatures()),
                power: Amount::Fixed(-4),
                toughness: Amount::Fixed(0),
            },
            Effect::draw(1),
        ]),
    )
}
