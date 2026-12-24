use crate::helpers::*;
use crate::ids::MIGHT_OF_ALARA;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Might of Alara: Domain — Target creature gets +1/+1 until end of turn for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIGHT_OF_ALARA, "Might of Alara", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: domain(),
            toughness: domain(),
        },
    )
}
