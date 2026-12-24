use crate::helpers::*;
use crate::ids::SAURIAN_EXPLORER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Saurian Explorer: Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
// {6}: Create a tapped Planet land token named New Planet with "{T}: Add one mana of any color." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAURIAN_EXPLORER,
        "Saurian Explorer",
        "{3}{G}",
        &["Dinosaur", "Scout"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2))
            .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{6}")],
            vec![],
            Effect::create_tokens(token("trk", token_ids::NEW_PLANET), 1).tapped(),
        )
        .with_text("{6}: Create a tapped Planet land token named New Planet with \"{T}: Add one mana of any color.\" Activate only as a sorcery."),
    )
}
