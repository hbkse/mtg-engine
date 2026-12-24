use crate::helpers::*;
use crate::ids::ECHOING_DECAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Echoing Decay: Target creature and all other creatures with the same name as that creature get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ECHOING_DECAY, "Echoing Decay", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: target_and_namesakes(ObjectFilter::creature()),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(-2),
        },
    )
}
