use crate::helpers::*;
use crate::ids::CHARGE_ACROSS_THE_ARABA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Charge Across the Araba: Sweep — Return any number of Plains you control to their owner's hand. Creatures you control get +1/+1 until end of turn for each Plains returned this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHARGE_ACROSS_THE_ARABA, "Charge Across the Araba", "{4}{W}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                sweep("Plains"),
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::named("swept"),
                    toughness: Amount::named("swept"),
                },
            ]),
        )
}
