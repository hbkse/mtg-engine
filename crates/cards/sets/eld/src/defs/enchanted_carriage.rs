use crate::helpers::*;
use crate::ids::ENCHANTED_CARRIAGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Enchanted Carriage: When this Vehicle enters, create two 1/1 white Mouse creature tokens.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENCHANTED_CARRIAGE, "Enchanted Carriage", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("eld", token_ids::MOUSE), 2))
                .with_text("When this Vehicle enters, create two 1/1 white Mouse creature tokens."),
        )
        .with_ability(Ability::crew(2))
}
