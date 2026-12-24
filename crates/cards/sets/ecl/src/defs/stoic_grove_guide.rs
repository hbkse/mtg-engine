use crate::helpers::*;
use crate::ids::STOIC_GROVE_GUIDE;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stoic Grove-Guide: {1}{B/G}, Exile this card from your graveyard: Create a 2/2 black and green Elf creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STOIC_GROVE_GUIDE,
        "Stoic Grove-Guide",
        "{4}{B/G}",
        &["Elf", "Druid"],
        5,
        4,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{1}{B/G}"), Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("ecl", token_ids::ELF_2_2_BLACK_GREEN), 1),
            true,
        )
        .with_text("{1}{B/G}, Exile this card from your graveyard: Create a 2/2 black and green Elf creature token. Activate only as a sorcery."),
    )
}
