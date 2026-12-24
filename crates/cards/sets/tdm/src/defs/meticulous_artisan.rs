use crate::helpers::*;
use crate::ids::METICULOUS_ARTISAN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Meticulous Artisan: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METICULOUS_ARTISAN,
        "Meticulous Artisan",
        "{3}{R}",
        &["Djinn", "Artificer"],
        3,
        3,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("tdm", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
}
