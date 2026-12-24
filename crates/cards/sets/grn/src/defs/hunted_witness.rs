use crate::helpers::*;
use crate::ids::HUNTED_WITNESS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hunted Witness: When this creature dies, create a 1/1 white Soldier creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTED_WITNESS, "Hunted Witness", "{W}", &["Human"], 1, 1)
        .with_ability(
            Ability::when_dies(Effect::create_tokens(
                token("grn", token_ids::SOLDIER_1_1_WHITE_LIFELINK),
                1,
            ))
            .with_text(
                "When this creature dies, create a 1/1 white Soldier creature token with lifelink.",
            ),
        )
}
