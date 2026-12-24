use crate::helpers::*;
use crate::ids::TEMUR_MONUMENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Temur Monument: When this artifact enters, search your library for a basic Forest, Island, or Mountain card, reveal it, put it into your hand, then shuffle.
// {3}{G}{U}{R}, {T}, Sacrifice this artifact: Create a 5/5 green Elephant creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TEMUR_MONUMENT, "Temur Monument", "{2}")
        .with_ability(monument_search(["Forest", "Island", "Mountain"]))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}{G}{U}{R}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("tdm", token_ids::ELEPHANT_5_5_GREEN), 1),
            )
            .with_text("{3}{G}{U}{R}, {T}, Sacrifice this artifact: Create a 5/5 green Elephant creature token. Activate only as a sorcery."),
        )
}
