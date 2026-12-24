use crate::helpers::*;
use crate::ids::DUTY_BOUND_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Duty-Bound Dead: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// {3}{B}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUTY_BOUND_DEAD,
        "Duty-Bound Dead",
        "{B}",
        &["Skeleton"],
        0,
        2,
    )
    .with_ability(Ability::exalted())
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{3}{B}: Regenerate this creature."),
    )
}
