use crate::helpers::*;
use crate::ids::SHEPHERD_OF_ROT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shepherd of Rot: {T}: Each player loses 1 life for each Zombie on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEPHERD_OF_ROT,
        "Shepherd of Rot",
        "{1}{B}",
        &["Zombie", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: number_of("Zombie"),
            },
        )
        .with_text("{T}: Each player loses 1 life for each Zombie on the battlefield."),
    )
}
