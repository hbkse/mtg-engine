use crate::helpers::*;
use crate::ids::EXPENDABLE_LACKEY;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Expendable Lackey: {1}{U}, Exile this card from your graveyard: Create a 1/1 blue Fish creature token with "This token can't be blocked." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPENDABLE_LACKEY,
        "Expendable Lackey",
        "{U}",
        &["Human", "Citizen"],
        1,
        1,
    )
    .with_ability(from_graveyard(
        vec![mana("{1}{U}"), Cost::ExileThis],
        vec![],
        Effect::create_tokens(token("snc", token_ids::FISH_1_1_BLUE_THIS_CREATURE_CANT_BE), 1),
        true,
    ).with_text("{1}{U}, Exile this card from your graveyard: Create a 1/1 blue Fish creature token with \"This token can't be blocked.\" Activate only as a sorcery."))
}
