use crate::helpers::*;
use crate::ids::GHOULCALLERS_ACCOMPLICE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ghoulcaller's Accomplice: {3}{B}, Exile this card from your graveyard: Create a 2/2 black Zombie creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOULCALLERS_ACCOMPLICE,
        "Ghoulcaller's Accomplice",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(renew(
        "{3}{B}",
        vec![],
        Effect::create_tokens(token("soi", token_ids::ZOMBIE_2_2_BLACK), 1),
        "{3}{B}, Exile this card from your graveyard: Create a 2/2 black Zombie creature token. Activate only as a sorcery.",
    ))
}
