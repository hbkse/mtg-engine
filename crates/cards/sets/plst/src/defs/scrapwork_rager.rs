use crate::helpers::*;
use crate::ids::SCRAPWORK_RAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};

// Scrapwork Rager: When this creature enters, you draw a card and you lose 1 life.
// Unearth {3}{B} ({3}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRAPWORK_RAGER,
        "Scrapwork Rager",
        "{4}",
        &["Phyrexian", "Horror"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, you draw a card and you lose 1 life."),
    )
    .with_ability(Ability::unearth("{3}{B}"))
}
