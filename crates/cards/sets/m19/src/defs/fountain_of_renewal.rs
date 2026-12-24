use crate::helpers::*;
use crate::ids::FOUNTAIN_OF_RENEWAL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fountain of Renewal: At the beginning of your upkeep, you gain 1 life.
// {3}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FOUNTAIN_OF_RENEWAL, "Fountain of Renewal", "{1}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::gain_life(1))
                .with_text("At the beginning of your upkeep, you gain 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{3}, Sacrifice this artifact: Draw a card."),
        )
}
