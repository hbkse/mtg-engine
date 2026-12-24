use crate::helpers::*;
use crate::ids::CEPHALID_SCOUT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Cephalid Scout: Flying
// {2}{U}, Sacrifice a land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEPHALID_SCOUT,
        "Cephalid Scout",
        "{1}{U}",
        &["Octopus", "Wizard", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{U}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land)),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{U}, Sacrifice a land: Draw a card."),
    )
}
