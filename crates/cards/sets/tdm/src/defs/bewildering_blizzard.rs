use crate::helpers::*;
use crate::ids::BEWILDERING_BLIZZARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Bewildering Blizzard: Draw three cards. Creatures your opponents control get -3/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEWILDERING_BLIZZARD, "Bewildering Blizzard", "{4}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            pump_all(opponents_creatures(), Amount::Fixed(-3)),
        ]),
    )
}
