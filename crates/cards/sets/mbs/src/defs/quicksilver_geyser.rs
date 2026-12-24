use crate::helpers::*;
use crate::ids::QUICKSILVER_GEYSER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quicksilver Geyser: Return up to two target nonland permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QUICKSILVER_GEYSER, "Quicksilver Geyser", "{4}{U}").spell(
        vec![TargetSpec::object(nonland_permanent()).up_to(Amount::Fixed(2))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
