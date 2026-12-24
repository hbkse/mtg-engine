use crate::helpers::*;
use crate::ids::PULSE_OF_THE_FIELDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Pulse of the Fields: You gain 4 life. Then if an opponent has more life than you, return Pulse of the Fields to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PULSE_OF_THE_FIELDS, "Pulse of the Fields", "{1}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_life(4),
            pulse(
                Amount::LifeOf(PlayerRef::EachOpponent),
                Amount::LifeOf(PlayerRef::Controller),
            ),
        ]),
    )
}
