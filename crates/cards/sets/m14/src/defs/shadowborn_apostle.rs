use crate::helpers::*;
use crate::ids::SHADOWBORN_APOSTLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Shadowborn Apostle: A deck can have any number of cards named Shadowborn Apostle.
// {B}, Sacrifice six creatures named Shadowborn Apostle: Search your library for a Demon creature card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let mut costs = vec![mana("{B}")];
    // Six different creatures, this one among the candidates.
    costs.extend((0..6).map(|_| {
        Cost::SacrificeMatching(
            ObjectFilter::creature()
                .named("Shadowborn Apostle")
                .you_control(),
        )
    }));
    CardDefinition::creature(
        SHADOWBORN_APOSTLE,
        "Shadowborn Apostle",
        "{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            costs,
            vec![],
            // Rule 701.23a: a search for a card with a stated quality may
            // fail to find one.
            Effect::search_library(ObjectFilter::card_in_library() .with_type(CardType::Creature) .subtype("Demon"), 1, CardDestination::Battlefield),
        )
        .with_text("{B}, Sacrifice six creatures named Shadowborn Apostle: Search your library for a Demon creature card, put it onto the battlefield, then shuffle."),
    )
}
