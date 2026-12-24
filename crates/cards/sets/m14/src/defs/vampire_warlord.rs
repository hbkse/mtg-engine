use crate::helpers::*;
use crate::ids::VAMPIRE_WARLORD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Vampire Warlord: Sacrifice another creature: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_WARLORD,
        "Vampire Warlord",
        "{4}{B}",
        &["Vampire", "Warrior"],
        4,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Sacrifice another creature: Regenerate this creature."),
    )
}
