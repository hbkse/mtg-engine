use crate::helpers::*;
use crate::ids::AETHER_GALE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aether Gale: Return six target nonland permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AETHER_GALE, "Aether Gale", "{3}{U}{U}").spell(
        vec![TargetSpec::object(nonland_permanent()).exactly(Amount::Fixed(6))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
