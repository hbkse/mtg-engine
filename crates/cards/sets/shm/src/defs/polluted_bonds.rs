use crate::ids::POLLUTED_BONDS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Polluted Bonds: Whenever a land an opponent controls enters, that player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(POLLUTED_BONDS, "Polluted Bonds", "{3}{B}{B}").with_ability(
        // "that player" is its controller.
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::ControllerOf(That::Triggering),
                    amount: Amount::Fixed(2),
                },
                Effect::gain_life(2),
            ]),
        )
        .with_text("Whenever a land an opponent controls enters, that player loses 2 life and you gain 2 life."),
    )
}
