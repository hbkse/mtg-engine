use crate::helpers::*;
use crate::ids::SPARK_REAPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Spark Reaper: {3}, Sacrifice a creature or planeswalker: You gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPARK_REAPER, "Spark Reaper", "{2}{B}", &["Zombie"], 2, 3)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::SacrificeMatching(creature_or_planeswalker().you_control()),
                ],
                vec![],
                Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
            )
            .with_text(
                "{3}, Sacrifice a creature or planeswalker: You gain 1 life and draw a card.",
            ),
        )
}
