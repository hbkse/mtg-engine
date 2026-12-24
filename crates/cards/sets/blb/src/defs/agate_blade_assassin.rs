use crate::ids::AGATE_BLADE_ASSASSIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Agate-Blade Assassin: Whenever this creature attacks, defending player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGATE_BLADE_ASSASSIN,
        "Agate-Blade Assassin",
        "{1}{B}",
        &["Lizard", "Assassin"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::DefendingPlayer,
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text(
            "Whenever this creature attacks, defending player loses 1 life and you gain 1 life.",
        ),
    )
}
