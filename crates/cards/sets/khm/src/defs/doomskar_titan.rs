use crate::helpers::*;
use crate::ids::DOOMSKAR_TITAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Doomskar Titan: When this creature enters, creatures you control get +1/+0 and gain haste until end of turn.
// Foretell {4}{R}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMSKAR_TITAN,
        "Doomskar Titan",
        "{4}{R}{R}",
        &["Giant", "Berserker"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            pump_team(1, 0),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
        ]))
        .with_text(
            "When this creature enters, creatures you control get +1/+0 and gain haste until end of turn.",
        ),
    )
    .with_ability(Ability::foretell("{4}{R}"))
}
