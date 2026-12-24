use crate::helpers::*;
use crate::ids::GOBLIN_LOOKOUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Goblin Lookout: {T}, Sacrifice a Goblin: Goblin creatures get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_LOOKOUT,
        "Goblin Lookout",
        "{1}{R}",
        &["Goblin"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, sacrifice_a("Goblin")],
            vec![],
            Effect::pump(Objects::Matching(creatures_of_type("Goblin")), 2, 0),
        )
        .with_text("{T}, Sacrifice a Goblin: Goblin creatures get +2/+0 until end of turn."),
    )
}
