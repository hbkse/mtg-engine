use crate::helpers::*;
use crate::ids::HELBRUTE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Helbrute: Haste
// Sarcophagus — You may cast this card from your graveyard by exiling another creature card from your graveyard in addition to paying its other costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELBRUTE,
        "Helbrute",
        "{3}{B}{R}",
        &["Astartes", "Dreadnought"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![
        Cost::exile_cards(creature_card_in_your_graveyard().other(), 1),
    ]))
}
