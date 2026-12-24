use crate::helpers::opponents_creatures;
use crate::ids::FLATLINE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Flatline: Creatures your opponents control have base power and toughness 0/1 until end of turn.
pub fn card() -> CardDefinition {
    // Rules 611.2c / 613.4b: the creatures there now, base power and
    // toughness.
    CardDefinition::instant(FLATLINE, "Flatline", "{2}{U}").spell(
        vec![],
        Effect::set_base_power_toughness(
            Objects::Matching(opponents_creatures()),
            Amount::Fixed(0),
            Amount::Fixed(1),
            true,
        ),
    )
}
