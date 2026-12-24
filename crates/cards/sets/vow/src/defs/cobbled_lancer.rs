use crate::helpers::*;
use crate::ids::COBBLED_LANCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cobbled Lancer: As an additional cost to cast this spell, exile a creature card from your graveyard.
// {3}{U}, Exile this card from your graveyard: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COBBLED_LANCER,
        "Cobbled Lancer",
        "{U}",
        &["Zombie", "Horse"],
        3,
        3,
    )
    .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
        creature_card_in_your_graveyard(),
    )))
    .with_ability(graveyard_ability(
        vec![mana("{3}{U}"), Cost::ExileThis],
        Effect::draw(1),
        None,
        "{3}{U}, Exile this card from your graveyard: Draw a card.",
    ))
}
