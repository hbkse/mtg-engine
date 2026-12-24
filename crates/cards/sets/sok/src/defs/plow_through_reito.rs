use crate::helpers::*;
use crate::ids::PLOW_THROUGH_REITO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Plow Through Reito: Sweep — Return any number of Plains you control to their owner's hand. Target creature gets +1/+1 until end of turn for each Plains returned this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLOW_THROUGH_REITO, "Plow Through Reito", "{1}{W}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                sweep("Plains"),
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::named("swept"),
                    toughness: Amount::named("swept"),
                },
            ]),
        )
}
