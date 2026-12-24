use crate::helpers::*;
use crate::ids::SYNAPSE_NECROMAGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Synapse Necromage: When this creature dies, create two 1/1 black Fungus creature tokens with "This token can't block."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNAPSE_NECROMAGE,
        "Synapse Necromage",
        "{2}{B}",
        &["Fungus", "Wizard"],
        3,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("lci", token_ids::FUNGUS), 2))
            .with_text("When this creature dies, create two 1/1 black Fungus creature tokens with \"This token can't block.\""),
    )
}
