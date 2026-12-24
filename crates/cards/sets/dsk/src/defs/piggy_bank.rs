use crate::helpers::*;
use crate::ids::PIGGY_BANK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Piggy Bank: When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(PIGGY_BANK, "Piggy Bank", "{1}{R}", &["Boar", "Toy"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_dies(Effect::create_tokens(token("dsk", token_ids::TREASURE), 1))
                .with_text("When this creature dies, create a Treasure token."),
        )
}
