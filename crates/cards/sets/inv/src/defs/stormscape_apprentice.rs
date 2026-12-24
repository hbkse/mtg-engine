use crate::helpers::*;
use crate::ids::STORMSCAPE_APPRENTICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Stormscape Apprentice: {W}, {T}: Tap target creature.
// {B}, {T}: Target player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMSCAPE_APPRENTICE,
        "Stormscape Apprentice",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            lose(1, PlayerRef::Target(0)),
        )
        .with_text("{B}, {T}: Target player loses 1 life."),
    )
}
