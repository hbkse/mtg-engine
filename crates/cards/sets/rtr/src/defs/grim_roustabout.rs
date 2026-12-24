use crate::helpers::*;
use crate::ids::GRIM_ROUSTABOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Grim Roustabout: Unleash
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIM_ROUSTABOUT,
        "Grim Roustabout",
        "{1}{B}",
        &["Skeleton", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}: Regenerate this creature."),
    )
    .unleash()
}
