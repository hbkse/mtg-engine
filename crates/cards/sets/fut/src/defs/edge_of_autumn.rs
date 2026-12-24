use crate::helpers::*;
use crate::ids::EDGE_OF_AUTUMN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Edge of Autumn: If you control four or fewer lands, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Cycling—Sacrifice a land. (Sacrifice a land, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::sorcery(EDGE_OF_AUTUMN, "Edge of Autumn", "{1}{G}")
        .spell(
            vec![],
            Effect::when(
                Condition::Not(Box::new(control_at_least(land(), 5))),
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            ),
        )
        .with_ability(Ability::cycling_with(
            "",
            vec![Cost::SacrificeMatching(land().you_control())],
            "Sacrifice a land.",
        ))
}
