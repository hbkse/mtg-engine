use crate::helpers::*;
use crate::ids::SERVANT_OF_THE_CONDUIT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};

// Servant of the Conduit: When this creature enters, you get {E}{E} (two energy counters).
// {T}, Pay {E}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERVANT_OF_THE_CONDUIT,
        "Servant of the Conduit",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
    )
    // Rule 107.14: the energy is paid as the mana ability is activated.
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::PayEnergy(1)],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
