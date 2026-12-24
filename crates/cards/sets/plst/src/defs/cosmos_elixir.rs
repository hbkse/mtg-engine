use crate::ids::COSMOS_ELIXIR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Cosmos Elixir: At the beginning of your end step, draw a card if your life total is greater than your starting life total. Otherwise, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COSMOS_ELIXIR, "Cosmos Elixir", "{4}").with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::Controller)),
                        Box::new(Amount::StartingLife),
                    ),
                    n: 1,
                },
                Effect::draw(1),
                Effect::gain_life(2),
            ),
        )
        .with_text("At the beginning of your end step, draw a card if your life total is greater than your starting life total. Otherwise, you gain 2 life."),
    )
}
