use crate::helpers::*;
use crate::ids::BARRINS_UNMAKING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Barrin's Unmaking: Return target permanent to its owner's hand if that permanent shares a color with the most common color among all permanents or a color tied for most common.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BARRINS_UNMAKING, "Barrin's Unmaking", "{1}{U}").spell(
        vec![TargetSpec::permanent()],
        Effect::when(
            shares_most_common_color(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
