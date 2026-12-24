use crate::helpers::*;
use crate::ids::BLEAK_COVEN_VAMPIRES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bleak Coven Vampires: Metalcraft — When this creature enters, if you control three or more artifacts, target player loses 4 life and you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLEAK_COVEN_VAMPIRES,
        "Bleak Coven Vampires",
        "{3}{B}{B}",
        &["Vampire", "Warrior"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            metalcraft(),
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(4, PlayerRef::Target(0)), Effect::gain_life(4)]),
        )
        .with_text("Metalcraft — When this creature enters, if you control three or more artifacts, target player loses 4 life and you gain 4 life."),
    )
}
