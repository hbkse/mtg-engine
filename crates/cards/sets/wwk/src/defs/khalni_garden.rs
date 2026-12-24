use crate::helpers::*;
use crate::ids::KHALNI_GARDEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Khalni Garden: This land enters tapped.
// When this land enters, create a 0/1 green Plant creature token.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(KHALNI_GARDEN, "Khalni Garden")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("wwk", token_ids::PLANT_0_1_GREEN),
                1,
            ))
            .with_text("When this land enters, create a 0/1 green Plant creature token."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
