use crate::helpers::*;
use crate::ids::BEAMSAW_PROSPECTOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Beamsaw Prospector: When this creature dies, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEAMSAW_PROSPECTOR,
        "Beamsaw Prospector",
        "{1}{B}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("eoe", token_ids::LANDER), 1))
            .with_text("When this creature dies, create a Lander token."),
    )
}
