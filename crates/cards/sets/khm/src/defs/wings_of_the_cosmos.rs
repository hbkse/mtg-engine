use crate::helpers::*;
use crate::ids::WINGS_OF_THE_COSMOS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wings of the Cosmos: Target creature gets +1/+3 and gains flying until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WINGS_OF_THE_COSMOS, "Wings of the Cosmos", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            pump_and_grant(0, 1, 3, Keyword::Flying),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
