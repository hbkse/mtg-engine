use crate::helpers::*;
use crate::ids::LOCTHWAIN_LANCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Locthwain Lancer: Menace
// Whenever a nontoken Knight you control dies, each opponent loses 1 life and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOCTHWAIN_LANCER,
        "Locthwain Lancer",
        "{4}{B}",
        &["Human", "Knight"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .subtype("Knight")
                    .token(false)
                    .you_control(),
            ),
            vec![],
            Effect::seq(vec![lose(1, PlayerRef::EachOpponent), Effect::draw(1)]),
        )
        .with_text("Whenever a nontoken Knight you control dies, each opponent loses 1 life and you draw a card."),
    )
}
