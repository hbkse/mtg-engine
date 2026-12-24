use crate::helpers::*;
use crate::ids::JESKAI_MONUMENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jeskai Monument: When this artifact enters, search your library for a basic Island, Mountain, or Plains card, reveal it, put it into your hand, then shuffle.
// {1}{U}{R}{W}, {T}, Sacrifice this artifact: Create two 1/1 white Bird creature tokens with flying. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JESKAI_MONUMENT, "Jeskai Monument", "{2}")
        .with_ability(monument_search(["Island", "Mountain", "Plains"]))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}{U}{R}{W}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("tdm", token_ids::BIRD_1_1_WHITE), 2),
            )
            .with_text("{1}{U}{R}{W}, {T}, Sacrifice this artifact: Create two 1/1 white Bird creature tokens with flying. Activate only as a sorcery."),
        )
}
