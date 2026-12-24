use crate::helpers::*;
use crate::ids::RONA_SHEOLDREDS_FAITHFUL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Rona, Sheoldred's Faithful: Whenever you cast an instant or sorcery spell, each opponent loses 1 life.
// You may cast this card from your graveyard by discarding two cards in addition to paying its other costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RONA_SHEOLDREDS_FAITHFUL,
        "Rona, Sheoldred's Faithful",
        "{1}{U}{B}{B}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever you cast an instant or sorcery spell, each opponent loses 1 life."),
    )
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![
        Cost::DiscardCard,
        Cost::DiscardCard,
    ]))
}
