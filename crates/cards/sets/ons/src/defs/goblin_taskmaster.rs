use crate::helpers::*;
use crate::ids::GOBLIN_TASKMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Taskmaster: {1}{R}: Target Goblin creature gets +1/+0 until end of turn.
// Morph {R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_TASKMASTER,
        "Goblin Taskmaster",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![TargetSpec::object(creatures_of_type("Goblin"))],
            Effect::pump(0, 1, 0),
        )
        .with_text("{1}{R}: Target Goblin creature gets +1/+0 until end of turn."),
    )
    .with_ability(Ability::morph("{R}"))
}
