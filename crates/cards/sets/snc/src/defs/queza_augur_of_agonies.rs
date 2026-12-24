use crate::ids::QUEZA_AUGUR_OF_AGONIES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Queza, Augur of Agonies: Whenever you draw a card, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUEZA_AUGUR_OF_AGONIES,
        "Queza, Augur of Agonies",
        "{1}{W}{U}{B}",
        &["Octopus", "Advisor"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever you draw a card, target opponent loses 1 life and you gain 1 life."),
    )
}
