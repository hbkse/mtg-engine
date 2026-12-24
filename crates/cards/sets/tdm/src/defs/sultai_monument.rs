use crate::helpers::*;
use crate::ids::SULTAI_MONUMENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sultai Monument: When this artifact enters, search your library for a basic Swamp, Forest, or Island card, reveal it, put it into your hand, then shuffle.
// {2}{B}{G}{U}, {T}, Sacrifice this artifact: Create two 2/2 black Zombie Druid creature tokens. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SULTAI_MONUMENT, "Sultai Monument", "{2}")
        .with_ability(monument_search(["Swamp", "Forest", "Island"]))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{B}{G}{U}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("tdm", token_ids::ZOMBIE_DRUID), 2),
            )
            .with_text("{2}{B}{G}{U}, {T}, Sacrifice this artifact: Create two 2/2 black Zombie Druid creature tokens. Activate only as a sorcery."),
        )
}
