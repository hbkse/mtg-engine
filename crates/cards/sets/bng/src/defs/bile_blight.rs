use crate::helpers::*;
use crate::ids::BILE_BLIGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bile Blight: Target creature and all other creatures with the same name as that creature get -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BILE_BLIGHT, "Bile Blight", "{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: target_and_namesakes(ObjectFilter::creature()),
            power: Amount::Fixed(-3),
            toughness: Amount::Fixed(-3),
        },
    )
}
