use crate::ids::PHYREXIAN_ARENA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Phyrexian Arena: At the beginning of your upkeep, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PHYREXIAN_ARENA, "Phyrexian Arena", "{1}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, you draw a card and lose 1 life."),
    )
}
