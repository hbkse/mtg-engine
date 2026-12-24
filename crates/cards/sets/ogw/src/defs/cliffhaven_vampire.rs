use crate::ids::CLIFFHAVEN_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Cliffhaven Vampire: Flying
// Whenever you gain life, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLIFFHAVEN_VAMPIRE,
        "Cliffhaven Vampire",
        "{2}{W}{B}",
        &["Vampire", "Warrior", "Ally"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you gain life, each opponent loses 1 life."),
    )
}
