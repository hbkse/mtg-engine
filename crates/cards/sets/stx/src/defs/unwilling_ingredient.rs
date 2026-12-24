use crate::helpers::*;
use crate::ids::UNWILLING_INGREDIENT;
use mtg_engine_core::ability::{Cost, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Unwilling Ingredient: Menace (This creature can't be blocked except by two or more creatures.)
// {2}{B}, Exile this card from your graveyard: You draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNWILLING_INGREDIENT,
        "Unwilling Ingredient",
        "{B}",
        &["Frog"],
        1,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(
        from_graveyard(
            vec![mana("{2}{B}"), Cost::ExileThis],
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            false,
        )
        .with_text(
            "{2}{B}, Exile this card from your graveyard: You draw a card and you lose 1 life.",
        ),
    )
}
