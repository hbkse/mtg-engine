use crate::ids::SORIN_MARKOV;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sorin Markov: +2: Sorin Markov deals 2 damage to any target and you gain 2 life.
// −3: Target opponent's life total becomes 10.
// −7: You control target player during that player's next turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SORIN_MARKOV, "Sorin Markov", "{3}{B}{B}{B}", "Sorin", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![TargetSpec::any_target()],
                Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
            )
            .with_text("+2: Sorin Markov deals 2 damage to any target and you gain 2 life."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![TargetSpec::opponent()],
                Effect::SetLifeTotal {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(10),
                },
            )
            .with_text("−3: Target opponent's life total becomes 10."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![TargetSpec::player()],
                Effect::control_player(0, ForAsLongAs::DuringNextTurn(PlayerRef::Target(0))),
            )
            .with_text("−7: You control target player during that player's next turn."),
        )
}
