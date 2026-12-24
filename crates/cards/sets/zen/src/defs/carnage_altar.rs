use crate::helpers::*;
use crate::ids::CARNAGE_ALTAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Carnage Altar: {3}, Sacrifice a creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CARNAGE_ALTAR, "Carnage Altar", "{2}").with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{3}, Sacrifice a creature: Draw a card."),
    )
}
