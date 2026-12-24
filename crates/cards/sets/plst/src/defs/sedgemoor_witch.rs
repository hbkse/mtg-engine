use crate::helpers::*;
use crate::ids::SEDGEMOOR_WITCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sedgemoor Witch: Menace
// Ward—Pay 3 life. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays 3 life.)
// Magecraft — Whenever you cast or copy an instant or sorcery spell, create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEDGEMOOR_WITCH,
        "Sedgemoor Witch",
        "{2}{B}",
        &["Human", "Warlock"],
        3,
        2,
    )
    .with_keywords(&[Menace])
    .with_ability(Ability::ward("", 3))
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![],
            Effect::create_tokens(
                token("stx", token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES),
                1,
            ),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\""),
    )
}
