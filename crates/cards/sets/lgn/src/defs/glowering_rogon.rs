use crate::ids::GLOWERING_ROGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Glowering Rogon: Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Beast card you reveal in your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOWERING_ROGON,
        "Glowering Rogon",
        "{5}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(Ability::amplify(1))
}
