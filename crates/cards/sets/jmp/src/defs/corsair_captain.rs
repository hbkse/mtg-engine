use crate::helpers::*;
use crate::ids::CORSAIR_CAPTAIN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Corsair Captain: When this creature enters, create a Treasure token. Other Pirates you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORSAIR_CAPTAIN,
        "Corsair Captain",
        "{2}{U}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(Ability::when_enters(Effect::create_tokens(
        token("fdn", token_ids::TREASURE),
        1,
    )).with_text("When this creature enters, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"))
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Pirate")
            .you_control()
            .other(),
        1,
        1,
    ))
}
