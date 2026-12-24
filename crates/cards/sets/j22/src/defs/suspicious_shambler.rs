use crate::helpers::*;
use crate::ids::SUSPICIOUS_SHAMBLER;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Suspicious Shambler: {4}{B}{B}, Exile this card from your graveyard: Create two 2/2 black Zombie creature tokens. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUSPICIOUS_SHAMBLER,
        "Suspicious Shambler",
        "{3}{B}",
        &["Zombie"],
        4,
        2,
    )
    .with_ability(activated(
        vec![mana("{4}{B}{B}"), Cost::ExileThis],
        vec![],
        Effect::create_tokens(token("fdn", token_ids::ZOMBIE_2_2_BLACK), 2),
        true,
        true,
        None,
    ).with_text("{4}{B}{B}, Exile this card from your graveyard: Create two 2/2 black Zombie creature tokens. Activate only as a sorcery."))
}
