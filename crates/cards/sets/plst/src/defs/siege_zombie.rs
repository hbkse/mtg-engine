use crate::helpers::*;
use crate::ids::SIEGE_ZOMBIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Siege Zombie: Tap three untapped creatures you control: Each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIEGE_ZOMBIE, "Siege Zombie", "{1}{B}", &["Zombie"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(creatures_you_control(), 3)],
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Tap three untapped creatures you control: Each opponent loses 1 life."),
        )
}
