use crate::ids::KUMENAS_AWAKENING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Kumena's Awakening: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// At the beginning of your upkeep, each player draws a card. If you have the city's blessing, instead only you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KUMENAS_AWAKENING, "Kumena's Awakening", "{2}{U}{U}")
        .with_ability(Ability::ascend())
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::if_else(
                    Condition::citys_blessing(),
                    Effect::draw(1),
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: mtg_engine_core::effect::Amount::Fixed(1),
                        }),
                    },
                ),
            )
            .with_text("At the beginning of your upkeep, each player draws a card. If you have the city's blessing, instead only you draw a card."),
        )
}
