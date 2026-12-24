use crate::helpers::*;
use crate::ids::SEIZE_THE_STORM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Seize the Storm: Create a red Elemental creature token with trample and "This token's power and toughness are each equal to the number of instant and sorcery cards in your graveyard plus the number of cards with flashback you own in exile."
// Flashback {6}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEIZE_THE_STORM, "Seize the Storm", "{4}{R}")
        .with_ability(Ability::flashback("{6}{R}"))
        .spell(
            vec![],
            Effect::create_tokens(
                token(
                    "mid",
                    token_ids::ELEMENTAL_X_X_RED_TRAMPLE_THIS_CREATURES_POWER,
                ),
                1,
            ),
        )
}
