use crate::ids::PUNK_FROGS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Punk Frogs: Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUNK_FROGS,
        "Punk Frogs",
        "{3}{G/U}{G/U}",
        &["Frog", "Mutant", "Rebel"],
        4,
        5,
    )
    .with_ability(Ability::ward("{3}", 0))
}
