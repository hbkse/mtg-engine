use crate::helpers::*;
use crate::ids::GIBBERING_BARRICADE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gibbering Barricade: Defender
// {2}{B}, Sacrifice a creature: You gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIBBERING_BARRICADE,
        "Gibbering Barricade",
        "{2}{B}",
        &["Nightmare", "Wall"],
        2,
        4,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text("{2}{B}, Sacrifice a creature: You gain 1 life and draw a card."),
    )
}
