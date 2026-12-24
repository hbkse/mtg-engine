use crate::helpers::*;
use crate::ids::CAUSTIC_HOUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Caustic Hound: When this creature dies, each player loses 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAUSTIC_HOUND,
        "Caustic Hound",
        "{5}{B}",
        &["Phyrexian", "Dog"],
        4,
        4,
    )
    .with_ability(
        Ability::when_dies(lose(4, PlayerRef::EachPlayer))
            .with_text("When this creature dies, each player loses 4 life."),
    )
}
