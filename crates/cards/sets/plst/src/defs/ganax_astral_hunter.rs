use crate::helpers::*;
use crate::ids::GANAX_ASTRAL_HUNTER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ganax, Astral Hunter: Flying
// Whenever Ganax or another Dragon you control enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANAX_ASTRAL_HUNTER,
        "Ganax, Astral Hunter",
        "{4}{R}",
        &["Dragon"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::ChooseABackground])
    .with_ability(
        Ability::triggered(
            // Ganax itself, Dragon or not.
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Dragon").you_control(),
            ])),
            vec![],
            Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
        )
        .with_text("Whenever Ganax or another Dragon you control enters, create a Treasure token."),
    )
}
