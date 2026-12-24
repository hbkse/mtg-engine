use crate::helpers::*;
use crate::ids::BLOODSOAKED_ALTAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bloodsoaked Altar: {T}, Pay 2 life, Discard a card, Sacrifice a creature: Create a 5/5 black Demon creature token with flying. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLOODSOAKED_ALTAR, "Bloodsoaked Altar", "{4}{B}{B}").with_ability(
        Ability::activated_sorcery(
            vec![
                Cost::Tap,
                Cost::PayLife(2),
                Cost::DiscardCard,
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::create_tokens(token("m20", token_ids::DEMON_5_5_BLACK), 1),
        )
        .with_text("{T}, Pay 2 life, Discard a card, Sacrifice a creature: Create a 5/5 black Demon creature token with flying. Activate only as a sorcery."),
    )
}
