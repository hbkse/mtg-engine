use crate::helpers::*;
use crate::ids::CALL_TO_GLORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Call to Glory: Untap all creatures you control. Samurai creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CALL_TO_GLORY, "Call to Glory", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(creatures_you_control())),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().subtype("Samurai")),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ]),
    )
}
