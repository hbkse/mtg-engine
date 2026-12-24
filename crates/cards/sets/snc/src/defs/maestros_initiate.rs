use crate::helpers::*;
use crate::ids::MAESTROS_INITIATE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Maestros Initiate: {4}{U/R}, Exile this card from your graveyard: Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAESTROS_INITIATE,
        "Maestros Initiate",
        "{2}{B}",
        &["Human", "Citizen"],
        3,
        1,
    )
    .with_ability(graveyard_ability(
        vec![mana("{4}{U/R}"), Cost::ExileThis],
        Effect::seq(vec![Effect::draw(2), discard(1)]),
        None,
        "{4}{U/R}, Exile this card from your graveyard: Draw two cards, then discard a card.",
    ))
}
